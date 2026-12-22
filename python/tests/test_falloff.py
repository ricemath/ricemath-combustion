# Copyright (c) 2026 Kevin J. Rice
"""Replay the built falloff functions through the package.

The expansion note lists the built functions. The rows are `tests/data/falloff.tsv`.
Agreement uses the tolerance of `tests/falloff.rs`: 1e-13 for f64 and 5e-5 for f32,
against both reference columns.
"""

import re
from pathlib import Path

import pyrmathcombustion as api
import pytest
from pyrmathcombustion import _errors

ROOT = Path(__file__).resolve().parents[2]
TABLE = ROOT / "tests" / "data" / "falloff.tsv"
NOTE = ROOT / "docs" / "expansion" / "x69-transport-properties-chemica.md"
F64_TOLERANCE = 1e-13
F32_TOLERANCE = 5e-5
Row = tuple[str, list[float], str, float, float]


def built_names() -> list[str]:
    """Return the Rust function names the expansion note marks as built."""
    names: list[str] = []
    for line in NOTE.read_text(encoding="utf-8").splitlines():
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) < 3 or cells[1] != "built":
            continue
        for token in re.findall(r"`([^`]+)`", cells[2]):
            if "::" not in token:
                continue
            head = token.split("(", 1)[0]
            names.append(head.rsplit("::", 1)[-1].split("<", 1)[0])
    return names


def load_rows() -> list[Row]:
    """Return one record per data row: name, numbers, parameter text, and both references."""
    found: list[Row] = []
    for line in TABLE.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith(("#", "name")):
            continue
        name, k0, kinf, third, temperature, params, reference, route_x = line.split(
            "\t"
        )
        numbers = [float(k0), float(kinf), float(third), float(temperature)]
        found.append((name, numbers, params, float(reference), float(route_x)))
    return found


def arguments(name: str, numbers: list[float], params: str) -> tuple[float, ...]:
    """Build the positional arguments of one falloff call."""
    k0, kinf, third, temperature = numbers
    if name == "falloff_rate_lindemann":
        return (k0, kinf, third)
    parts = [float(part) for part in params.split(",")]
    if name == "falloff_rate_troe":
        width, t3, t1, *rest = parts
        present = 1 if rest else 0
        fourth = rest[0] if rest else 0.0
        return (k0, kinf, third, temperature, width, t3, t1, fourth, present)
    coeff_a, coeff_b, coeff_c, coeff_d, coeff_e = parts
    return (k0, kinf, third, temperature, coeff_a, coeff_b, coeff_c, coeff_d, coeff_e)


ROWS = load_rows()


def test_each_built_function_is_callable() -> None:
    """Given each built function, when the package is imported, then both forms exist."""
    names = built_names()
    assert names == [
        "falloff_rate_lindemann",
        "falloff_rate_troe",
        "falloff_rate_sri",
    ]
    for name in names:
        assert callable(getattr(api, name))
        assert callable(getattr(api, name + "_f32"))
    assert {row[0] for row in ROWS} == set(names)
    assert len(ROWS) == 10


@pytest.mark.parametrize(
    ("suffix", "tolerance"), [("", F64_TOLERANCE), ("_f32", F32_TOLERANCE)]
)
@pytest.mark.parametrize(
    "row", ROWS, ids=[f"{index}-{row[0]}" for index, row in enumerate(ROWS)]
)
def test_rows_agree_with_the_rust_reference(
    suffix: str, tolerance: float, row: Row
) -> None:
    """Given a falloff row, when that form runs, then it meets the Rust test tolerance."""
    name, numbers, params, reference, route_x = row
    value = getattr(api, name + suffix)(*arguments(name, numbers, params))
    for expected in (reference, route_x):
        assert abs(value - expected) <= tolerance * abs(expected)


def test_zero_third_body_is_zero() -> None:
    """Given m = 0 and otherwise valid inputs, when each form runs, then the rate is 0."""
    calls = (
        ("falloff_rate_lindemann", (2.0, 3.0, 0.0)),
        ("falloff_rate_troe", (2.0, 3.0, 0.0, 1000.0, 0.6, 100.0, 2000.0, 0.0, 0)),
        ("falloff_rate_sri", (2.0, 3.0, 0.0, 1000.0, 0.5, 200.0, 1000.0, 1.0, 0.0)),
    )
    for name, args in calls:
        for suffix in ("", "_f32"):
            assert getattr(api, name + suffix)(*args) == 0.0


