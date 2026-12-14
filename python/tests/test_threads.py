# Copyright (c) 2026 Kevin J. Rice
"""Compare concurrent calls with serial results for every native fixture record."""

import ctypes as ct
import subprocess
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import pyrmathcombustion as api
import pytest
import test_replay as replay
from pyrmathcombustion import _native as native
from pyrmathcombustion._errors import CombustionError

oracle = replay.oracle


def configure_native_species(monkeypatch: pytest.MonkeyPatch) -> None:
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
    output = replay.part1.ROOT / "target/python/threads.so"
    subprocess.run(
        ["/usr/bin/env", "cc", "-shared", "-fPIC", "-xc", "-", "-otarget/python/threads.so"],
        input=source,
        text=True,
        check=True,
        timeout=10,
    )
    callbacks = ct.CDLL(str(output))
    contexts = []  # Retain native callback contexts until the monkeypatch is undone.
    species_cache = {}
    # The ABI types and stateless callbacks are shared; only each context's data varies.
    adapters = {}
    for precision in ("", "_f32"):
        types = native.TYPES[precision]
        scalar = types["s"]
        suffix = "32" if scalar == ct.c_float else "64"
        context_type = type(
            "Context", (ct.Structure,), {"_fields_": [("eval", ct.c_void_p), ("r", scalar * 17)]}
        )
        adapters[scalar] = context_type, types["f"](("callback" + suffix, callbacks))

    def species(record: list[float], types: dict, species_oracle: ct.CDLL) -> object:
        scalar = types["s"]
        key = scalar, tuple(record)
        if key in species_cache:
            return species_cache[key]
        suffix = "32" if scalar == ct.c_float else "64"
        context_type, callback = adapters[scalar]
        context = context_type(
            ct.cast(getattr(species_oracle, "eval" + suffix), ct.c_void_p),
            (scalar * 17)(*record),
        )
        contexts.append(context)
        adapted = types["t"]._type_(
            ct.cast(ct.pointer(context), ct.c_void_p), record[0], record[2], callback
        )
        # Species coefficients and callbacks are immutable; writable call buffers stay fresh.
        species_cache[key] = adapted
        return adapted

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


def test_threads_equal_serial_bits(oracle: ct.CDLL, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given eight threads, when every R line runs four times, then serial bits match in 20 s."""
    started = monotonic()
    configure_native_species(monkeypatch)
    records, end = replay.read_lines(replay.results_path())
    assert records
    assert len(records) == end
    # Check the adapter against the native records as well as comparing serial and threads.
    for record in records:
        assert not replay.compare(record, oracle), record[:3]
    serial = [observe(record, oracle) for record in records]

    # The C library has no state; each call makes its own detail struct. ctypes releases
    # the lock during C calls. Native test callbacks keep species evaluation concurrent too.
    def concurrent(worker: int) -> None:
        # Keep eight workers busy without scheduling a Future for each short C call.
        # Each repetition still decodes fresh writable arguments for every record.
        for index in range(worker, len(records) * 4, 8):
            position = index % len(records)
            record = records[position]
            assert observe(record, oracle) == serial[position], record[:3]

    with ThreadPoolExecutor(max_workers=8) as pool:
        # Consume the iterator so assertion failures from every worker reach pytest.
        list(pool.map(concurrent, range(8)))
    elapsed = monotonic() - started
    assert elapsed < 20, f"thread replay took {elapsed:.3f} s (limit: 20 s)"
