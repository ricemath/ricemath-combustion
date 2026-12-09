# Copyright (c) 2026 Kevin J. Rice
"""Run the replay and the wheel tests against the installed wheel of `pyrmathcombustion`.

The running Python must have the wheel installed, and the package must use the compiled
module `pyrmathcombustion._native_pyo3`. The test runs from `target/wheel-replay/`
(outside `python/`) with `RICEMATH_COMBUSTION_LIB` and `PYTHONPATH` unset, so the package and
its C library come from the wheel and not from the checkout.
"""

import asyncio
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


async def run(
    command: list[str], cwd: Path, env: dict[str, str] | None = None, *, capture: bool = False
) -> tuple[int, bytes]:
    """Run command without a shell; return its status and, with capture, its standard output."""
    pipe = asyncio.subprocess.PIPE if capture else None
    process = await asyncio.create_subprocess_exec(
        *command, cwd=cwd, env=env, stdout=pipe, stderr=pipe
    )
    stdout, _ = await process.communicate()
    return await process.wait(), stdout or b""


def output_of(command: list[str], cwd: Path, env: dict[str, str] | None = None) -> bytes:
    """Return the standard output of command; raise CalledProcessError when it fails."""
    status, stdout = asyncio.run(run(command, cwd, env, capture=True))
    if status:
        raise subprocess.CalledProcessError(status, command, stdout)
    return stdout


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
        command = [
            "cargo",
            "run",
            "--locked",
            "--quiet",
            "-p",
            "ricemath-combustion-wasm",
            "--example",
            "fixture_results",
        ]
        output = output_of(command, ROOT)
        Path(results).write_bytes(output)
        env["RICEMATH_COMBUSTION_RESULTS"] = results
    probe = "import pyrmathcombustion as p; print(p.BACKEND); print(p.__file__)"
    probe_lines = output_of([sys.executable, "-c", probe], work, env).decode().split()
    backend, found = probe_lines
    library = Path(found).parent / "_lib"
    if Path(found).is_relative_to(ROOT / "python") or not any(library.glob("*")):
        sys.stdout.write(f"pyrmathcombustion does not load from an installed wheel: {found}\n")
        return 1
    if backend != "pyrmathcombustion._native_pyo3":
        sys.stdout.write(
            f"the installed wheel uses {backend}, not pyrmathcombustion._native_pyo3\n"
        )
        return 1
    sys.stdout.write(f"pyrmathcombustion loads from {found} and uses {backend}\n")
    tests = [str(ROOT / "python/tests" / name) for name in ("test_replay.py", "test_pyo3_wheel.py")]
    command = [sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", "-rs", *tests]
    status, _ = asyncio.run(run(command, work, env))
    return status


if __name__ == "__main__":
    sys.exit(main())
