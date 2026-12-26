# Copyright (c) 2026 Kevin J. Rice
"""Four threads replay the fixture rows with the same bits as one thread; the GIL stays off."""

import asyncio
import ctypes as ct
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest
import test_replay as replay
import test_threads as base

oracle = replay.oracle
THREADS = 4
PROBE = """
import sys
check = getattr(sys, "_is_gil_enabled", None)
before = None if check is None else check()
import pyrmathcombustion
after = None if check is None else check()
print(before, after)
"""


def test_four_threads_equal_one_thread(oracle: ct.CDLL, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given four threads, when each runs every R line, then each result has the serial bits."""
    base.configure_native_species(monkeypatch)
    records, end = replay.read_lines(replay.results_path())
    assert records
    assert len(records) == end
    serial = [base.observe(record, oracle) for record in records]

    def worker(_: int) -> list[tuple]:
        return [base.observe(record, oracle) for record in records]

    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        runs = list(pool.map(worker, range(THREADS)))
    for run in runs:
        assert run == serial


def test_import_keeps_the_gil_off() -> None:
    """Given the GIL is off before the import, when the package loads, then it is still off."""

    # The command is this interpreter and a fixed probe string: no outside input reaches it.
    async def probe() -> str:
        child = await asyncio.create_subprocess_exec(
            sys.executable, "-c", PROBE, stdout=asyncio.subprocess.PIPE
        )
        out, _ = await asyncio.wait_for(child.communicate(), timeout=30)
        assert child.returncode == 0
        return out.decode()

    before, after = asyncio.run(probe()).split()
    if before != "False":
        pytest.skip(f"the GIL is not off before the import (is_gil_enabled: {before})")
    assert after == "False"
