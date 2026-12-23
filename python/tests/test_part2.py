#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay reaction and rocket calls against native Rust result bits."""

import ctypes as ct
import inspect
import os
import struct
from dataclasses import astuple
from pathlib import Path

import pyrmathcombustion as api
import pytest
import test_part1 as part1
from pyrmathcombustion import _native as native
from pyrmathcombustion._errors import ERRORS

oracle = part1.oracle
# The ten functions of the last layout rows have their own replay in test_rest.py.
REST = {
    name + suffix
    for name in (
        "equilibrium_condensed_tp",
        "equilibrium_derivatives",
        "equilibrium_ions_tp",
        "equilibrium_newton_tp",
        "equilibrium_newton_hp",
        "equilibrium_newton_sp",
        "equilibrium_sound_speed",
        "reflected_shock",
        "rocket_finite_area",
        "rocket_finite_area_with_options",
    )
    for suffix in ("", "_f32")
}
NAMES = tuple(name for name in tuple(native.PROTOTYPES)[34:-3] if name not in REST)
# Falloff is absent from the results file. test_falloff.py replays tests/data/falloff.tsv.
FALLOFF = {
    name + suffix
    for name in ("falloff_rate_lindemann", "falloff_rate_troe", "falloff_rate_sri")
    for suffix in ("", "_f32")
}
REPLAY = tuple(name for name in NAMES if name not in FALLOFF)


def decode(name: str, values: list[float], types: dict, oracle: ct.CDLL) -> dict:
    """Decode reaction and rocket records without changing their generated inputs."""
    values = values.copy()

    def take(count: int) -> list[float]:
        result, values[:] = values[:count], values[count:]
        return result

    def listed() -> list[float]:
        return take(int(take(1)[0]))

    arguments = {}
    for key, kind in native.PROTOTYPES[name][0]:
        if key == "out" or key.endswith("_len"):
            continue
        if kind in {"t", "y"}:
            thermo = [part1.species(take(17), types, oracle) for _ in range(int(take(1)[0]))]
            value = thermo
            if kind == "y":
                formula, totals = listed(), listed()
                buffers = [(types["t"]._type_ * len(thermo))(*thermo)]
                buffers += [(types["s"] * len(v))(*v) for v in (formula, totals)]
                value = types["y"](*(part for v in buffers for part in (v, len(v))))
        elif kind == "o":
            value = types["o"](take(1)[0], int(take(1)[0]))
        elif kind in {"p", "b"}:
            final = (
                key in {"b", "work"}
                or (key == "oxidizer" and name.startswith("stoichiometric_ratio"))
                or (key == "nu" and name.startswith("rate_of_progress"))
            )
            value = take(len(values)) if final else listed()
        else:
            value = take(1)[0]
            if kind == "i":
                value = int(value)
        arguments["ambient_pc" if key == "pa_pc" else key] = value
    part1.require(not values, name)
    return arguments


def rows() -> list:
    """Require at least two distinct valid Rust inputs for each replayed entry point."""
    records = [
        line.split("\t")[1:]
        for line in Path(os.environ["RICEMATH_COMBUSTION_RESULTS"]).read_text().splitlines()
        if line.startswith("R\t")
    ]
    scoped = [
        (name + ("_f32" if p == "f32" else ""), label, args, result, int(status), field)
        for p, name, label, args, result, status, field in records
        if name + ("_f32" if p == "f32" else "") in REPLAY
    ]
    for name in REPLAY:
        part1.require(
            len({row[2] for row in scoped if row[0] == name and row[4] == 0}) >= part1.REQUIRED,
            name,
        )
    for prefix in ("reaction_", "rocket_frozen", "characteristic_velocity", "rocket_shifting"):
        part1.require(any(row[0].startswith(prefix) and row[4] for row in scoped), prefix)
    return scoped


@pytest.mark.parametrize("row", rows())
def test_native_bits(row: tuple, oracle: ct.CDLL, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given core records, when Python calls, then bits and per-call diagnostics match."""
    name, label, args, result, status, field = row
    types = native.TYPES["_f32" if name.endswith("_f32") else ""]
    inputs = [struct.unpack(">d", bytes.fromhex(v))[0] for v in args.split(",")]
    arguments = decode(name, inputs, types, oracle)
    if status:
        function_name = "rm_combustion_" + name
        original = getattr(native.LIB, function_name)
        captured = []

        def observe(*args: ct.c_void_p) -> int:
            code = original(*args)
            captured.append((code, ct.cast(args[-1], ct.POINTER(native.DETAIL)).contents))
            return code

        monkeypatch.setattr(native.LIB, function_name, observe)
        with pytest.raises(ERRORS[status]) as caught:
            getattr(api, name)(**arguments)
        error = caught.value
        code, detail = captured[0]
        position = (code >> 8) - 1 if code >> 8 else None
        expected = (code, "" if field == "-" else field, detail.reason.decode(), position)
        part1.require((error.status, error.name, error.reason, error.position) == expected, label)
        part1.require(error.name == detail.field.decode(), label)
        part1.require(error.kind_name == native.LIB.rm_combustion_error_kind_name(code).decode())
        return
    value = getattr(api, name)(**arguments)
    if name.startswith("element_totals"):
        part1.require(value is None)
        values = arguments["b"]
    else:
        values = list(astuple(value)) if hasattr(value, "__dataclass_fields__") else [value]
        if name.startswith("rocket_shifting"):
            values += arguments["n"] + arguments["work"]
    # Hex patterns are from one Rust core run; f32 values are rounded with struct.pack("<f", v).
    if types["s"] == ct.c_float:
        values = [struct.unpack("<f", struct.pack("<f", v))[0] for v in values]
    part1.require(",".join(struct.pack(">d", float(v)).hex() for v in values) == result, label)


@pytest.mark.parametrize("name", NAMES)
def test_exports(name: str) -> None:
    """Given the package, when inspected, then every new callable is publicly exported."""
    part1.require(name in api.__all__)
    part1.require(callable(getattr(api, name)))
    part1.require(inspect.signature(getattr(api, name)).parameters)
