#!/usr/bin/env bash
# Install the pyrmathcombustion source package with NO built C library and run the replay on it.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail

[[ $# -eq 2 ]] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
folder="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
[[ -f "$results" ]] || { echo "results file not found: $results" >&2; exit 2; }
shopt -s nullglob
archives=("$folder"/*.tar.gz)
[[ ${#archives[@]} -eq 1 ]] || { echo "expected one .tar.gz in $folder, found ${#archives[@]}" >&2; exit 1; }

work="$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")"
trap 'rm -rf "$work"' EXIT
unset RICEMATH_COMBUSTION_LIB PYTHONPATH

python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "${archives[0]}"
else
  # maturin is only a program: unpack, build the wheel offline and install that wheel.
  mkdir "$work/unpacked"
  tar -xzf "${archives[0]}" -C "$work/unpacked"
  src=("$work"/unpacked/*/)
  (cd "${src[0]}" && maturin build --release --offline --out "$work/wheels")
  "$py" -m pip install --quiet --no-deps --no-index --find-links "$work/wheels" pyrmathcombustion
fi

# Run from a folder that is not the repository, so the checkout is never imported.
mkdir "$work/run"
cd "$work/run"
site="$("$py" -I -c 'import importlib.util as u, pathlib; print(pathlib.Path(u.find_spec("pyrmathcombustion").origin).parent)')"
[[ ! -e "$site/_lib" ]] || { echo "the install holds _lib/: $site/_lib" >&2; exit 1; }
"$py" -I - <<'PY'
import importlib.util
import sys

import pyrmathcombustion
from pyrmathcombustion import _native

module = importlib.util.find_spec("pyrmathcombustion._native_pyo3").origin
loaded = _native.LIB._name
if loaded != module:
    sys.exit(f"the ctypes layer loaded {loaded}, not the module file {module}")
print(f"ctypes layer loaded the module file {module}; backend {pyrmathcombustion.BACKEND}")
PY
# The test builds its oracle with cargo, so it runs below the repository; the installed package
# comes first (the checkout python/ is not on the path).
mkdir -p "$root/target/sdist-replay"
cd "$root/target/sdist-replay"
RICEMATH_COMBUSTION_RESULTS="$results" PYTHONDONTWRITEBYTECODE=1 \
  "$py" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
