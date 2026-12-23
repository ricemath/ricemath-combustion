set -e
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
cargo build --offline --locked --release --target $XLL_TARGET -p ricemath-combustion-capi 2>&1 | tail -2
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked --release --target $XLL_TARGET -p ricemath-combustion-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
S=target/$XLL_TARGET/release/libricemath_combustion_capi.a
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c $S $NATIVE -o target/xll/ricemath_combustion.xll
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c excel-xll/tests/docs.c $S $NATIVE -o target/xll/harness.exe
cargo run --offline --locked --quiet -p ricemath-combustion-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX=$PWD/target/xll/wine WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_combustion.xll target/xll/fixture_results.tsv tests/fixtures 2>&1 | tail -40
