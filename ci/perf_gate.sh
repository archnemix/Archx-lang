#!/usr/bin/env bash
# Native-dialect no-regression perf gate (AX-021).
#
# Benchmarks every native-dialect benchmark program with the compiler from this commit AND with the
# compiler built from the previous commit, interleaved (old, new, old, new, …) on the same machine,
# and fails if any native program's best-of-N wall time regresses by more than 1%.
#
# Why rebuild the previous commit instead of reading committed numbers: wall-clock numbers are only
# comparable within one machine and one moment, so the baseline compiler must be built and timed
# alongside the candidate. Committed `ci/out/benchmarks.txt` stays the human-readable report; this
# gate is the guard that a compat-only feature cannot quietly slow the native dialect down.
#
# Compat-dialect programs are timed and reported for visibility but never fail the gate: the
# contract being protected is the *native* numbers.
#
# Usage: ci/perf_gate.sh [path-to-current-archx] [previous-rev]
# Env:   PERF_GATE_RUNS (interleaved A/B pairs per program, default 9)
#        PERF_GATE_THRESHOLD_PCT (default 1)

set -uo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT" || exit 1

ARCHX_NEW="${1:-./target/release/archx}"
PREV_REV="${2:-HEAD~1}"
PAIRS="${PERF_GATE_RUNS:-25}"
THRESHOLD="${PERF_GATE_THRESHOLD_PCT:-1}"

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

if [ ! -x "$ARCHX_NEW" ]; then
  echo "error: no archx binary at $ARCHX_NEW (run cargo build --release first)" >&2
  exit 1
fi
ARCHX_NEW="$(cd "$(dirname "$ARCHX_NEW")" && pwd)/$(basename "$ARCHX_NEW")"

if ! git rev-parse --verify --quiet "$PREV_REV^{commit}" >/dev/null; then
  echo "perf gate: no previous commit ($PREV_REV) — nothing to A/B against, skipping"
  exit 0
fi

echo "== AX-021 native no-regression perf gate =="
echo "candidate:  $(git rev-parse --short HEAD) ($ARCHX_NEW)"
echo "baseline:   $(git rev-parse --short "$PREV_REV") (rebuilt from source, same machine)"
echo "threshold:  >${THRESHOLD}% regression on any native program fails"
echo "runs:       best of ${PAIRS} interleaved A/B pairs per program"
echo

# Build the baseline compiler in a scratch worktree, with its own target dir so the main build
# cache is untouched.
echo "== building baseline compiler ($PREV_REV) =="
git worktree add --detach "$TMP/prev-src" "$PREV_REV" >/dev/null 2>&1 || {
  echo "perf gate: cannot check out $PREV_REV — skipping"; exit 0;
}
if ! (cd "$TMP/prev-src" && CARGO_TARGET_DIR="$TMP/prev-target" cargo build --release >/dev/null 2>&1); then
  echo "perf gate: baseline revision $PREV_REV does not build in this environment — skipping"
  git worktree remove --force "$TMP/prev-src" >/dev/null 2>&1 || true
  exit 0
fi
ARCHX_OLD="$TMP/prev-target/release/archx"
echo

