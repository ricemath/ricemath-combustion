# Copyright (c) 2026 Kevin J. Rice
"""Replay the built falloff functions through the package.

The expansion note lists the built functions. The rows are `tests/data/falloff.tsv`.
Agreement uses the tolerance of `tests/falloff.rs`: 1e-13 for f64 and 5e-5 for f32,
against both reference columns.
"""

import re
from pathlib import Path

import pyrmathcombustion as api
from pyrmathcombustion import _errors
import pytest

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
        name, k0, kinf, third, temperature, params, reference, route_x = line.split("\t")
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


@pytest.mark.parametrize(("suffix", "tolerance"), [("", F64_TOLERANCE), ("_f32", F32_TOLERANCE)])
@pytest.mark.parametrize("row", ROWS, ids=[f"{index}-{row[0]}" for index, row in enumerate(ROWS)])
def test_rows_agree_with_the_rust_reference(suffix: str, tolerance: float, row: Row) -> None:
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
        ("falloff_rate_troe", (1.0, 1.0, 1.0, 1000.0, 0.6, 100.0, 2000.0, 0.0, 2), "has_t2"),
        ("falloff_rate_troe", (1.0, 1.0, 1.0, -1.0, 0.6, 100.0, 2000.0, 0.0, 0), "t"),
        ("falloff_rate_troe", (1.0, 1.0, 1.0, 900.0, 9.0, 1.0e4, 1.0, 0.0, 0), "f_cent"),
        ("falloff_rate_sri", (1.0, 1.0, 1.0, 1000.0, 0.5, 200.0, 1000.0, 0.0, 0.0), "d"),
        ("falloff_rate_sri", (1.0, 1.0, 1.0, 900.0, -9.0, 0.0, 1.0, 1.0, 0.0), "base"),
    )
    for name, args, field in cases:
        for suffix in ("", "_f32"):
            with pytest.raises(_errors.ERRORS[1]) as caught:
                getattr(api, name + suffix)(*args)
            assert caught.value.name == field
