#!/usr/bin/env bash
# Builds and times all six benchmark suites across Python 3 (`python3`), Clang C (`-O2`),
# Rust (`rustc -O`), Archx 1:1 Pythonic (`-O2`), and Archx Speed/Systems (`-O2`):
#
#   1. Scalar loops (benchmarks/primes.*)
#   2. Array loops & bounds checking (benchmarks/arrays*)
#   3. Structs (SoA vs AoS), Regions & Prefix-SSO Strings (benchmarks/composite.*)
#   4. Floating-Point N-Body & OOP Methods in 1:1 Pythonic Syntax (benchmarks/nbody_float.*)
#   5. Planar SIMD Dict vs Python dict vs C AoS vs Rust HashMap + Adaptive Static/Dynamic (benchmarks/dict_*)
#   6. 5-Way Full-Feature Tour (examples/comparison/full_tour.*: Python 3 vs Archx 1:1 Pythonic vs Archx Speed vs C vs Rust)
#   7. Comprehensions, Generator Folds, zip & Inline Sorting (benchmarks/pipelines.*)
#
# Usage: bash benchmarks/run.sh [native_runs] [python_runs]

set -u

RUNS="${1:-7}"
PY_RUNS="${2:-3}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/ci/out/benchmarks.txt"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

cd "$ROOT" || exit 1

# Single source of truth for the version (AX-003): every number printed below is derived from
# Cargo.toml, so a release bump cannot leave this report claiming an old version.
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
if [ -z "$VERSION" ]; then
  echo "error: cannot read the version from Cargo.toml" >&2
  exit 1
fi

if ! command -v python3 >/dev/null 2>&1; then
  echo "error: python3 is required to run head-to-head benchmarks" >&2
  exit 1
fi

# The 1:1 editions must be the Python reference byte-for-byte, apart from the mandatory dialect
# directive on line 1 (AX-013). Comparing the bodies rather than the files keeps the invariant
# meaningful: a stray edit anywhere below the header still fails here.
echo "== verifying 1:1 source identity (below the dialect directive) =="
check_1to1() {
  py="$1"
  ax="$2"
  want="# archx: dialect=compat, version=1"
  first=$(head -n 1 "$ax")
  if [ "$first" != "$want" ]; then
    echo "MISMATCH: $ax must start with \"$want\" (found: $first)"
    return 1
  fi
  # Normalise CRLF first: these files are checked out with CRLF on Windows, and the invariant is
  # about source text, not the host's newline convention.
  if ! diff -q <(tail -n +2 "$ax" | tr -d '\r') <(tr -d '\r' < "$py") >/dev/null; then
    echo "MISMATCH: $ax must be byte-for-byte identical to $py below the directive!"
    return 1
  fi
  return 0
}
check_1to1 examples/comparison/full_tour.py examples/comparison/full_tour_pythonic.archx.lang || exit 1
check_1to1 benchmarks/pipelines.py benchmarks/pipelines.archx.lang || exit 1

echo "== building Archx compiler (release) =="
cargo build --release >/dev/null 2>&1 || { echo "archx build failed"; exit 1; }

# AX-090: instrumented PGO tooling. Profiles are stored per benchmark under ci/out/profiles/
# (merged default.profdata + freshness manifest, which CI records); a missing toolchain is
# reported honestly and only skipped when ARCHX_PGO_REQUIRE is not set.
PGO_DIR="$ROOT/ci/out/profiles"
PGO_AB_OUT="$ROOT/ci/out/pgo-ab.txt"
PGO_RUNS="${ARCHX_PGO_RUNS:-15}"
PGO_TOOL="$(command -v llvm-profdata 2>/dev/null || true)"
mkdir -p "$PGO_DIR"

echo "== building Suite 1: scalar benchmark (primes) =="
clang -O2 -ffp-contract=off -o "$TMP/primes_c" benchmarks/primes.c || exit 1
rustc -O -o "$TMP/primes_rs" benchmarks/primes.rs || exit 1
./target/release/archx benchmarks/primes.archx.lang -o "$TMP/primes_ax" || exit 1

echo "== building Suite 2: array benchmark (arrays) =="
clang -O2 -ffp-contract=off -o "$TMP/arrays_c_raw" benchmarks/arrays_raw.c || exit 1
clang -O2 -ffp-contract=off -o "$TMP/arrays_c_chk" benchmarks/arrays_checked.c || exit 1
rustc -O -o "$TMP/arrays_rs" benchmarks/arrays.rs || exit 1
./target/release/archx benchmarks/arrays.archx.lang -o "$TMP/arrays_ax" || exit 1

echo "== building Suite 3: composite Milestone 5 benchmark (composite) =="
clang -O2 -ffp-contract=off -o "$TMP/comp_c" benchmarks/composite.c || exit 1
rustc -O -o "$TMP/comp_rs" benchmarks/composite.rs || exit 1
./target/release/archx benchmarks/composite.archx.lang -o "$TMP/comp_ax" || exit 1