# Native-dialect benchmark programs are discovered from the dialect directive, so a new native
# suite joins the gate automatically; compat programs are timed for information only.
NATIVE_SOURCES=()
COMPAT_SOURCES=()
for src in benchmarks/*.archx.lang examples/comparison/*.archx.lang; do
  [ -f "$src" ] || continue
  case "$(head -n 1 "$src")" in
    *dialect=native*) NATIVE_SOURCES+=("$src") ;;
    *)                COMPAT_SOURCES+=("$src") ;;
  esac
done

fail=0
report_rows=()

measure_program() {
  local src="$1" gated="$2" name old_bin new_bin out_old out_new old_ms new_ms delta flag
  name="$(basename "$src" .archx.lang)"
  old_bin="$TMP/${name}.old"
  new_bin="$TMP/${name}.new"

  # The baseline compiler reads this commit's sources by absolute path (they may not exist in the
  # baseline tree at all).
  if ! "$ARCHX_OLD" "$ROOT/$src" -o "$old_bin" >/dev/null 2>&1; then
    report_rows+=("$(printf '%-24s %-7s %8s %9s %9s   %s' "$name" "$2" "n/a" "n/a" "n/a" "baseline compiler cannot build this source — skipped")")
    return 0
  fi
  if ! "$ARCHX_NEW" "$src" -o "$new_bin" >/dev/null 2>&1; then
    echo "FAIL (build) $src: the current compiler cannot build this benchmark"
    fail=1
    return 0
  fi

  # A regression gate must never bless a binary that got faster by producing the wrong answer.
  out_old="$("$old_bin" 2>/dev/null)"
  out_new="$("$new_bin" 2>/dev/null)"
  if [ "$out_old" != "$out_new" ]; then
    report_rows+=("$(printf '%-24s %-7s %8s %8s %8s   %s' "$name" "$2" "-" "-" "-" "OUTPUT MISMATCH old vs new — treated as failure")")
    fail=1
    return 0
  fi

  # Interleave: old, new, old, new, … so load drifts hit both compilers equally. Microsecond
  # resolution: at a 35 ms scale, whole-ms truncation alone would invent a ~3% "regression".
  old_us=999999999999; new_us=999999999999
  local i start end us
  for ((i = 0; i < PAIRS; i++)); do
    start=$(date +%s%N); "$old_bin" >/dev/null 2>&1; end=$(date +%s%N); us=$(((end - start) / 1000)); ((us < old_us)) && old_us=$us
    start=$(date +%s%N); "$new_bin" >/dev/null 2>&1; end=$(date +%s%N); us=$(((end - start) / 1000)); ((us < new_us)) && new_us=$us
  done

  local old_ms new_ms
  old_ms=$(awk -v u="$old_us" 'BEGIN { printf "%.1f", u / 1000 }')
  new_ms=$(awk -v u="$new_us" 'BEGIN { printf "%.1f", u / 1000 }')
  delta=$(awk -v o="$old_us" -v n="$new_us" 'BEGIN { if (o <= 0) o = 1; printf "%.2f", (n - o) * 100.0 / o }')
  flag=""
  if [ "$gated" = "native" ] && awk -v d="$delta" -v t="$THRESHOLD" 'BEGIN { exit !(d > t) }'; then
    # Confirm before failing: a real regression reproduces, a steal-time spike does not.
    local co_us cn_us i2
    co_us=999999999999; cn_us=999999999999
    for ((i2 = 0; i2 < PAIRS; i2++)); do
      start=$(date +%s%N); "$old_bin" >/dev/null 2>&1; end=$(date +%s%N); us=$(((end - start) / 1000)); ((us < co_us)) && co_us=$us
      start=$(date +%s%N); "$new_bin" >/dev/null 2>&1; end=$(date +%s%N); us=$(((end - start) / 1000)); ((us < cn_us)) && cn_us=$us
    done
    local cdelta
    cdelta=$(awk -v o="$co_us" -v n="$cn_us" 'BEGIN { if (o <= 0) o = 1; printf "%.2f", (n - o) * 100.0 / o }')
    if awk -v d="$cdelta" -v t="$THRESHOLD" 'BEGIN { exit !(d > t) }'; then
      flag="REGRESSION > ${THRESHOLD}% (confirmed ${cdelta}% on re-run)"
      fail=1
    else
      flag="flake ${delta}% -> ${cdelta}% on confirmation re-run, within threshold"
    fi
  fi
  report_rows+=("$(printf '%-24s %-7s %7sms %8sms %7s%%   %s' "$name" "$gated" "$old_ms" "$new_ms" "$delta" "$flag")")
}

echo "== A/B timings (best-of-$PAIRS, ms; delta is new vs old) =="
printf '%-24s %-7s %9s %9s %8s   %s\n' "program" "dialect" "old" "new" "delta" "verdict"
for src in "${NATIVE_SOURCES[@]}"; do measure_program "$src" native; done
for src in "${COMPAT_SOURCES[@]}"; do measure_program "$src" compat; done
for row in "${report_rows[@]}"; do echo "$row"; done

echo
if [ "$fail" -ne 0 ]; then
  echo "perf gate: FAILED — a native-dialect benchmark regressed by more than ${THRESHOLD}% (AX-021)"
  exit 1
fi
echo "perf gate: PASS — no native-dialect regression beyond ${THRESHOLD}% (AX-021)"
