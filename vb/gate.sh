#!/usr/bin/env bash
# Gate of the Visual Basic package: build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

OUT="$PWD/target/vb"
mkdir -p "$OUT"
NOSRC="$OUT/nosrc"
rm -rf "$NOSRC"
mkdir -p "$NOSRC" "$OUT/example"

echo "Visual Basic: build the C library"
cargo build --release --offline --locked -p ricemath-combustion-capi
LIB="$PWD/target/release/libricemath_combustion_capi.so"
[ -f "$LIB" ] || { echo "Visual Basic gate: $LIB was not built" >&2; exit 1; }

# The replay data are the files that the C# step reads: tests/fixtures and tests/data.
# No command of the C# step writes them, so there is nothing to write here.

TESTS=vb/tests/RiceMath.Combustion.Vb.Tests.vbproj
EXAMPLE=vb/example/Example.vbproj
for p in "$TESTS" "$EXAMPLE"; do
  dotnet restore "$p" --force-evaluate "-p:RestoreSources=$NOSRC"
  dotnet build "$p" --no-restore -c Release -warnaserror
done

echo "Visual Basic: tests"
RICEMATH_COMBUSTION_LIB="$LIB" dotnet "$OUT/bin/RiceMath.Combustion.Vb.Tests/Release/net10.0/RiceMath.Combustion.Vb.Tests.dll"

echo "Visual Basic: the example of the page"
python3 -I - "$OUT/example" <<'PY'
import pathlib
import re
import sys

text = pathlib.Path("vb/README.md").read_text(encoding="utf-8")
start = text.index("## Quick start")
code = re.search(r"```vb\n(.*?)```", text[start:], re.DOTALL)
want = re.search(r"Output:\n\n```text\n(.*?)```", text[start:], re.DOTALL)
if not code or not want:
    sys.exit("Visual Basic gate: the page has no example or no output")
out = pathlib.Path(sys.argv[1])
(out / "expected.txt").write_text(want.group(1), encoding="utf-8")
(out / "page.vb").write_text(code.group(1), encoding="utf-8")
PY
# The example project of vb/example holds the same code as the page: compare the two.
diff -u "$OUT/example/page.vb" vb/example/Program.vb
RICEMATH_COMBUSTION_LIB="$LIB" dotnet "$OUT/bin/Example/Release/net10.0/Example.dll" > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt"
echo "Visual Basic gate: ok"
