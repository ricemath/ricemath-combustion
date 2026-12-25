#!/usr/bin/env bash
# Build and run the COBOL tests against the C library. Usage: cobol/run_tests.sh RESULTS_TSV
# The C library must be built first: cargo build --release -p ricemath-combustion-capi
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
results="$1"
cobc --version | head -1 | grep -E 'GnuCOBOL\) ([3-9]|[1-9][0-9])\.' >/dev/null \
  || { echo "gate: ERROR: cobc is not GnuCOBOL 3 or later" >&2; exit 1; }
mkdir -p "$root/target/cobol"

cobc -x -j="$results" -free -fstatic-call -I "$root/cobol/copybooks" \
  -o "$root/target/cobol/check_replay" "$root/cobol/test/check_replay.cob" \
  "$root/target/release/libricemath_combustion_capi.a" -lm -ldl -lpthread
cobc -x -free -fstatic-call -I "$root/cobol/copybooks" \
  -o "$root/target/cobol/check_functions" "$root/cobol/test/check_functions.cob" \
  "$root/cobol/shim/rm_cobol_shim.c" -I "$root/capi/include" \
  "$root/target/release/libricemath_combustion_capi.a" -lm -ldl -lpthread
(cd "$root" && "$root/target/cobol/check_functions")
cobc -x -free -fstatic-call -I "$root/cobol/copybooks" -I "$root/capi/include" \
  -o "$root/target/cobol/check_uncertain" "$root/cobol/test/check_uncertain.cob" \
  "$root/cobol/shim/rm_cobol_note.c" \
  "$root/target/release/libricemath_combustion_capi.a" -lm -ldl -lpthread
(cd "$root" && "$root/target/cobol/check_uncertain")
cobc -x -free -fstatic-call -I "$root/cobol/copybooks" -I "$root/capi/include" \
  -o "$root/target/cobol/uncertain_example" "$root/cobol/examples/uncertain_example.cob" \
  "$root/cobol/shim/rm_cobol_note.c" "$root/target/release/libricemath_combustion_capi.a" -lm -ldl -lpthread
(cd "$root" && "$root/target/cobol/uncertain_example")
cobc -x -free -fstatic-call -I "$root/cobol/copybooks" \
  -o "$root/target/cobol/check_falloff" "$root/cobol/test/check_falloff.cob" \
  "$root/target/release/libricemath_combustion_capi.a" -lm -ldl -lpthread
(cd "$root" && "$root/target/cobol/check_falloff")
cobc -x -free -fstatic-call -I "$root/cobol/copybooks" \
  -o "$root/target/cobol/function_examples" "$root/cobol/examples/function_examples.cob" \
  "$root/target/release/libricemath_combustion_capi.a" -lm -ldl -lpthread
# Given the page cobol/README.md, when its example runs, then the printed lines equal the page.
"$root/target/cobol/function_examples" > "$root/target/cobol/function_examples.out"
python3 -I - "$root/cobol/README.md" "$root/target/cobol/function_examples.out" <<'PY'
import sys
page = open(sys.argv[1], encoding="utf-8").read()
lines = open(sys.argv[2], encoding="utf-8").read()
if lines not in page:
    sys.exit("gate: ERROR: the example output of cobol/README.md differs from the program")
PY