echo "== building Suite 4: Pythonic floating-point N-body benchmark (nbody_float) =="
clang -O2 -ffp-contract=off -o "$TMP/nbody_c" benchmarks/nbody_float.c -lm || exit 1
rustc -O -o "$TMP/nbody_rs" benchmarks/nbody_float.rs || exit 1
./target/release/archx benchmarks/nbody_float.archx.lang -o "$TMP/nbody_ax" || exit 1

echo "== building Suite 5: Planar SIMD dict + Adaptive Static vs Dynamic (dict_bench) =="
clang -O2 -ffp-contract=off -o "$TMP/dict_c" benchmarks/dict_bench.c || exit 1
rustc -O -o "$TMP/dict_rs" benchmarks/dict_bench.rs || exit 1
./target/release/archx benchmarks/dict_bench.archx.lang -o "$TMP/dict_ax" || exit 1
./target/release/archx benchmarks/dict_dynamic.archx.lang -o "$TMP/dict_ax_dyn" || exit 1

echo "== building Suite 7: comprehension/generator pipelines & inline sorting (pipelines) =="
clang -O2 -ffp-contract=off -o "$TMP/pipe_c" benchmarks/pipelines.c || exit 1
rustc -O -o "$TMP/pipe_rs" benchmarks/pipelines.rs || exit 1
./target/release/archx benchmarks/pipelines.archx.lang -o "$TMP/pipe_ax" || exit 1

echo "== building Suite 6: 5-Way Full-Feature Tour (examples/comparison/full_tour.*) =="
clang -O2 -ffp-contract=off -o "$TMP/tour_c" examples/comparison/full_tour.c -lm || exit 1
rustc -O -o "$TMP/tour_rs" examples/comparison/full_tour.rs || exit 1
./target/release/archx examples/comparison/full_tour_pythonic.archx.lang -o "$TMP/tour_ax_py" || exit 1
./target/release/archx examples/comparison/full_tour_speed.archx.lang -o "$TMP/tour_ax_spd" || exit 1

echo
echo "== verifying Suite 1 (primes) outputs match (Python 3, C, Rust, Archx) =="
python3 benchmarks/primes.py > "$TMP/out_ppy" || exit 1
"$TMP/primes_c"  > "$TMP/out_pc" || exit 1
"$TMP/primes_rs" > "$TMP/out_pr" || exit 1
"$TMP/primes_ax" > "$TMP/out_pa" || exit 1
cat "$TMP/out_pc"
if ! cmp -s "$TMP/out_pc" "$TMP/out_ppy" \
   || ! cmp -s "$TMP/out_pc" "$TMP/out_pr" \
   || ! cmp -s "$TMP/out_pc" "$TMP/out_pa"; then
  echo "MISMATCH in primes benchmark"
  echo "--- python3 ---"; cat "$TMP/out_ppy"
  echo "--- c ---";       cat "$TMP/out_pc"
  echo "--- rust ---";    cat "$TMP/out_pr"
  echo "--- archx ---";   cat "$TMP/out_pa"
  exit 1
fi

echo
echo "== verifying Suite 2 (arrays) outputs match (Python 3, C raw, C checked, Rust, Archx) =="
python3 benchmarks/arrays.py > "$TMP/out_apy" || exit 1
"$TMP/arrays_c_raw" > "$TMP/out_acr" || exit 1
"$TMP/arrays_c_chk" > "$TMP/out_acc" || exit 1
"$TMP/arrays_rs"    > "$TMP/out_ar"  || exit 1
"$TMP/arrays_ax"    > "$TMP/out_aa"  || exit 1
cat "$TMP/out_acr"
if ! cmp -s "$TMP/out_acr" "$TMP/out_apy" \
   || ! cmp -s "$TMP/out_acr" "$TMP/out_acc" \
   || ! cmp -s "$TMP/out_acr" "$TMP/out_ar" \
   || ! cmp -s "$TMP/out_acr" "$TMP/out_aa"; then
  echo "MISMATCH in arrays benchmark"
  echo "--- python3 ---";     cat "$TMP/out_apy"
  echo "--- c (raw) ---";     cat "$TMP/out_acr"
  echo "--- c (checked) ---"; cat "$TMP/out_acc"
  echo "--- rust ---";        cat "$TMP/out_ar"
  echo "--- archx ---";       cat "$TMP/out_aa"
  exit 1
fi

echo
echo "== verifying Suite 3 (composite) outputs match (Python 3, C, Rust, Archx) =="
python3 benchmarks/composite.py > "$TMP/out_cpy" || exit 1
"$TMP/comp_c"  > "$TMP/out_cc" || exit 1
"$TMP/comp_rs" > "$TMP/out_cr" || exit 1
"$TMP/comp_ax" > "$TMP/out_ca" || exit 1
cat "$TMP/out_cc"
if ! cmp -s "$TMP/out_cc" "$TMP/out_cpy" \
   || ! cmp -s "$TMP/out_cc" "$TMP/out_cr" \
   || ! cmp -s "$TMP/out_cc" "$TMP/out_ca"; then
  echo "MISMATCH in composite benchmark"
  echo "--- python3 ---"; cat "$TMP/out_cpy"
  echo "--- c ---";       cat "$TMP/out_cc"
  echo "--- rust ---";    cat "$TMP/out_cr"
  echo "--- archx ---";   cat "$TMP/out_ca"
  exit 1
