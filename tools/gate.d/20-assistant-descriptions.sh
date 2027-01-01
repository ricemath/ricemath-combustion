# Copyright (c) 2026 Kevin J. Rice
# Use the Python package-test environment; isolated mode ignores PYTHONPATH.
set -eu
printf '\n== assistant: function coverage, examples and question search\n'
export PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1
export RICEMATH_COMBUSTION_LIB="$PWD/target/release/libricemath_combustion_capi.so"
python3 tools/check_assistant.py pyrmathcombustion --self-test
python3 tools/check_assistant.py pyrmathcombustion
