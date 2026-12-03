# Copyright (c) 2026 Kevin J. Rice
"""Compare concurrent calls with serial results for every native fixture record."""

import ctypes as ct
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import ricemath_combustion as api
import test_replay as replay
from ricemath_combustion import _native as native
from ricemath_combustion._errors import CombustionError

oracle = replay.oracle


def observe(record: list[str], species_oracle: ct.CDLL) -> tuple:
    """Call with fresh mutable arguments and retain result bits or error diagnostics."""
    kind, base, _, slots, *_ = record
    name = base + ("_f32" if kind == "f32" else "")
    types = native.TYPES["_f32" if kind == "f32" else ""]
    arguments = replay.decode(name, replay.slots_of(slots), types, species_oracle)
    try:
        value = getattr(api, name)(**arguments)
    except CombustionError as error:
        return type(error), error.status, error.name
    return tuple(replay.bits_of(v) for v in replay.values_of(name, arguments, value))


def test_threads_equal_serial_bits(oracle: ct.CDLL) -> None:
    """Given eight threads, when every R line runs four times, then serial bits match in 20 s."""
    started = monotonic()
    records, end = replay.read_lines(replay.results_path())
    assert records and len(records) == end
    serial = [observe(record, oracle) for record in records]

    # The C library has no state; each call makes its own detail struct. ctypes releases
    # the lock during C calls (Python Thermo callbacks reacquire it for their execution).
    def concurrent(record: list[str]) -> tuple:
        return observe(record, oracle)

    with ThreadPoolExecutor(max_workers=8) as pool:
        for index, found in enumerate(pool.map(concurrent, records * 4)):
            assert found == serial[index % len(records)], records[index % len(records)][:3]
    assert monotonic() - started < 20