fi

echo
echo "== verifying Suite 4 (nbody_float) outputs match (Python 3, C, Rust, Archx) =="
python3 benchmarks/nbody_float.py > "$TMP/out_npy" || exit 1
"$TMP/nbody_c"  > "$TMP/out_nc" || exit 1
"$TMP/nbody_rs" > "$TMP/out_nr" || exit 1
"$TMP/nbody_ax" > "$TMP/out_na" || exit 1
cat "$TMP/out_nc"
if ! cmp -s "$TMP/out_nc" "$TMP/out_npy" \
   || ! cmp -s "$TMP/out_nc" "$TMP/out_nr" \
   || ! cmp -s "$TMP/out_nc" "$TMP/out_na"; then
  echo "MISMATCH in nbody_float benchmark"
  echo "--- python3 ---"; cat "$TMP/out_npy"
  echo "--- c ---";       cat "$TMP/out_nc"
  echo "--- rust ---";    cat "$TMP/out_nr"
  echo "--- archx ---";   cat "$TMP/out_na"
  exit 1
fi

echo
echo "== verifying Suite 5 (dict_bench) outputs match (Python 3, C, Rust, Archx Static, Archx Dynamic) =="
python3 benchmarks/dict_bench.py > "$TMP/out_dpy" || exit 1
"$TMP/dict_c"      > "$TMP/out_dc"  || exit 1
"$TMP/dict_rs"     > "$TMP/out_dr"  || exit 1
"$TMP/dict_ax"     > "$TMP/out_da"  || exit 1
"$TMP/dict_ax_dyn" > "$TMP/out_dad" || exit 1
cat "$TMP/out_dc"
if ! cmp -s "$TMP/out_dc" "$TMP/out_dpy" \
   || ! cmp -s "$TMP/out_dc" "$TMP/out_dr" \
   || ! cmp -s "$TMP/out_dc" "$TMP/out_da" \
   || ! cmp -s "$TMP/out_dc" "$TMP/out_dad"; then
  echo "MISMATCH in dict_bench benchmark"
  echo "--- python3 ---";       cat "$TMP/out_dpy"
  echo "--- c ---";             cat "$TMP/out_dc"
  echo "--- rust ---";          cat "$TMP/out_dr"
  echo "--- archx static ---";  cat "$TMP/out_da"
  echo "--- archx dynamic ---"; cat "$TMP/out_dad"
  exit 1
fi

echo
echo "== verifying Suite 7 (pipelines) outputs match (Python 3, C, Rust, Archx) =="
python3 benchmarks/pipelines.py > "$TMP/out_ppy7" || exit 1
"$TMP/pipe_c"  > "$TMP/out_pc7"  || exit 1
"$TMP/pipe_rs" > "$TMP/out_pr7"  || exit 1
"$TMP/pipe_ax" > "$TMP/out_pa7"  || exit 1
cat "$TMP/out_pc7"
if ! cmp -s "$TMP/out_pc7" "$TMP/out_ppy7" \
   || ! cmp -s "$TMP/out_pc7" "$TMP/out_pr7" \
   || ! cmp -s "$TMP/out_pc7" "$TMP/out_pa7"; then
  echo "MISMATCH in pipelines benchmark"
  echo "--- python3 ---"; cat "$TMP/out_ppy7"
  echo "--- c ---";       cat "$TMP/out_pc7"
  echo "--- rust ---";    cat "$TMP/out_pr7"
  echo "--- archx ---";   cat "$TMP/out_pa7"
  exit 1
fi

echo
echo "== verifying Suite 6 (full_tour 5-way showcase) outputs match =="
python3 examples/comparison/full_tour.py > "$TMP/out_tpy" || exit 1
"$TMP/tour_ax_py"  > "$TMP/out_tap" || exit 1
"$TMP/tour_ax_spd" > "$TMP/out_tas" || exit 1
"$TMP/tour_c"      > "$TMP/out_tc"  || exit 1
"$TMP/tour_rs"     > "$TMP/out_tr"  || exit 1
cat "$TMP/out_tc"
if ! cmp -s "$TMP/out_tc" "$TMP/out_tpy" \
   || ! cmp -s "$TMP/out_tc" "$TMP/out_tap" \
   || ! cmp -s "$TMP/out_tc" "$TMP/out_tas" \
   || ! cmp -s "$TMP/out_tc" "$TMP/out_tr"; then
  echo "MISMATCH in Suite 6 (full_tour 5-way comparison)"
  echo "--- python3 ---";          cat "$TMP/out_tpy"
  echo "--- archx (pythonic) ---"; cat "$TMP/out_tap"
  echo "--- archx (speed) ---";    cat "$TMP/out_tas"
  echo "--- c ---";                cat "$TMP/out_tc"
  echo "--- rust ---";             cat "$TMP/out_tr"
  exit 1
