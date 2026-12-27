#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "Kotlin gate: javac is not installed" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "Kotlin gate: java is not installed" >&2; exit 1; }
KOTLINC_REAL="$(readlink -f "$(command -v kotlinc)")"
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "Kotlin gate: kotlin-stdlib.jar is not in $(dirname "$STDLIB")" >&2; exit 1; }

OUT="$PWD/target/kotlin"
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/test" "$OUT/example"

echo "Kotlin: the generated files agree with the generator"
python3 -I tools/gen_kotlin.py --check

echo "Kotlin: build the C library"
cargo build --release --offline --locked -p ricemath-combustion-capi
LIB="$PWD/target/release/libricemath_combustion_capi.so"
[ -f "$LIB" ] || { echo "Kotlin gate: $LIB was not built" >&2; exit 1; }

# The replay data are the files that the Java step reads: tests/fixtures and tests/data.
# No command of the Java step writes them, so there is nothing to write here.

echo "Kotlin: compile"
javac --release 22 -d "$OUT/java" java/src/main/java/com/ricemath/combustion/*.java
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" \
  kotlin/src/main/kotlin/com/ricemath/combustion/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$OUT/classes:$OUT/java" -d "$OUT/test" \
  kotlin/src/test/kotlin/*.kt

CP="$OUT/classes:$OUT/java:$STDLIB"
run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.combustion.lib="$LIB" "$@"
}
for t in coverage replay errors page; do
  echo "Kotlin: test $t"
  run -cp "$OUT/test:$CP" TestMainKt "$t"
done

echo "Kotlin: the example of the page"
python3 -I - "$OUT/example" <<'PY'
import pathlib
import re
import sys

text = pathlib.Path("kotlin/README.md").read_text(encoding="utf-8")
start = text.index("## Quick start")
code = re.search(r"```kotlin\n(.*?)```", text[start:], re.DOTALL)
want = re.search(r"It prints:\n\n```text\n(.*?)```", text[start:], re.DOTALL)
if not code or not want:
    sys.exit("Kotlin gate: the page has no example or no output")
out = pathlib.Path(sys.argv[1])
(out / "Example.kt").write_text(code.group(1), encoding="utf-8")
(out / "expected.txt").write_text(want.group(1), encoding="utf-8")
PY
kotlinc -Werror -jvm-target 22 -cp "$OUT/classes:$OUT/java" -d "$OUT/example" "$OUT/example/Example.kt"
run -cp "$OUT/example:$CP" ExampleKt > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt"
echo "Kotlin gate: ok"
