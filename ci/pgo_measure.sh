#!/usr/bin/env bash
# AX-090 (B3): record the instrumented PGO A/B acceptance measurement on the CI runner.
#
# `benchmarks/run.sh` aborts at Suite 2 (arrays) before its PGO pipeline when that known
# out-of-scope mismatch is present, so this standalone measurement reuses the same PGO
# generate -> train -> llvm-profdata merge -> use pipeline for the two full_tour editions
# and records best/mean wall-clock gains in ci/out/pgo-ab.txt (committed by save-ci-records).
# It never changes a compiler or benchmark source and is informational, not a gate.

set -u

RUNS="${ARCHX_PGO_RUNS:-15}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PGO_DIR="$ROOT/ci/out/profiles"
PGO_AB_OUT="$ROOT/ci/out/pgo-ab.txt"
PGO_TOOL="$(command -v llvm-profdata 2>/dev/null || true)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

cd "$ROOT" || exit 1
mkdir -p "$PGO_DIR" "$ROOT/ci/out"

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
AX="target/release/archx"
if [ ! -x "$AX" ]; then
  echo "PGO MEASUREMENT SKIPPED: $AX is missing" >&2
  exit 0
fi

pgo_pipeline() {
  local src="$1" name="$2" gen_bin="$3" use_bin="$4" base_out="$5"
  local pdir="$PGO_DIR/$name"
  rm -rf "$pdir"
  if [ -z "$PGO_TOOL" ]; then
    echo "PGO SKIPPED ($name): llvm-profdata was not found on PATH" >&2
    return 2
  fi
  if ! ARCHX_PGO_DIR="$PGO_DIR" "$AX" "$src" --pgo=generate -o "$gen_bin" >"$TMP/$name.pgo-gen.log" 2>&1; then
    if grep -q -e "ARCHX_PGO_RUNTIME" -e "profile runtime" "$TMP/$name.pgo-gen.log"; then
      echo "PGO SKIPPED ($name): no compiler-rt profile runtime on this toolchain" >&2
      sed 's/^/  /' "$TMP/$name.pgo-gen.log" >&2
      return 2
    fi
    echo "PGO FAILED ($name): instrumented build failed:" >&2
    sed 's/^/  /' "$TMP/$name.pgo-gen.log" >&2
    return 1
  fi
  if ! "$gen_bin" > "$TMP/$name.pgo-train.txt" || ! cmp -s "$TMP/$name.pgo-train.txt" "$base_out"; then
    echo "PGO FAILED ($name): training run output differs from baseline" >&2
    return 1
  fi
  local raws=() f
  while IFS= read -r f; do raws+=("$f"); done < <(find "$pdir" -maxdepth 1 -type f -name '*.profraw' | sort)
  if [ "${#raws[@]}" -eq 0 ]; then
    echo "PGO FAILED ($name): training wrote no .profraw files under $pdir" >&2
    return 1
  fi
  if ! "$PGO_TOOL" merge -o "$pdir/default.profdata" "${raws[@]}" >"$TMP/$name.pgo-merge.log" 2>&1; then
    echo "PGO FAILED ($name): llvm-profdata merge failed:" >&2
    sed 's/^/  /' "$TMP/$name.pgo-merge.log" >&2
    return 1
  fi
  rm -f "${raws[@]}"
  if ! ARCHX_PGO_DIR="$PGO_DIR" "$AX" "$src" --pgo=use -o "$use_bin" >"$TMP/$name.pgo-use.log" 2>&1; then
    echo "PGO FAILED ($name): --pgo=use build failed:" >&2
    sed 's/^/  /' "$TMP/$name.pgo-use.log" >&2
    return 1
  fi
  if ! "$use_bin" > "$TMP/$name.pgo-use-out.txt" || ! cmp -s "$TMP/$name.pgo-use-out.txt" "$base_out"; then
    echo "PGO OUTPUT MISMATCH ($name): PGO-built binary stdout differs from baseline" >&2
    return 1
  fi
  return 0
}

