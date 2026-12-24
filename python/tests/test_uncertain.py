# Copyright (c) 2026 Kevin J. Rice
"""Measured numbers through the package: any object with `nominal` and `std_dev` is accepted.

The test class below has those attributes and the operators +, - and * by a number. It tracks
the linear dependence on each source, so correlations between calls show in the std_dev.
No uncertainty package is needed and there is no network.
"""

import ctypes
import dataclasses
import sys
import warnings
from pathlib import Path
from typing import Any

import pyrmathcombustion
import pytest

api: Any = pyrmathcombustion  # the stub types the measured overloads loosely

TABLE = (
    Path(__file__).resolve().parents[2] / "tests" / "data" / "uncertain_reference.tsv"
)
FLAGS = {"subsonic": False, "supersonic": True}
NAMES = {"normal_shock": "h", "cj_detonation": "d"}


class Measured:
    """A number with a nominal value and a linear dependence on independent sources."""

    def __init__(
        self, nominal: float, std_dev: float, parts: dict | None = None
    ) -> None:
        """Store the nominal value and the sources."""
        self.nominal = nominal
        self.std_dev = std_dev
        self.parts = {id(self): std_dev} if parts is None else parts

    def _lift(self, other: "Measured | float") -> "Measured":
        """Make a Measured from a number."""
        return other if isinstance(other, Measured) else Measured(float(other), 0.0, {})

    def __add__(self, other: "Measured | float") -> "Measured":
        """Add a number or a Measured."""
        o = self._lift(other)
        keys = {*self.parts, *o.parts}
        parts = {k: self.parts.get(k, 0.0) + o.parts.get(k, 0.0) for k in keys}
        return Measured(self.nominal + o.nominal, 0.0, parts)

    __radd__ = __add__

    def __neg__(self) -> "Measured":
        """Negate the value and the sources."""
        return Measured(-self.nominal, 0.0, {k: -v for k, v in self.parts.items()})

    def __sub__(self, other: "Measured | float") -> "Measured":
        """Subtract a number or a Measured."""
        return self + -self._lift(other)

    def __mul__(self, factor: float) -> "Measured":
        """Multiply by a number."""
        return Measured(
            self.nominal * factor, 0.0, {k: v * factor for k, v in self.parts.items()}
        )

    __rmul__ = __mul__

    @property
    def sigma(self) -> float:
        """Combined standard deviation of all sources."""
        return sum(v * v for v in self.parts.values()) ** 0.5


def rows() -> list[tuple]:
    """Read the reference table."""
    out = []
    for line in TABLE.read_text().splitlines():
        name, _point, flag, inputs, k, value, grad = line.split("\t")
        if name == "reflected_shock":
            continue  # not a function of this package
        out.append(
            (
                name,
                flag,
                [float(v) for v in inputs.split(",")],
                int(k),
                float(value),
                grad,
            )
        )
    return out


def call(name: str, flag: str, args: list) -> object:
    """Call a function of the package by name."""
    function = getattr(api, name)
    return function(*args, FLAGS[flag]) if flag in FLAGS else function(*args)


@pytest.mark.parametrize("row", rows(), ids=lambda r: f"{r[0]}-{r[1]}-{r[3]}")
def test_derivatives_match_reference(row: tuple) -> None:
    """Given the reference rows, when measured inputs are used, then value and slopes agree."""
    name, flag, x, k, value, grads = row
    grads = [float(g) for g in grads.split(",")]
    measured = [Measured(v, 0.01 * abs(v)) for v in x]
    got: Any = call(name, flag, measured)
    plain: Any = call(name, flag, x)
    if name in NAMES:
        field = dataclasses.fields(plain)[k].name
        got, plain = getattr(got, field), getattr(plain, field)
    assert got.nominal == plain  # the value has the bits of the plain result
    assert abs(got.nominal - value) <= 1e-9 * abs(value)
    scale = max(abs(g) for g in grads)
    for source, g, v in zip(measured, grads, x, strict=True):
        want = g * 0.01 * abs(v)
        assert abs(got.parts[id(source)] - want) <= 1e-9 * max(
            abs(want), 1e-3 * scale * 0.01 * abs(v)
        )


def test_plain_calls_keep_type_and_do_not_import_uncertainty_package() -> None:
    """Given plain numbers, when a function runs, then the result is a float, nothing imported."""
    assert type(api.area_ratio_from_mach(1.4, 2.0)) is float
    assert type(api.normal_shock(1.4, 2.0)).__name__ == "Shock"
    assert not hasattr(api.normal_shock(1.4, 2.0), "unavailable")
    assert "pyrmathuncertain" not in sys.modules
    with pytest.raises((TypeError, ctypes.ArgumentError)):  # the plain error, unchanged
        api.area_ratio_from_mach("x", 2.0)


def test_one_input_in_two_calls_keeps_its_correlation() -> None:
    """Given one input in two calls, when the results are subtracted, then std_dev is combined."""
    mach = Measured(2.0, 0.1)
    a = api.area_ratio_from_mach(1.4, mach)
    b = api.area_ratio_from_mach(1.4, mach * 1.0 + 0.0)
    assert (a - b).sigma == pytest.approx(0.0, abs=1e-12)
    independent = api.area_ratio_from_mach(1.4, Measured(2.0, 0.1))
    assert (a - independent).sigma > 0.01


def test_errors_name_the_input() -> None:
    """Given a bad std_dev or an input out of range, then the binding raises an error with name."""
    with pytest.raises(api.CombustionError) as bad:
        api.area_ratio_from_mach(1.4, Measured(2.0, -1.0))
    assert "std_dev" in str(bad.value)
    with pytest.raises(api.CombustionError) as out:
        api.area_ratio_from_mach(1.4, Measured(-2.0, 0.1))
    assert "mach" in str(out.value)


def test_near_limit_warns_and_names_the_input() -> None:
    """Given an input within 2 std_dev of its limit, then the result comes with a warning."""
    with warnings.catch_warnings(record=True) as seen:
        warnings.simplefilter("always")
        result = api.area_ratio_from_mach(1.4, Measured(0.15, 0.1))
    assert result.nominal == api.area_ratio_from_mach(1.4, 0.15)
    assert [type(w.message) for w in seen] == [api.NearLimitWarning]
    assert issubclass(api.NearLimitWarning, UserWarning)
    assert "mach" in str(seen[0].message)
