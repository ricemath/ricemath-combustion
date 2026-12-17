#!/usr/bin/env bash
# Build the C library, install the R package into target/r and run its tests.
# Run from anywhere; the gate calls it.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target}"
OUT="$ROOT/target/r"
export PATH="$PATH:$HOME/.local/rlang/bin"

python3 -I "$ROOT/r/tools/gen_wrappers.py" --check
cargo build -q -j 2 --release --manifest-path "$ROOT/Cargo.toml" -p ricemath-combustion-capi

mkdir -p "$OUT/lib" "$OUT/build"
export RICEMATH_COMBUSTION_INCLUDE="$ROOT/capi/include"
export RICEMATH_COMBUSTION_LIB="$TARGET/release/libricemath_combustion_capi.a"
export RICEMATH_COMBUSTION_FIXTURES="$ROOT/go/testdata/fixtures"
python3 -I "$ROOT/r/tools/gen_readme.py" --check
export RICEMATH_COMBUSTION_C_RESULTS="$OUT/c_results.txt"
cc -std=c11 -Wall -Wextra -Werror -I "$ROOT/capi/include" "$ROOT/r/tests/c_results.c" \
  "$RICEMATH_COMBUSTION_LIB" -lpthread -ldl -lm -o "$OUT/build/c_results"
"$OUT/build/c_results" >"$RICEMATH_COMBUSTION_C_RESULTS"
# R CMD build copies the sources, so no object file is written into r/.
(cd "$OUT/build" && R CMD build --no-manual --no-build-vignettes "$ROOT/r")
R CMD INSTALL --library="$OUT/lib" "$OUT"/build/ricemathcombustion_*.tar.gz
export R_LIBS="$OUT/lib${R_LIBS:+:$R_LIBS}"
cd "$ROOT/r/tests"
Rscript -e 'testthat::test_dir("testthat", package = "ricemathcombustion", load_package = "installed", stop_on_failure = TRUE, stop_on_warning = TRUE)'
