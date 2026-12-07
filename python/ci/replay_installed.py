# Copyright (c) 2026 Kevin J. Rice
"""Run `python/tests/test_replay.py` against the installed wheel of `pyrmcombustion`.

The running Python must have the wheel installed. The test runs from `target/wheel-replay/`
(outside `python/`) with `RICEMATH_COMBUSTION_LIB` and `PYTHONPATH` unset, so the package and
its C library come from the wheel and not from the checkout.
"""

import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def main() -> int:
    """Check where the package loads from, then run the replay test; return its status."""
    env = {k: v for k, v in os.environ.items() if k not in {"RICEMATH_COMBUSTION_LIB", "PYTHONPATH"}}
    env["PYTHONDONTWRITEBYTECODE"] = "1"
    work = ROOT / "target/wheel-replay"
    (ROOT / "target/python").mkdir(parents=True, exist_ok=True)
    work.mkdir(parents=True, exist_ok=True)
    results = env.get("RICEMATH_COMBUSTION_RESULTS")
    if not results:
        results = str(ROOT / "target/python/fixture_results.tsv")
        command = ["cargo", "run", "--locked", "--quiet", "-p", "ricemath-combustion-wasm"]
        output = subprocess.run(
            [*command, "--example", "fixture_results"], cwd=ROOT, check=True, capture_output=True
        )
        Path(results).write_bytes(output.stdout)
        env["RICEMATH_COMBUSTION_RESULTS"] = results
    probe = "import pyrmcombustion, pyrmcombustion._native as n; print(pyrmcombustion.__file__)"
    found = subprocess.run(
        [sys.executable, "-c", probe], cwd=work, env=env, check=True, capture_output=True, text=True
    ).stdout.strip()
    library = Path(found).parent / "_lib"
    if Path(found).is_relative_to(ROOT / "python") or not any(library.glob("*")):
        print(f"pyrmcombustion does not load from an installed wheel: {found}")
        return 1
    print(f"pyrmcombustion loads from {found}")
    test = ROOT / "python/tests/test_replay.py"
    pytest = [sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", str(test)]
    return subprocess.run(pytest, cwd=work, env=env, check=False).returncode


if __name__ == "__main__":
    sys.exit(main())