fi
echo "all implementations across all 7 suites agree!"

time_ms() {
  local bin="$1" count="${2:-$RUNS}" i start end ms
  local best=999999999 sum=0
  for ((i = 0; i < count; i++)); do
    start=$(date +%s%N)
    "$bin" > /dev/null
    end=$(date +%s%N)
    ms=$(((end - start) / 1000000))
    ((ms < best)) && best=$ms
    sum=$((sum + ms))
  done
  echo "$best $((sum / count))"
}

time_py_ms() {
  local script="$1" count="${2:-$PY_RUNS}" i start end ms
  local best=999999999 sum=0
  for ((i = 0; i < count; i++)); do
    start=$(date +%s%N)
    python3 "$script" > /dev/null
    end=$(date +%s%N)
    ms=$(((end - start) / 1000000))
    ((ms < best)) && best=$ms
    sum=$((sum + ms))
  done
  echo "$best $((sum / count))"
}

speedup_str() {
  local py_ms="$1" nat_ms="$2"
  awk -v p="$py_ms" -v n="$nat_ms" 'BEGIN { if (n <= 0) n = 1; printf "%.1fx", p / n }'
}

size_kb() { stat -c %s "$1" | awk '{printf "%.0f", $1/1024}'; }

measure_sizes() {
  local bin="$1"
  strip -o "${bin}.stripped" "$bin" 2>/dev/null || cp "$bin" "${bin}.stripped"
  echo "$(size_kb "$bin") $(size_kb "${bin}.stripped")"
}

echo
echo "== timing Suite 1 (primes): Python best of $PY_RUNS, native best of $RUNS (ms) =="
read -r PPY_BEST PPY_MEAN <<<"$(time_py_ms benchmarks/primes.py)"
read -r PC_BEST  PC_MEAN  <<<"$(time_ms "$TMP/primes_c")"
read -r PR_BEST  PR_MEAN  <<<"$(time_ms "$TMP/primes_rs")"
read -r PA_BEST  PA_MEAN  <<<"$(time_ms "$TMP/primes_ax")"

echo "== timing Suite 2 (arrays): Python best of $PY_RUNS, native best of $RUNS (ms) =="
read -r APY_BEST APY_MEAN <<<"$(time_py_ms benchmarks/arrays.py)"
read -r ACR_BEST ACR_MEAN <<<"$(time_ms "$TMP/arrays_c_raw")"
read -r ACC_BEST ACC_MEAN <<<"$(time_ms "$TMP/arrays_c_chk")"
read -r AR_BEST  AR_MEAN  <<<"$(time_ms "$TMP/arrays_rs")"
read -r AA_BEST  AA_MEAN  <<<"$(time_ms "$TMP/arrays_ax")"

echo "== timing Suite 3 (composite): Python best of $PY_RUNS, native best of $RUNS (ms) =="
read -r CPY_BEST CPY_MEAN <<<"$(time_py_ms benchmarks/composite.py)"
read -r CC_BEST  CC_MEAN  <<<"$(time_ms "$TMP/comp_c")"
read -r CR_BEST  CR_MEAN  <<<"$(time_ms "$TMP/comp_rs")"
read -r CA_BEST  CA_MEAN  <<<"$(time_ms "$TMP/comp_ax")"

echo "== timing Suite 4 (nbody_float): Python best of $PY_RUNS, native best of $RUNS (ms) =="
read -r NPY_BEST NPY_MEAN <<<"$(time_py_ms benchmarks/nbody_float.py)"
read -r NC_BEST  NC_MEAN  <<<"$(time_ms "$TMP/nbody_c")"
read -r NR_BEST  NR_MEAN  <<<"$(time_ms "$TMP/nbody_rs")"
read -r NA_BEST  NA_MEAN  <<<"$(time_ms "$TMP/nbody_ax")"

echo "== timing Suite 5 (dict_bench): Python best of $PY_RUNS, native best of $RUNS (ms) =="
read -r DPY_BEST DPY_MEAN <<<"$(time_py_ms benchmarks/dict_bench.py)"
read -r DC_BEST  DC_MEAN  <<<"$(time_ms "$TMP/dict_c")"
read -r DR_BEST  DR_MEAN  <<<"$(time_ms "$TMP/dict_rs")"
read -r DA_BEST  DA_MEAN  <<<"$(time_ms "$TMP/dict_ax")"
read -r DAD_BEST DAD_MEAN <<<"$(time_ms "$TMP/dict_ax_dyn")"

echo "== timing Suite 7 (pipelines): Python best of $PY_RUNS, native best of $RUNS (ms) =="
read -r PPY_BEST PPY_MEAN <<<"$(time_py_ms benchmarks/pipelines.py)"
read -r PC7_BEST PC7_MEAN <<<"$(time_ms "$TMP/pipe_c")"
read -r PR7_BEST PR7_MEAN <<<"$(time_ms "$TMP/pipe_rs")"
read -r PA7_BEST PA7_MEAN <<<"$(time_ms "$TMP/pipe_ax")"