def test_bad_input_names_the_field() -> None:
    """Given a rejected input, when the call runs, then the error names that field."""
    cases = (
        ("falloff_rate_lindemann", (-1.0, 1.0, 1.0), "k0"),
        ("falloff_rate_lindemann", (1.0, 1.0, -1.0), "m"),
        (
            "falloff_rate_troe",
            (1.0, 1.0, 1.0, 1000.0, 0.6, 100.0, 2000.0, 0.0, 2),
            "has_t2",
        ),
        ("falloff_rate_troe", (1.0, 1.0, 1.0, -1.0, 0.6, 100.0, 2000.0, 0.0, 0), "t"),
        (
            "falloff_rate_troe",
            (1.0, 1.0, 1.0, 900.0, 9.0, 1.0e4, 1.0, 0.0, 0),
            "f_cent",
        ),
        (
            "falloff_rate_sri",
            (1.0, 1.0, 1.0, 1000.0, 0.5, 200.0, 1000.0, 0.0, 0.0),
            "d",
        ),
        ("falloff_rate_sri", (1.0, 1.0, 1.0, 900.0, -9.0, 0.0, 1.0, 1.0, 0.0), "base"),
    )
    for name, args, field in cases:
        for suffix in ("", "_f32"):
            with pytest.raises(_errors.ERRORS[1]) as caught:
                getattr(api, name + suffix)(*args)
            assert caught.value.name == field


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_reflected_shock_and_fac_references(suffix: str) -> None:
    """Given expansion references, when ctypes runs, then all fields meet Rust bounds."""
    import ctypes as ct
    import math

    from pyrmathcombustion import _functions, _native

    types = _native.TYPES[suffix]
    eps = 2**-23 if suffix else 2**-52
    shock = _functions.FUNCTIONS["reflected_shock" + suffix]
    for line in (
        (ROOT / "tests/data" / f"reflected_shock{suffix}.tsv").read_text().splitlines()
    ):
        if line.startswith(("#", "function")):
            continue
        c = line.split("\t")
        result = shock(float(c[1]), float(c[2]))
        for field, reference, scale in zip(
            ("mach", "p_ratio", "rho_ratio", "t_ratio"),
            c[3].split(","),
            c[4].split(","),
            strict=True,
        ):
            assert abs(getattr(result, field) - float(reference)) <= 32 * eps * float(
                scale
            )
    with pytest.raises(_errors.InvalidInput):
        shock(1.4, 0)

    def thermo(a: list[float]) -> object:
        rounded = [types["s"](v).value for v in a]

        def evaluate(_ctx: object, kind: int, t: float) -> float:
            a0, a1, _, _, _, a5, a6 = rounded
            cp = a0 + a1 * t
            h = a0 + a1 * t / 2 + a5 / t
            sr = a0 * math.log(t) + a1 * t + a6
            return (cp, h, sr, h - sr)[kind]

        return types["t"]._type_(None, 100, 6000, types["f"](evaluate))

    for line in (
        (ROOT / "tests/data" / f"rocket_finite_area{suffix}.tsv")
        .read_text()
        .splitlines()
    ):
        if line.startswith(("#", "function")):
            continue
        c = line.split("\t")
        coef = (
            [[3.5, 0, 0, 0, 0, 0, 0]]
            if c[1] == "0"
            else [[3.5, 0.0001, 0, 0, 0, 0, 0], [4, 0.0002, 0, 0, 0, 1000, -3]]
        )
        sp = [thermo(a) for a in coef]
        descriptors = (types["t"]._type_ * len(sp))(*sp)
        formula, total = (types["s"] * len(sp))(*([1] * len(sp))), (types["s"] * 1)(1)
        system = types["y"](descriptors, len(sp), formula, len(sp), total, 1)
        args = [
            system,
            [0.028] * len(sp),
            float(c[3]),
            float(c[4]),
            float(c[5]),
            float(c[2]),
        ]
        expected = [float(x) for x in c[6].split(",")]
        previous = None
        for explicit in (False, True):
            ni, nc, ne, work = (
                [0.0] * len(sp),
                [0.0] * len(sp),
                [0.0] * len(sp),
                [0.0] * (6 + 2 * len(sp)),
            )
            options = [types["o"](math.sqrt(eps), 200)] if explicit else []
            name = "rocket_finite_area" + ("_with_options" if explicit else "") + suffix
            result = _functions.FUNCTIONS[name](*args, *options, ni, nc, ne, work)
            values = [
                getattr(station, field)
                for station in (result.injector, result.combustor)
                for field in ("t", "p_ratio", "velocity", "n_total")
            ]
            values += [result.p_inf_ratio]
            values += [
                getattr(result.rocket, field) for field, _ in types["r"]._fields_
            ]
            values += [n[1] if len(n) > 1 else 0 for n in (ni, nc, ne)]
            assert len(values) == len(expected)
            assert all(
                abs(v - o) <= float(c[8]) * max(1, abs(o))
                for v, o in zip(values, expected, strict=True)
            )
            if previous is not None:
                assert previous == values
            previous = values
            bad = args.copy()
            bad[-1] = 0
            with pytest.raises(_errors.InvalidInput):
                _functions.FUNCTIONS[name](*bad, *options, ni, nc, ne, work)
            assert isinstance(result.injector.t, float)
            assert ct.sizeof(types["a"]) == 18 * ct.sizeof(types["s"])
