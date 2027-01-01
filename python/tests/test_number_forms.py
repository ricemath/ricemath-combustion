# Copyright (c) 2026 Kevin J. Rice
"""Number types dispatch through the existing public Python names."""

import ast
import csv
import re
import struct
import subprocess
import sys
from dataclasses import astuple, is_dataclass
from fractions import Fraction
from pathlib import Path
from typing import TYPE_CHECKING, cast

import pyrmathcombustion as api
import pytest
from pyrmathcombustion._functions import FUNCTIONS
from pyrmathcombustion._native import LIB
from pyrmathcombustion._number_specs import SPECS

if TYPE_CHECKING:
    from collections.abc import Callable


def test_rounded_ratio_refuses_large_integer() -> None:
    """Given 2^53+1, when a rounded form runs, then conversion fails before rounding."""
    with pytest.raises((ValueError, api.CombustionError)):
        api.reverse_rate_constant(2**53 + 1, 0)


def test_bool_is_not_a_real() -> None:
    """Given a boolean real argument, when called, then the binding refuses it."""
    with pytest.raises(TypeError):
        api.reverse_rate_constant(kf=True, ln_kc=0.0)


def test_fraction_uses_ratio() -> None:
    """Given exact arguments, when called, then the rounded ratio result agrees."""
    assert api.reverse_rate_constant(Fraction(3, 2), Fraction(0)) == 1.5


# Index examples are specifications, not fixture values; parse them without evaluating code.
def _example(name: str) -> list:
    rows = csv.DictReader(
        (Path(__file__).resolve().parents[2] / "docs/number-forms.tsv").read_text().splitlines(),
        delimiter="\t",
    )
    row = next(row for row in rows if row["function"] == name)
    text = re.sub(r"_(?:f64|f32)\b", "", row["example"]).replace("true", "True")
    values = list(ast.literal_eval("(" + text + ",)"))
    if name == "falloff_rate_troe":
        values = [*values[:4], *values[4], 0.0, 0]
    if name == "falloff_rate_sri":
        values = [*values[:4], *values[4]]
    return values


def _same(actual: object, expected: object) -> None:
    if is_dataclass(expected) and not isinstance(expected, type):
        assert is_dataclass(actual)
        assert not isinstance(actual, type)
        for left, right in zip(astuple(actual), astuple(expected), strict=True):
            _same(left, right)
    else:
        assert struct.pack("d", actual) == struct.pack("d", expected)


RATIO_NAMES = [name for name, spec in SPECS.items() if spec["ratio"] != "-"]


@pytest.mark.parametrize("name", RATIO_NAMES)
def test_each_ratio_example(name: str) -> None:
    """Given each indexed example, when exact inputs run, then native plain bits agree."""
    values = _example(name)
    params = SPECS[name]["params"]
    exact = [
        Fraction(str(value)) if kind == "s" else value
        for value, (_, kind) in zip(values, params, strict=False)
    ]
    _same(getattr(api, name)(*exact), cast("Callable[..., object]", FUNCTIONS[name])(*values))


@pytest.mark.parametrize("name", RATIO_NAMES)
def test_each_f32_example(name: str) -> None:
    """Given float32 arguments, when called, then the existing f32 backend does the work."""
    numpy = pytest.importorskip("numpy")
    values = _example(name)
    single = [
        numpy.float32(value) if kind == "s" else value
        for value, (_, kind) in zip(values, SPECS[name]["params"], strict=False)
    ]
    _same(
        getattr(api, name)(*single),
        cast("Callable[..., object]", FUNCTIONS[name + "_f32"])(*single),
    )


@pytest.mark.parametrize("name", RATIO_NAMES)
def test_each_rounded_form_refuses_large_integer(name: str) -> None:
    """Given an unrepresentable integer, when any rounded form runs, then it fails."""
    values = _example(name)
    values[0] = 2**53 + 1
    with pytest.raises(ValueError, match="exactly representable"):
        getattr(api, name)(*values)


def test_integer_mixed_with_float_is_checked() -> None:
    """Given mixed inputs, when using the plain form, then large integers are still refused."""
    with pytest.raises(ValueError, match="exactly representable"):
        api.reverse_rate_constant(2**53 + 1, 0.0)
    assert api.reverse_rate_constant(2**54, 0.0) == float(2**54)
    assert api.reverse_rate_constant(Fraction(3, 2), 0.0) == 1.5


def test_zero_denominator() -> None:
    """Given a zero denominator, when constructing an input ratio, then it is refused."""
    with pytest.raises(ZeroDivisionError):
        api.reverse_rate_constant(Fraction(1, 0), Fraction(0))


def test_f32_overflow() -> None:
    """Given an above-range input, when using f32, then it fails before native narrowing."""
    with pytest.raises(ValueError, match="f32 range"):
        api.reverse_rate_constant_f32(2.0**128, 0.0)


def test_index_coverage() -> None:
    """Given every indexed form, when coverage runs, then it exists or its page gives a reason."""
    root = Path(__file__).resolve().parents[2]
    page = (root / "python/README.md").read_text()
    rows = csv.DictReader((root / "docs/number-forms.tsv").read_text().splitlines(), delimiter="\t")
    for row in rows:
        name = row["function"]
        for form in ("f32", "ratio", "integer"):
            if row[form] == "-":
                continue
            spec = SPECS.get(name)
            supported = spec and spec[form] not in (False, "-")
            if supported:
                assert callable(getattr(api, name))
                if form == "f32":
                    assert callable(getattr(api, name + "_f32"))
            else:
                assert f"`{name}`" in page, (name, form)


def test_no_numpy_import() -> None:
    """Given a fresh interpreter, when importing the binding, then numpy stays unloaded."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            "import pyrmathcombustion; import sys; assert 'numpy' not in sys.modules",
        ],
        check=False,
        capture_output=True,
        text=True,
    )
    assert result.returncode == 0, result.stderr


@pytest.mark.parametrize("name", RATIO_NAMES)
def test_integer_arguments_in_each_example(name: str) -> None:
    """Given integral example values, when supplied as int, then the ratio bits agree."""
    values = _example(name)
    exact = [int(value) if float(value).is_integer() else Fraction(str(value)) for value in values]
    _same(getattr(api, name)(*exact), cast("Callable[..., object]", FUNCTIONS[name])(*values))


def test_mixed_float32_and_float_stays_plain() -> None:
    """Given mixed precisions, when called, then the plain backend retains its bits."""
    numpy = pytest.importorskip("numpy")
    values = [numpy.float32(1.4), 2.0]
    _same(
        api.pressure_ratio_from_mach(*values),
        cast("Callable[..., object]", FUNCTIONS["pressure_ratio_from_mach"])(*values),
    )


def test_exact_inputs_call_native_ratio(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given exact inputs, when dispatch runs, then the C ratio entry point is used."""
    calls = []
    original = LIB.rm_combustion_reverse_rate_constant_ratio

    def observe(*args: object) -> int:
        calls.append(1)
        return original(*args)

    monkeypatch.setattr(LIB, "rm_combustion_reverse_rate_constant_ratio", observe)
    assert api.reverse_rate_constant(Fraction(3, 2), 0) == 1.5
    assert calls == [1]
    assert api.reverse_rate_constant(Fraction(3, 2), 0.0) == 1.5
    assert calls == [1]
