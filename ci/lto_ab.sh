#!/usr/bin/env bash
# AX-035 acceptance record: A/B of --lto=off vs --lto=thin vs --lto=full.
#
# Two measurements:
#   1. The seven single-module benchmark suites — LTO is *not expected* to help there (one module
#      is already whole-program to clang); recording that honestly is the point of the A/B.
#   2. benchmarks/crossmod/ — a two-module program whose hot loop calls an exported function of
#      the other module. This is the case LTO exists for: without it the loop pays a cross-object
#      call per iteration; with it the callee is internalized and inlined.
#
# Writes ci/out/lto-ab.txt. Informational record, not a gate (the perf gate is ci/perf_gate.sh).
# Usage: ARCHX=path/to/archx bash ci/lto_ab.sh [runs]   (default archx: target/release/archx)

set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
ARCHX="${ARCHX:-$ROOT/target/release/archx}"
RUNS="${1:-5}"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
OUT="$ROOT/ci/out/lto-ab.txt"
mkdir -p "$ROOT/ci/out"

if [ ! -x "$ARCHX" ]; then
  echo "error: archx binary not found at $ARCHX (set ARCHX=...)" >&2
  exit 1
fi

# median wall-clock milliseconds of $RUNS runs of the given binary
median_ms() {
  local bin="$1" i start end
  local times=()
  for i in $(seq 1 "$RUNS"); do
    start=$(date +%s%N)
    "$bin" >/dev/null 2>&1
    end=$(date +%s%N)
    times+=( $(( (end - start) / 1000000 )) )
  done
  printf '%s\n' "${times[@]}" | sort -n | awk '{a[NR]=$1} END {print a[int((NR+1)/2)]}'
}

SUITES="primes arrays composite nbody_float dict_bench dict_dynamic pipelines"

{
  echo "LTO A/B (AX-035) — $($ARCHX --version 2>/dev/null)"
  echo "host: $(uname -srm)"
  echo "date: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "runs per data point: $RUNS (median wall-clock ms, smaller is better)"
  echo
  printf '%-16s %10s %10s %10s %12s\n' "benchmark" "lto=off" "lto=thin" "lto=full" "thin vs off"
  for name in $SUITES; do
    src="benchmarks/$name.archx.lang"
    [ -f "$src" ] || continue
    for mode in off thin full; do
      "$ARCHX" "$src" --lto=$mode -o "$TMP/${name}_${mode}" >/dev/null 2>&1 || { echo "compile failed: $name --lto=$mode" >&2; exit 1; }
    done
    ms_off=$(median_ms "$TMP/${name}_off")
    ms_thin=$(median_ms "$TMP/${name}_thin")
    ms_full=$(median_ms "$TMP/${name}_full")
    ratio=$(awk -v a="$ms_off" -v b="$ms_thin" 'BEGIN { if (a > 0) printf "%.2fx", a / b; else print "n/a" }')
    printf '%-16s %10s %10s %10s %12s\n' "$name" "$ms_off" "$ms_thin" "$ms_full" "$ratio"
  done
  # The cross-module case: a hot loop of exported-function calls.
  for mode in off thin full; do
    "$ARCHX" benchmarks/crossmod/main.ax.lang --lto=$mode -o "$TMP/crossmod_${mode}" >/dev/null 2>&1 || { echo "compile failed: crossmod --lto=$mode" >&2; exit 1; }
  done
  ms_off=$(median_ms "$TMP/crossmod_off")
  ms_thin=$(median_ms "$TMP/crossmod_thin")
  ms_full=$(median_ms "$TMP/crossmod_full")
  ratio=$(awk -v a="$ms_off" -v b="$ms_thin" 'BEGIN { if (a > 0) printf "%.2fx", a / b; else print "n/a" }')
  printf '%-16s %10s %10s %10s %12s\n' "crossmod" "$ms_off" "$ms_thin" "$ms_full" "$ratio"
  echo
  echo "crossmod: 50M calls of \`util.score\` defined in a separate module (benchmarks/crossmod/)."
  echo "Single-module suites are expected to be ~1.00x: one module is already whole-program to clang."
} | tee "$OUT"
