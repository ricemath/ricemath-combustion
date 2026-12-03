#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay native Rust hex results; no reference numbers are hand-entered."""

import ast
import ctypes as ct
import ctypes.util
import inspect
from decimal import Decimal, localcontext
import os
import struct
import subprocess
import sys
from dataclasses import astuple
from pathlib import Path
from typing import Self, TypeVar

import pytest
import ricemath_combustion as api
from ricemath_combustion import _native as native

MATH = ct.CDLL(ctypes.util.find_library("m"))
MATH.logf.argtypes, MATH.logf.restype = [ct.c_float], ct.c_float
REQUIRED = 2
ROOT = Path(__file__).resolve().parents[2]


N = TypeVar("N", bound="Number")


class Number(float):
    """Round each callback arithmetic operation in the requested precision."""

    scalar = ct.c_double

    def __new__(cls, value: float) -> Self:
        """Round on construction."""
        return super().__new__(cls, cls.scalar(value).value)


for operator, expression in (
    ("add", float.__add__),
    ("sub", float.__sub__),
    ("mul", float.__mul__),
    ("truediv", float.__truediv__),
):
    setattr(Number, "__" + operator + "__", lambda a, b, op=expression: type(a)(op(a, b)))


def species(record: list[float], types: dict) -> object:
    """Supply the NASA7 mathematics with the core's operation order."""
    number = type("Rounded", (Number,), {"scalar": types["s"]})
    values = list(map(number, record))

    def evaluate(_ctx: object, kind: int, temperature: float) -> float:
        t = number(temperature)
        a, b, c, d, e, f, g = values[3:10] if t <= values[1] else values[10:17]
        with localcontext() as context:
            context.prec = 50
            log = number(float(Decimal(float(t)).ln()))
        return (
            a + t * (b + t * (c + t * (d + t * e))),
            a + t * (b / 2 + t * (c / 3 + t * (d / 4 + t * (e / 5)))) + f / t,
            a * log + t * (b + t * (c / 2 + t * (d / 3 + t * (e / 4)))) + g,
            a * (number(1) - log)
            - t * (b / 2 + t * (c / 6 + t * (d / 12 + t * (e / 20))))
            + f / t
            - g,
        )[kind]

    return types["t"]._type_(None, record[0], record[2], types["f"](evaluate))


def decode(name: str, values: list[float], types: dict) -> dict:
    """Decode the existing Rust numbered-call record into named Python arguments."""
    values = values.copy()

    def take(count: int) -> list[float]:
        result, values[:] = values[:count], values[count:]
        return result

    def listed() -> list[float]:
        return take(int(take(1)[0]))

    arguments = {}
    for key in inspect.signature(getattr(api, name)).parameters:
        if key in {"thermo", "system"}:
            thermo = [species(take(17), types) for _ in range(int(take(1)[0]))]
            value = thermo
            if key == "system":
                formula, totals = listed(), listed()
                value = types["y"](
                    (types["t"]._type_ * len(thermo))(*thermo),
                    len(thermo),
                    (types["s"] * len(formula))(*formula),
                    len(formula),
                    (types["s"] * len(totals))(*totals),
                    len(totals),
                )
        elif key == "options":
            value = types["o"](take(1)[0], int(take(1)[0]))
        elif key in {"a", "n", "reactants", "products", "b", "work"} and not (
            key == "n" and name.startswith("solve_dense")
        ):
            final = key in {"b", "work"} or (
                key == "products" and "flame_temperature_" in name and "loss" not in name
            )
            value = take(len(values)) if final else listed()
        else:
            value = take(1)[0]
            if key in {"n", "elements", "species"}:
                value = int(value)
        arguments[key] = value
    return arguments


def rows() -> list:
    """Select two distinct successful input records per function and precision, plus errors."""
    selected, seen = [], {}
    for line in Path(os.environ["RICEMATH_COMBUSTION_RESULTS"]).read_text().splitlines():
        if not line.startswith("R\t"):
            continue
        _, precision, name, label, args, result, status, field = line.split("\t")
        name += "_f32" if precision == "f32" else ""
        if name not in api.__all__:
            continue
        seen.setdefault(name, set())
        if status == "0" and (args in seen[name] or len(seen[name]) >= REQUIRED):
            continue
        seen[name].add(args) if status == "0" else None
        selected.append((name, label, args, result, int(status), field))
    if set(seen) != set(api.__all__) or any(len(inputs) < REQUIRED for inputs in seen.values()):
        pytest.fail("Every function requires two distinct valid native input records")
    return selected


@pytest.mark.parametrize("row", rows())
def test_native_bits(row: tuple) -> None:
    """Given Rust inputs, when ctypes calls, then result bits or native diagnostics match."""
    name, label, args, result, status, field = row
    types = native.TYPES["_f32" if name.endswith("_f32") else ""]
    arguments = decode(
        name,
        [struct.unpack(">d", bytes.fromhex(v))[0] for v in args.split(",")],
        types,
    )
    if status:
        with pytest.raises(api.errors.ERRORS[status]) as caught:
            getattr(api, name)(**arguments)
        error = caught.value
        if error.kind != status or error.name != ("" if field == "-" else field):
            pytest.fail(f"{label}: {error}")
        return
    value = getattr(api, name)(**arguments)
    values = list(astuple(value)) if hasattr(value, "__dataclass_fields__") else [value]
    if name.startswith("solve_dense"):
        values = arguments["a"] + arguments["b"]
    elif name.startswith("equilibrium_") and not name.startswith("equilibrium_work_len"):
        values += arguments["n"] + arguments["work"]
    # These hex bit patterns come from one run of the Rust core, not the oracle tolerances.
    if types["s"] == ct.c_float and not name.startswith("equilibrium_work_len"):
        values = [struct.unpack("<f", struct.pack("<f", v))[0] for v in values]
    if ",".join(struct.pack(">d", float(v)).hex() for v in values) != result:
        pytest.fail(f"{name} {label}: {values} expected {result}")


def test_package_contract() -> None:
    """Given the package, when inspected, then stubs, version and missing-library errors match."""
    tree = ast.parse((ROOT / "python/ricemath_combustion/__init__.pyi").read_text())
    signatures = {
        node.name: [arg.arg for arg in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }
    for name in api.__all__:
        if signatures[name] != list(inspect.signature(getattr(api, name)).parameters):
            pytest.fail(name)
    if f'version = "{api.__version__}"' not in (ROOT / "Cargo.toml").read_text():
        pytest.fail("version mismatch")
    env = dict(os.environ, RICEMATH_COMBUSTION_LIB=str(ROOT / "target/nonexistent-library"))
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_combustion"],
        env=env,
        capture_output=True,
        check=False,
    )
    if result.returncode == 0 or b"LibraryNotFoundError" not in result.stderr:
        pytest.fail("missing library did not fail import")