echo "== timing Suite 6 (5-Way Full-Feature Tour): Python best of $PY_RUNS, native best of $RUNS (ms) =="
read -r TPY_BEST TPY_MEAN <<<"$(time_py_ms examples/comparison/full_tour.py)"
read -r TAP_BEST TAP_MEAN <<<"$(time_ms "$TMP/tour_ax_py")"
read -r TAS_BEST TAS_MEAN <<<"$(time_ms "$TMP/tour_ax_spd")"
read -r TC_BEST  TC_MEAN  <<<"$(time_ms "$TMP/tour_c")"
read -r TR_BEST  TR_MEAN  <<<"$(time_ms "$TMP/tour_rs")"

read -r PC_KB  PC_SKB  <<<"$(measure_sizes "$TMP/primes_c")"
read -r PR_KB  PR_SKB  <<<"$(measure_sizes "$TMP/primes_rs")"
read -r PA_KB  PA_SKB  <<<"$(measure_sizes "$TMP/primes_ax")"

read -r ACR_KB ACR_SKB <<<"$(measure_sizes "$TMP/arrays_c_raw")"
read -r ACC_KB ACC_SKB <<<"$(measure_sizes "$TMP/arrays_c_chk")"
read -r AR_KB  AR_SKB  <<<"$(measure_sizes "$TMP/arrays_rs")"
read -r AA_KB  AA_SKB  <<<"$(measure_sizes "$TMP/arrays_ax")"

read -r CC_KB  CC_SKB  <<<"$(measure_sizes "$TMP/comp_c")"
read -r CR_KB  CR_SKB  <<<"$(measure_sizes "$TMP/comp_rs")"
read -r CA_KB  CA_SKB  <<<"$(measure_sizes "$TMP/comp_ax")"

read -r NC_KB  NC_SKB  <<<"$(measure_sizes "$TMP/nbody_c")"
read -r NR_KB  NR_SKB  <<<"$(measure_sizes "$TMP/nbody_rs")"
read -r NA_KB  NA_SKB  <<<"$(measure_sizes "$TMP/nbody_ax")"

read -r DC_KB  DC_SKB  <<<"$(measure_sizes "$TMP/dict_c")"
read -r DR_KB  DR_SKB  <<<"$(measure_sizes "$TMP/dict_rs")"
read -r DA_KB  DA_SKB  <<<"$(measure_sizes "$TMP/dict_ax")"
read -r DAD_KB DAD_SKB <<<"$(measure_sizes "$TMP/dict_ax_dyn")"

read -r PC7_KB PC7_SKB <<<"$(measure_sizes "$TMP/pipe_c")"
read -r PR7_KB PR7_SKB <<<"$(measure_sizes "$TMP/pipe_rs")"
read -r PA7_KB PA7_SKB <<<"$(measure_sizes "$TMP/pipe_ax")"

read -r TAP_KB TAP_SKB <<<"$(measure_sizes "$TMP/tour_ax_py")"
read -r TAS_KB TAS_SKB <<<"$(measure_sizes "$TMP/tour_ax_spd")"
read -r TC_KB  TC_SKB  <<<"$(measure_sizes "$TMP/tour_c")"
read -r TR_KB  TR_SKB  <<<"$(measure_sizes "$TMP/tour_rs")"

# AX-090: instrumented PGO A/B. `archx --pgo=generate` writes raw profiles for each benchmark
# under ci/out/profiles/<benchmark>/; the instrumented binary is run once as the training
# workload (its stdout is compared byte-for-byte with the baseline), the raw profiles are merged
# with `llvm-profdata merge` into default.profdata, and `--pgo=use` rebuilds the optimized binary
# (stdout compared byte-for-byte again). The merged profile + Archx freshness manifest are the
# recorded artifact; raw .profraw files are removed so CI commits a stable per-benchmark profile.
PGO_SPEED_BIN=""
PGO_PY_BIN=""

