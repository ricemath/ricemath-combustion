#!/usr/bin/env bash
# Build and test the Fortran package against the C library. Usage: fortran/run_tests.sh RESULTS_TSV
# The C library must be built first: cargo build --release -p ricemath-combustion-capi
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
export PATH="$PATH:$HOME/.local/rlang/bin"
export RICEMATH_COMBUSTION_RESULTS="${1:?results file}"
export FPM_FFLAGS="-std=f2018 -Wall -Wextra -Werror -fcheck=all"
export FPM_LDFLAGS="-L$root/target/release"
export LD_LIBRARY_PATH="$root/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
cd "$root/fortran"
fpm test --build-dir "$root/target/fortran"
