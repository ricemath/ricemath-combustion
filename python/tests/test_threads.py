# Copyright (c) 2026 Kevin J. Rice
"""Compare concurrent calls with serial results for every native fixture record."""

import ctypes as ct
import subprocess
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import pytest
import ricemath_combustion as api
import test_replay as replay
from ricemath_combustion import _native as native
from ricemath_combustion._errors import CombustionError

oracle = replay.oracle


@pytest.fixture
def native_species(oracle: ct.CDLL, monkeypatch: pytest.MonkeyPatch) -> None:
    """Adapt the replay's Rust species callbacks in C to avoid Python lock contention."""
    # Only the callback ABI is adapted; all species evaluations still use the replay oracle.
    source = ""
    for suffix, scalar in (("64", "double"), ("32", "float")):
        types = ", ".join(["int"] + [scalar] * 18)
        values = ", ".join(f"c->r[{i}]" for i in range(17))
        source += f"""
        typedef {scalar} (*Eval{suffix})({types});
        struct Context{suffix} {{ Eval{suffix} eval; {scalar} r[17]; }};
        {scalar} callback{suffix}(void *p, int kind, {scalar} t) {{
            struct Context{suffix} *c = p;
            return c->eval(kind, t, {values});
        }}
        """
    subprocess.run(
        [
            "/usr/bin/env",
            "cc",
            "-shared",
            "-fPIC",
            "-x",
            "c",
            "-",
            "-o",
            "target/python/thread_callbacks.so",
        ],
        input=source,
        text=True,
        check=True,
        timeout=10,
    )
    callbacks = ct.CDLL(str(replay.part1.ROOT / "target/python/thread_callbacks.so"))
    callbacks.keepalive = oracle

    def species(record: list[float], types: dict, species_oracle: ct.CDLL) -> object:
        scalar = types["s"]
        suffix = "32" if scalar == ct.c_float else "64"
        context_type = type(
            "Context", (ct.Structure,), {"_fields_": [("eval", ct.c_void_p), ("r", scalar * 17)]}
        )
        context = context_type(
            ct.cast(getattr(species_oracle, "eval" + suffix), ct.c_void_p),
            (scalar * 17)(*record),
        )
        callback = types["f"](("callback" + suffix, callbacks))
        value = types["t"]._type_(
            ct.cast(ct.pointer(context), ct.c_void_p), record[0], record[2], callback
        )
        value.keepalive = context, callbacks, species_oracle
        return value

    monkeypatch.setattr(replay.part1, "species", species)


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


@pytest.mark.usefixtures("native_species")
def test_threads_equal_serial_bits(oracle: ct.CDLL) -> None:
    """Given eight threads, when every R line runs four times, then serial bits match in 20 s."""
    started = monotonic()
    records, end = replay.read_lines(replay.results_path())
    assert records
    assert len(records) == end
    # Check the adapter against the native records as well as comparing serial and threads.
    for record in records:
        assert not replay.compare(record, oracle), record[:3]
    serial = [observe(record, oracle) for record in records]

    # The C library has no state; each call makes its own detail struct. ctypes releases
    # the lock during C calls. Native test callbacks keep species evaluation concurrent too.
    def concurrent(record: list[str]) -> tuple:
        return observe(record, oracle)

    with ThreadPoolExecutor(max_workers=8) as pool:
        for index, found in enumerate(pool.map(concurrent, records * 4)):
            assert found == serial[index % len(records)], records[index % len(records)][:3]
    assert monotonic() - started < 20
