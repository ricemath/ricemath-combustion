# Copyright (c) 2026 Kevin J. Rice
"""Run the replay and the wheel tests against the installed wheel of `pyrmathcombustion`.

The running Python must have the wheel installed, and the package must use the compiled
module `pyrmathcombustion._native_pyo3`. The test runs from `target/wheel-replay/`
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
    unset = {"RICEMATH_COMBUSTION_LIB", "PYTHONPATH"}
    env = {k: v for k, v in os.environ.items() if k not in unset}
    env["PYTHONDONTWRITEBYTECODE"] = "1"
    work = ROOT / "target/wheel-replay"
    (ROOT / "target/python").mkdir(parents=True, exist_ok=True)
    work.mkdir(parents=True, exist_ok=True)
    results = env.get("RICEMATH_COMBUSTION_RESULTS")
    if not results:
        results = str(ROOT / "target/python/fixture_results.tsv")
        output = subprocess.run(
            [
                "cargo",
                "run",
                "--locked",
                "--quiet",
                "-p",
                "ricemath-combustion-wasm",
                "--example",
                "fixture_results",
            ],
            cwd=ROOT,
            check=True,
            capture_output=True,
        )
        Path(results).write_bytes(output.stdout)
        env["RICEMATH_COMBUSTION_RESULTS"] = results
    probe = "import pyrmathcombustion as p; print(p.BACKEND); print(p.__file__)"
    probe_lines = subprocess.run(
        [sys.executable, "-c", probe],
        cwd=work,
        env=env,
        check=True,
        capture_output=True,
        text=True,
    ).stdout.split()
    backend, found = probe_lines
    library = Path(found).parent / "_lib"
    if Path(found).is_relative_to(ROOT / "python") or not any(library.glob("*")):
        sys.stdout.write(f"pyrmathcombustion does not load from an installed wheel: {found}\n")
        return 1
    if backend != "pyrmathcombustion._native_pyo3":
        sys.stdout.write(f"the installed wheel uses {backend}, not pyrmathcombustion._native_pyo3\n")
        return 1
    sys.stdout.write(f"pyrmathcombustion loads from {found} and uses {backend}\n")
    tests = [str(ROOT / "python/tests" / name) for name in ("test_replay.py", "test_pyo3_wheel.py")]
    return subprocess.run(
        [sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", "-rs", *tests],
        cwd=work,
        env=env,
        check=False,
    ).returncode


if __name__ == "__main__":
    sys.exit(main())
