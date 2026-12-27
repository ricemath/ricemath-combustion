#!/usr/bin/env bash
# The gate of the PHP package. tools/gate.sh runs it at its end. It works alone in a new clone.
set -euo pipefail
here="${BASH_SOURCE[0]%/*}"
[ "$here" != "${BASH_SOURCE[0]}" ] || here=.
cd "$here/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

step() { echo "== PHP: $*"; }
fail() { echo "PHP gate error: $*" >&2; exit 1; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')"
php -d ffi.enable=1 -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail "the PHP extension ffi is not loaded"

step "generated files are up to date"
python3 -I tools/gen_php.py --check

step "build the C library"
cargo build --release --offline --locked -p ricemath-combustion-capi
LIB="$PWD/target/release/libricemath_combustion_capi.so"
case "$(uname -s)" in
  Darwin*) LIB="$PWD/target/release/libricemath_combustion_capi.dylib" ;;
  MINGW*|MSYS*|CYGWIN*) LIB="$PWD/target/release/ricemath_combustion_capi.dll" ;;
esac
[ -f "$LIB" ] || fail "the C library is missing: $LIB"

# The Java step of tools/gate.sh writes no replay data: it reads tests/fixtures and tests/data.
# The PHP tests read the same files. Their scratch files go to target/php/.
mkdir -p target/php

step "php -l"
while IFS= read -r f; do
  php -l "$f" >/dev/null
done < <(find php -name '*.php' | sort)

step "tests and the example of the page"
for t in coverage replay errors loader page; do
  RICEMATH_COMBUSTION_LIB="$LIB" php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=stderr "php/tests/$t.php"
done
echo "PHP gate ok"
