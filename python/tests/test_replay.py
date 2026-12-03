# Copyright (c) 2026 Kevin J. Rice
"""Replay every fixture line of the Rust core through the package and compare the bits."""

import ctypes as ct
import os
import struct
from dataclasses import astuple, is_dataclass
from pathlib import Path

import pytest
import ricemath_combustion as api
import test_part1 as part1
from ricemath_combustion import _native as native
from ricemath_combustion._errors import CombustionError

oracle = part1.oracle
VARIABLE = "RICEMATH_COMBUSTION_RESULTS"
SHOWN = 10
FIELDS = 8

# Each function of the results file: the package function has the same name (`_f32` for the f32
# lines); the value is the argument names that the package takes as integers.
INTEGERS = {
    "equilibrium_work_len": ("elements", "species"),
    "solve_dense": ("n",),
    "mach_from_area_ratio": ("supersonic",),
}
PLAIN = """mixture_cp_r mixture_h_r mixture_u_r mixture_s_r frozen_gamma temperature_from_enthalpy
temperature_from_entropy equilibrium_tp equilibrium_hp equilibrium_sp flame_temperature_hp
flame_temperature_uv explosion_pressure_ratio flame_temperature_hp_loss preheat_temperature_hp
cj_detonation element_totals stoichiometric_ratio equivalence_ratio reaction_h_r reaction_ln_kp
reaction_ln_kc reaction_s_r reaction_cp_r arrhenius_rate reverse_rate_constant rate_of_progress
frozen_sound_speed rocket_frozen characteristic_velocity thrust_coefficient exhaust_velocity
area_ratio_from_mach pressure_ratio_from_mach normal_shock mach_from_shock_pressure_ratio
rocket_shifting"""
TABLE = dict.fromkeys(PLAIN.split(), ()) | INTEGERS
# The last list argument of these functions takes all the remaining slots of the record.
FINAL = {
    "solve_dense": "b",
    "element_totals": "b",
    "stoichiometric_ratio": "oxidizer",
    "rate_of_progress": "nu",
    "flame_temperature_hp": "products",
    "flame_temperature_uv": "products",
}
RENAMED = {"pa_pc": "ambient_pc"}


def results_path() -> Path:
    """Return the results file of the pytest step, or fail with the name of the variable."""
    value = os.environ.get(VARIABLE)
    if not value:
        pytest.fail(f"{VARIABLE} is not set: the pytest step of the gate writes the results file")
    return Path(value)


def read_lines(path: Path) -> tuple[list[list[str]], int]:
    """Split the file into the `R` records (without the tag) and the count of the END line."""
    records, end = [], -1
    for line in path.read_text().splitlines():
        if line.startswith("END "):
            end = int(line[4:])
        elif line:
            fields = line.split("\t")
            if fields[0] != "R" or len(fields) != FIELDS:
                pytest.fail(f"bad line: {line[:80]}")
            records.append(fields[1:])
    return records, end


def bits_of(value: float) -> str:
    """Return the 16 hex digits of a double."""
    return struct.pack(">d", value).hex()


def slots_of(field: str) -> list[float]:
    """Decode a comma list of 16-digit hex patterns."""
    return [struct.unpack(">d", bytes.fromhex(v))[0] for v in field.split(",")]


def decode(name: str, values: list[float], types: dict, species_oracle: ct.CDLL) -> dict:
    """Turn the numbered record into the named arguments of the package function."""
    base = name.removesuffix("_f32")
    values = values.copy()

    def take(count: int) -> list[float]:
        return [values.pop(0) for _ in range(min(count, len(values)))]

    def listed() -> list[float]:
        return take(int(take(1)[0]))

    arguments = {}
    for key, kind in native.PROTOTYPES[name][0]:
        if key == "out" or key.endswith("_len"):
            continue
        if kind in {"t", "y"}:
            thermo = [
                part1.species(take(17), types, species_oracle) for _ in range(int(take(1)[0]))
            ]
            value = thermo
            if kind == "y":
                formula, totals = listed(), listed()
                buffers = [(types["t"]._type_ * len(thermo))(*thermo)]
                buffers += [(types["s"] * len(v))(*v) for v in (formula, totals)]
                value = types["y"](*(part for v in buffers for part in (v, len(v))))
        elif kind == "o":
            value = types["o"](take(1)[0], int(take(1)[0]))
        elif kind in {"p", "b"}:
            final = key in {"b", "work"} or FINAL.get(base) == key
            value = take(len(values)) if final else listed()
        else:
            value = take(1)[0]
            if key in TABLE[base]:
                value = int(value)
        arguments[RENAMED.get(key, key)] = value
    return arguments


def values_of(name: str, arguments: dict, value: object) -> list[float]:
    """Collect the result slots in the order that the Rust core writes them."""
    base = name.removesuffix("_f32")
    if base == "element_totals":
        return arguments["b"]
    if base == "solve_dense":
        return arguments["a"] + arguments["b"]
    if is_dataclass(value) and not isinstance(value, type):
        values: list[float] = list(astuple(value))
    elif isinstance(value, (float, int)):
        values = [value]
    else:
        pytest.fail("expected a numeric result")
    if base == "rocket_shifting" or (
        base.startswith("equilibrium_") and base != "equilibrium_work_len"
    ):
        values += arguments["n"] + arguments["work"]
    if name.endswith("_f32") and base != "equilibrium_work_len":
        values = [struct.unpack("<f", struct.pack("<f", v))[0] for v in values]
    return values


def compare(record: list[str], species_oracle: ct.CDLL) -> list[str]:
    """Replay one record through the package; return the differences (empty when equal)."""
    kind, base, label, args, results, status, detail = record
    name = base + ("_f32" if kind == "f32" else "")
    at = f"{kind} {base} {label}"
    types = native.TYPES["_f32" if kind == "f32" else ""]
    function = getattr(api, name)
    arguments = decode(name, slots_of(args), types, species_oracle)
    try:
        value = function(**arguments)
    except CombustionError as error:
        found = (str(error.status & 255), error.name or "-")
        if found == (status, detail):
            return []
        return [f"{at}: error {found}, native {(status, detail)}"]
    if status != "0":
        return [f"{at}: no error, native status {status}"]
    have = ",".join(bits_of(v) for v in values_of(name, arguments, value)) or "-"
    if have != results:
        return [f"{at}: bits {have}, native {results}"]
    return []


def test_fixture_rows_replay(oracle: ct.CDLL) -> None:
    """Given the results file, when each R line is replayed, then status, bits and detail equal."""
    records, end = read_lines(results_path())
    differences = []
    for record in records:
        differences += compare(record, oracle)
    if differences:
        shown = "\n".join(differences[:SHOWN])
        pytest.fail(f"{len(differences)} of {len(records)} lines differ (first {SHOWN}):\n{shown}")
    part1.require(len(records) == end, f"{len(records)} R lines, END {end}")


def test_every_function_covered() -> None:
    """Given the file, when read, then every function has a table entry and R equals END."""
    records, end = read_lines(results_path())
    names = {record[1] for record in records}
    part1.require(not names - TABLE.keys(), f"no table entry: {sorted(names - TABLE.keys())}")
    part1.require(not TABLE.keys() - names, f"no line: {sorted(TABLE.keys() - names)}")
    for name in TABLE:
        part1.require(callable(getattr(api, name)) and callable(getattr(api, name + "_f32")), name)
    part1.require(len(records) == end, f"{len(records)} R lines, END {end}")