pgo_pipeline() {
  local src="$1" name="$2" gen_bin="$3" use_bin="$4" base_out="$5"
  local pdir="$PGO_DIR/$name"
  rm -rf "$pdir"
  if [ -z "$PGO_TOOL" ]; then
    echo "PGO SKIPPED ($name): llvm-profdata was not found on PATH (set ARCHX_LLVM_PROFDATA or install LLVM tools)" >&2
    return 2
  fi
  if ! ARCHX_PGO_DIR="$PGO_DIR" ./target/release/archx "$src" --pgo=generate -o "$gen_bin" >"$TMP/$name.pgo-gen.log" 2>&1; then
    if grep -q -e "ARCHX_PGO_RUNTIME" -e "profile runtime" "$TMP/$name.pgo-gen.log"; then
      echo "PGO SKIPPED ($name): the toolchain has no compiler-rt profile runtime (set ARCHX_PGO_RUNTIME=/path/to/libclang_rt.profile.a)" >&2
      sed 's/^/  /' "$TMP/$name.pgo-gen.log" >&2
      return 2
    fi
    echo "PGO FAILED ($name): instrumented build failed:" >&2
    sed 's/^/  /' "$TMP/$name.pgo-gen.log" >&2
    return 1
  fi
  if ! "$gen_bin" > "$TMP/$name.pgo-train.txt" || ! cmp -s "$TMP/$name.pgo-train.txt" "$base_out"; then
    echo "PGO FAILED ($name): training run failed or its stdout differs from the baseline" >&2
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
  if ! ARCHX_PGO_DIR="$PGO_DIR" ./target/release/archx "$src" --pgo=use -o "$use_bin" >"$TMP/$name.pgo-use.log" 2>&1; then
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

pgo_run_optional() {
  local desc="$1"; shift
  local rc=0
  pgo_pipeline "$@" || rc=$?
  if [ "$rc" -eq 0 ]; then
    return 0
  fi
  if [ "$rc" -eq 2 ]; then
    if [ "${ARCHX_PGO_REQUIRE:-0}" = "1" ]; then
      echo "error: PGO is required (ARCHX_PGO_REQUIRE=1) but unavailable for $desc" >&2
      exit 1
    fi
    return 1
  fi
  exit 1
}

if pgo_run_optional full_tour_speed \
     examples/comparison/full_tour_speed.archx.lang full_tour_speed \
     "$TMP/tour_ax_spd_gen" "$TMP/tour_ax_spd_pgo" "$TMP/out_tas"; then
  PGO_SPEED_BIN="$TMP/tour_ax_spd_pgo"
fi
if pgo_run_optional full_tour_pythonic \
     examples/comparison/full_tour_pythonic.archx.lang full_tour_pythonic \
     "$TMP/tour_ax_py_gen" "$TMP/tour_ax_py_pgo" "$TMP/out_tap"; then
  PGO_PY_BIN="$TMP/tour_ax_py_pgo"
fi

pgo_time_pair() {
  local base_bin="$1" pgo_bin="$2" i start end wb wp mb=999999999 mp=999999999 sb=0 sp=0
  for ((i = 0; i < PGO_RUNS; i++)); do
    start=$(date +%s%N); "$base_bin" > /dev/null; end=$(date +%s%N); wb=$(((end - start) / 1000000))
    start=$(date +%s%N); "$pgo_bin" > /dev/null; end=$(date +%s%N); wp=$(((end - start) / 1000000))
    ((wb < mb)) && mb=$wb
    ((wp < mp)) && mp=$wp
    ((sb += wb))
    ((sp += wp))
  done
  echo "$mb $((sb / PGO_RUNS)) $mp $((sp / PGO_RUNS))"
}

mkdir -p "$ROOT/ci/out"
{
  echo "Archx instrumented PGO A/B (AX-090) — v${VERSION}"
  echo "host: $(uname -srm)"
  echo "clang: $(clang --version 2>/dev/null | head -1)"
  if [ -n "$PGO_TOOL" ]; then
    echo "llvm-profdata: $("$PGO_TOOL" --version 2>/dev/null | head -1)"
  else
    echo "llvm-profdata: missing"
  fi
  echo "runs per point: $PGO_RUNS (interleaved baseline/PGO; best and mean wall-clock ms, smaller is better)"
  echo
  printf '%-22s %10s %10s %10s %10s %10s  %s\n' "benchmark" "base best" "pgo best" "best gain" "base mean" "pgo mean" "byte-identical"
  if [ -n "$PGO_SPEED_BIN" ]; then
    read -r mb sb mp sp <<<"$(pgo_time_pair "$TMP/tour_ax_spd" "$PGO_SPEED_BIN")"
    gain=$(awk -v b="$mb" -v p="$mp" 'BEGIN { if (b <= 0) b = 1; printf "%+.2f%%", (b - p) * 100.0 / b }')
    printf '%-22s %10s %10s %10s %10s %10s  %s\n' "full_tour_speed" "$mb" "$mp" "$gain" "$sb" "$sp" "yes"
  else
    printf '%-22s %10s %10s %10s %10s %10s  %s\n' "full_tour_speed" "n/a" "n/a" "skipped" "n/a" "n/a" "n/a"
  fi
  if [ -n "$PGO_PY_BIN" ]; then
    read -r mb sb mp sp <<<"$(pgo_time_pair "$TMP/tour_ax_py" "$PGO_PY_BIN")"
    gain=$(awk -v b="$mb" -v p="$mp" 'BEGIN { if (b <= 0) b = 1; printf "%+.2f%%", (b - p) * 100.0 / b }')
    printf '%-22s %10s %10s %10s %10s %10s  %s\n' "full_tour_pythonic" "$mb" "$mp" "$gain" "$sb" "$sp" "yes"
  else
    printf '%-22s %10s %10s %10s %10s %10s  %s\n' "full_tour_pythonic" "n/a" "n/a" "skipped" "n/a" "n/a" "n/a"
  fi
  echo
  echo "pipeline: archx <src> --pgo=generate -> training run -> llvm-profdata merge -> archx <src> --pgo=use"
  echo "profiles stored per benchmark:"
  for pname in full_tour_speed full_tour_pythonic; do
    if [ -f "$PGO_DIR/$pname/default.profdata" ]; then
      echo "  ci/out/profiles/$pname/default.profdata"
      echo "  ci/out/profiles/$pname/default.profdata.manifest"
    else
      echo "  ci/out/profiles/$pname/: skipped (not generated on this toolchain)"
    fi
  done
} | tee "$PGO_AB_OUT"
echo

REPORT=$(cat <<EOF
Archx vs Python 3 vs C vs Rust -- head-to-head benchmarks (v${VERSION})
==================================================================

Toolchain
---------
$(python3 --version)
$(clang --version | head -1)
$(rustc --version)
archx v${VERSION} (this repo, cargo build --release)
optimisation: python3 (CPython), clang -O2 -ffp-contract=off for C, rustc -O (= opt-level 2) for Rust, clang -O2 -ffp-contract=off for Archx

1. Scalar loops (benchmarks/primes.*)
-------------------------------------
  - sum of squares 0..20,000,000 mod 1,000,007 + trial-division primes below 400,000
  Output: $(paste -sd ', ' "$TMP/out_pc")

  Language                     Best ms (mean)   vs Python 3   Raw KB   Stripped KB
  Python 3  (python3)              ${PPY_BEST} (${PPY_MEAN})        1.0x          n/a         n/a
  C         (clang -O2)            ${PC_BEST} (${PC_MEAN})        $(speedup_str "$PPY_BEST" "$PC_BEST")          ${PC_KB}          ${PC_SKB}
  Rust      (rustc -O)             ${PR_BEST} (${PR_MEAN})        $(speedup_str "$PPY_BEST" "$PR_BEST")        ${PR_KB}         ${PR_SKB}
  Archx     (archx -O2)            ${PA_BEST} (${PA_MEAN})        $(speedup_str "$PPY_BEST" "$PA_BEST")          ${PA_KB}          ${PA_SKB}

2. Array loops & bounds checking (benchmarks/arrays*)
-----------------------------------------------------
  - 60 rounds of 1,000,000-element vector math + Sieve of Eratosthenes below 5,000,000
  Output: $(paste -sd ', ' "$TMP/out_acr")

  Language                       Best ms (mean)   vs Python 3   Raw KB   Stripped KB
  Python 3    (python3)              ${APY_BEST} (${APY_MEAN})        1.0x          n/a         n/a
  C raw ptr   (unchecked -O2)        ${ACR_BEST} (${ACR_MEAN})        $(speedup_str "$APY_BEST" "$ACR_BEST")          ${ACR_KB}          ${ACR_SKB}
  C checked   (slice struct -O2)     ${ACC_BEST} (${ACC_MEAN})        $(speedup_str "$APY_BEST" "$ACC_BEST")          ${ACC_KB}          ${ACC_SKB}
  Rust        (safe Vec -O)          ${AR_BEST} (${AR_MEAN})        $(speedup_str "$APY_BEST" "$AR_BEST")        ${AR_KB}         ${AR_SKB}
  Archx       (safe [T] -O2)         ${AA_BEST} (${AA_MEAN})        $(speedup_str "$APY_BEST" "$AA_BEST")          ${AA_KB}          ${AA_SKB}

3. Structs (SoA vs AoS), Regions & Prefix-SSO Strings (benchmarks/composite.*)
------------------------------------------------------------------------------
  - 100,000 6-field Body structs x 120 timesteps + 40,000 rounds of arena/string ops
  Output: $(paste -sd ', ' "$TMP/out_cc")

  Language                       Best ms (mean)   vs Python 3   Raw KB   Stripped KB
  Python 3  (python3)              ${CPY_BEST} (${CPY_MEAN})        1.0x          n/a         n/a
  C         (AoS + malloc -O2)     ${CC_BEST} (${CC_MEAN})        $(speedup_str "$CPY_BEST" "$CC_BEST")          ${CC_KB}          ${CC_SKB}
  Rust      (Vec<Body> + String)   ${CR_BEST} (${CR_MEAN})        $(speedup_str "$CPY_BEST" "$CR_BEST")        ${CR_KB}         ${CR_SKB}
  Archx     (SoA + region + SSO)   ${CA_BEST} (${CA_MEAN})        $(speedup_str "$CPY_BEST" "$CA_BEST")          ${CA_KB}          ${CA_SKB}

4. Floating-Point N-Body & OOP Methods in 1:1 Pythonic Syntax (benchmarks/nbody_float.*)
----------------------------------------------------------------------------------------
  - 100,000 7-field f64 Body objects x 60 central-field steps + 64-body all-pairs N-body x 2,000 steps
  Output: $(paste -sd ', ' "$TMP/out_nc")

  Language                       Best ms (mean)   vs Python 3   Raw KB   Stripped KB
  Python 3  (python3)              ${NPY_BEST} (${NPY_MEAN})        1.0x          n/a         n/a
  C         (AoS Body* -O2 -lm)    ${NC_BEST} (${NC_MEAN})        $(speedup_str "$NPY_BEST" "$NC_BEST")          ${NC_KB}          ${NC_SKB}
  Rust      (Vec<Body> -O)         ${NR_BEST} (${NR_MEAN})        $(speedup_str "$NPY_BEST" "$NR_BEST")        ${NR_KB}         ${NR_SKB}
  Archx     (Pythonic class + SoA) ${NA_BEST} (${NA_MEAN})        $(speedup_str "$NPY_BEST" "$NA_BEST")          ${NA_KB}          ${NA_SKB}

5. Planar SIMD Dict & Smart Adaptive Typing (benchmarks/dict_bench.* & dict_dynamic.*)
--------------------------------------------------------------------------------------
  - 120 rounds x 1,024-key str->i64 counts + 32,768-key i64->i64 churn & 40-pass iteration
  Output: $(paste -sd ', ' "$TMP/out_dc")

  Language                            Best ms (mean)   vs Python 3   Raw KB   Stripped KB
  Python 3       (python3 built-in dict)  ${DPY_BEST} (${DPY_MEAN})        1.0x          n/a         n/a
  C              (AoS open-addressing)    ${DC_BEST} (${DC_MEAN})        $(speedup_str "$DPY_BEST" "$DC_BEST")          ${DC_KB}          ${DC_SKB}
  Rust           (std::HashMap -O)        ${DR_BEST} (${DR_MEAN})        $(speedup_str "$DPY_BEST" "$DR_BEST")        ${DR_KB}         ${DR_SKB}
  Archx Static   (Planar SIMD + region)   ${DA_BEST} (${DA_MEAN})        $(speedup_str "$DPY_BEST" "$DA_BEST")          ${DA_KB}          ${DA_SKB}
  Archx Dynamic  (%ArchxAny dict[any])    ${DAD_BEST} (${DAD_MEAN})        $(speedup_str "$DPY_BEST" "$DAD_BEST")          ${DAD_KB}          ${DAD_SKB}

6. 5-Way Full-Feature Tour (examples/comparison/full_tour.* -- v0.1.0 through v0.9.0)
-------------------------------------------------------------------------------------
  - N-body physics + Planar SIMD dict/set + slicing + tuples + T | None + enum/match-case + v0.9.0 pipelines
  Output: $(paste -sd ' | ' "$TMP/out_tc")

  Language                                 Best ms (mean)   vs Python 3   Raw KB   Stripped KB
  Python 3          (full_tour.py)             ${TPY_BEST} (${TPY_MEAN})        1.0x          n/a         n/a
  Archx Pythonic    (1:1 == full_tour.py -O2)  ${TAP_BEST} (${TAP_MEAN})        $(speedup_str "$TPY_BEST" "$TAP_BEST")          ${TAP_KB}          ${TAP_SKB}
  Archx Speed       (SoA + region + enum -O2)  ${TAS_BEST} (${TAS_MEAN})        $(speedup_str "$TPY_BEST" "$TAS_BEST")          ${TAS_KB}          ${TAS_SKB}
  Clang C           (full_tour.c -O2 -lm)      ${TC_BEST} (${TC_MEAN})        $(speedup_str "$TPY_BEST" "$TC_BEST")          ${TC_KB}          ${TC_SKB}
  Rust              (full_tour.rs rustc -O)    ${TR_BEST} (${TR_MEAN})        $(speedup_str "$TPY_BEST" "$TR_BEST")        ${TR_KB}         ${TR_SKB}

7. Comprehensions, Generator Folds, zip & Inline Sorting (benchmarks/pipelines.* -- v0.9.0)
-------------------------------------------------------------------------------------------
  - 9 stages: comprehension build/filter, generator folds (sum/min/max/any/all), zip pairing,
    sorted + sorted(key=...) + reverse, nested comprehension flatten, and dict keys/items folds
  Output: $(paste -sd ', ' "$TMP/out_pc7")

  Language                                 Best ms (mean)   vs Python 3   Raw KB   Stripped KB
  Python 3          (pipelines.py)             ${PPY_BEST} (${PPY_MEAN})        1.0x          n/a         n/a
  Archx Pythonic    (1:1 == pipelines.py -O2)  ${PA7_BEST} (${PA7_MEAN})        $(speedup_str "$PPY_BEST" "$PA7_BEST")          ${PA7_KB}          ${PA7_SKB}
  Clang C           (pipelines.c -O2)          ${PC7_BEST} (${PC7_MEAN})        $(speedup_str "$PPY_BEST" "$PC7_BEST")          ${PC7_KB}          ${PC7_SKB}
  Rust              (pipelines.rs rustc -O)    ${PR7_BEST} (${PR7_MEAN})        $(speedup_str "$PPY_BEST" "$PR7_BEST")        ${PR7_KB}         ${PR7_SKB}
EOF
)

mkdir -p "$(dirname "$OUT")"
printf '%s\n' "$REPORT" | tee "$OUT"
echo
echo "saved -> $OUT"