pgo_time_pair() {
  local base_bin="$1" pgo_bin="$2" i start end wb wp mb=999999999 mp=999999999 sb=0 sp=0
  for ((i = 0; i < RUNS; i++)); do
    start=$(date +%s%N); "$base_bin" > /dev/null; end=$(date +%s%N); wb=$(((end - start) / 1000000))
    start=$(date +%s%N); "$pgo_bin" > /dev/null; end=$(date +%s%N); wp=$(((end - start) / 1000000))
    ((wb < mb)) && mb=$wb
    ((wp < mp)) && mp=$wp
    ((sb += wb))
    ((sp += wp))
  done
  echo "$mb $((sb / RUNS)) $mp $((sp / RUNS))"
}

SPEED_BIN=""
PY_BIN=""
if "$AX" examples/comparison/full_tour_speed.archx.lang -o "$TMP/tour_ax_spd_base" \
   && "$TMP/tour_ax_spd_base" > "$TMP/out_tas"; then
  if pgo_pipeline examples/comparison/full_tour_speed.archx.lang full_tour_speed \
       "$TMP/tour_ax_spd_gen" "$TMP/tour_ax_spd_pgo" "$TMP/out_tas"; then
    SPEED_BIN="$TMP/tour_ax_spd_pgo"
  fi
fi
if "$AX" examples/comparison/full_tour_pythonic.archx.lang -o "$TMP/tour_ax_py_base" \
   && "$TMP/tour_ax_py_base" > "$TMP/out_tap"; then
  if pgo_pipeline examples/comparison/full_tour_pythonic.archx.lang full_tour_pythonic \
       "$TMP/tour_ax_py_gen" "$TMP/tour_ax_py_pgo" "$TMP/out_tap"; then
    PY_BIN="$TMP/tour_ax_py_pgo"
  fi
fi

{
  echo "Archx instrumented PGO A/B (AX-090 / B3) — v${VERSION}"
  echo "host: $(uname -srm)"
  echo "clang: $(clang --version 2>/dev/null | head -1)"
  echo "llvm-profdata: $("$PGO_TOOL" --version 2>/dev/null | head -1 || echo missing)"
  echo "runs per point: $RUNS (interleaved baseline/PGO; best and mean wall-clock ms, smaller is better)"
  echo "acceptance bar: >= 5% gain on full_tour"
  echo
  printf '%-22s %10s %10s %10s %10s %10s  %s\n' "benchmark" "base best" "pgo best" "best gain" "base mean" "pgo mean" "byte-identical"
  if [ -n "$SPEED_BIN" ]; then
    read -r mb sb mp sp <<<"$(pgo_time_pair "$TMP/tour_ax_spd_base" "$SPEED_BIN")"
    gain=$(awk -v b="$mb" -v p="$mp" 'BEGIN { if (b <= 0) b = 1; printf "%+.2f%%", (b - p) * 100.0 / b }')
    printf '%-22s %10s %10s %10s %10s %10s  %s\n' "full_tour_speed" "$mb" "$mp" "$gain" "$sb" "$sp" "yes"
  else
    printf '%-22s %10s %10s %10s %10s %10s  %s\n' "full_tour_speed" "n/a" "n/a" "skipped" "n/a" "n/a" "n/a"
  fi
  if [ -n "$PY_BIN" ]; then
    read -r mb sb mp sp <<<"$(pgo_time_pair "$TMP/tour_ax_py_base" "$PY_BIN")"
    gain=$(awk -v b="$mb" -v p="$mp" 'BEGIN { if (b <= 0) b = 1; printf "%+.2f%%", (b - p) * 100.0 / b }')
    printf '%-22s %10s %10s %10s %10s %10s  %s\n' "full_tour_pythonic" "$mb" "$mp" "$gain" "$sb" "$sp" "yes"
  else
    printf '%-22s %10s %10s %10s %10s %10s  %s\n' "full_tour_pythonic" "n/a" "n/a" "skipped" "n/a" "n/a" "n/a"
  fi
  echo
  echo "pipeline: archx <src> --pgo=generate -> training run -> llvm-profdata merge -> archx <src> --pgo=use"
} | tee "$PGO_AB_OUT"
