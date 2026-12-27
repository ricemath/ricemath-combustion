#!/usr/bin/env bash
# Gate of the Swift package: generator check, build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

OUT="$PWD/target/swift"
LIBDIR="$PWD/target/release"

echo "Swift: the generated files agree with the generator"
python3 -I tools/gen_swift.py --check

echo "Swift: build the C library"
cargo build --release --offline --locked -p ricemath-combustion-capi
[ -f "$LIBDIR/libricemath_combustion_capi.so" ] || { echo "Swift gate: the C library was not built" >&2; exit 1; }

# The replay data are the files that the Java step reads: tests/fixtures and tests/data.
# No command of the Java step writes them, so there is nothing to write here.

echo "Swift: tests"
LOG="$OUT.test.log"
mkdir -p "$OUT"
swift test --package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors \
  -Xlinker -L"$LIBDIR" -Xlinker -rpath -Xlinker "$LIBDIR" 2>&1 | tee "$LOG"
COUNT="$(grep -E '^[[:space:]]*Executed [0-9]+ tests?, with 0 failures' "$LOG" | tail -1 | sed -E 's/^[[:space:]]*Executed ([0-9]+) tests?.*/\1/')"
if [ -z "$COUNT" ] || [ "$COUNT" -lt 1 ]; then
  echo "Swift gate: no XCTest test was executed" >&2
  exit 1
fi
if grep -qiE 'skipped|[1-9][0-9]* failures' "$LOG"; then
  echo "Swift gate: a test was skipped or failed" >&2
  exit 1
fi

echo "Swift: the example of the page"
mkdir -p "$OUT/page"
python3 -I - "$OUT/page" <<'PY'
import pathlib
import re
import sys

text = pathlib.Path("swift/README.md").read_text(encoding="utf-8")
start = text.index("## Quick start")
code = re.search(r"```swift\n(.*?)```", text[start:], re.DOTALL)
want = re.search(r"It prints:\n\n```text\n(.*?)```", text[start:], re.DOTALL)
if not code or not want:
    sys.exit("Swift gate: the page has no example or no output")
out = pathlib.Path(sys.argv[1])
(out / "example.swift").write_text(code.group(1), encoding="utf-8")
(out / "expected.txt").write_text(want.group(1), encoding="utf-8")
PY
cmp -s "$OUT/page/example.swift" swift/Sources/RiceMathCombustionExample/main.swift \
  || { echo "Swift gate: the example of the page is not the program RiceMathCombustionExample" >&2; exit 1; }
LD_LIBRARY_PATH="$LIBDIR" "$OUT/debug/RiceMathCombustionExample" > "$OUT/page/actual.txt"
diff -u "$OUT/page/expected.txt" "$OUT/page/actual.txt"
echo "Swift gate: ok"
