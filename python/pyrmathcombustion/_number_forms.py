# Copyright (c) 2026 Kevin J. Rice
"""Select existing native number forms while keeping the plain public names."""

import ctypes as ct
import math
import sys
import typing
from collections.abc import Callable
from fractions import Fraction
from functools import wraps
from inspect import signature

from ._errors import check
from ._functions import RESULTS, convert
from ._native import DETAIL, LIB, TYPES
from ._number_specs import SPECS


class _Ratio(ct.Structure):
    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


def _is_float32(value: object) -> bool:
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _checked(value: object, *, single: bool = False) -> object:
    if isinstance(value, bool):
        message = "bool is not a real number"
        raise TypeError(message)
    if isinstance(value, int) and (not math.isfinite(float(value)) or int(float(value)) != value):
        message = "integer is not exactly representable in f64"
        raise ValueError(message)
    if (
        single
        and math.isfinite(float(typing.cast("typing.SupportsFloat", value)))
        and abs(float(typing.cast("typing.SupportsFloat", value))) > (2 - 2**-23) * 2**127
    ):
        message = "real argument exceeds the finite f32 range"
        raise ValueError(message)
    return float(value) if isinstance(value, (int, Fraction)) else value


def _ratio(value: int | Fraction) -> _Ratio:
    fraction = Fraction(value)
    if not (-(2**63) <= fraction.numerator < 2**63 and fraction.denominator < 2**63):
        message = "ratio does not fit the signed 64-bit C ABI"
        raise ValueError(message)
    return _Ratio(fraction.numerator, fraction.denominator)


def _call_ratio(name: str, spec: dict, bound: dict) -> object:
    values, types = [], []
    output_kind = ""
    for key, kind in spec["params"]:
        if key == "out":
            output_kind = kind
            continue
        values.append(_ratio(bound[key]) if kind == "s" else bound[key])
        types.append(_Ratio if kind == "s" else ct.c_int32)
    output = (ct.c_double if output_kind == "b" else TYPES[""][output_kind])()
    detail = DETAIL()
    function = getattr(LIB, "rm_combustion_" + name + "_ratio")
    function.argtypes = [*types, ct.POINTER(type(output)), ct.POINTER(DETAIL)]
    function.restype = ct.c_int32
    check(function(*values, ct.byref(output), ct.byref(detail)), detail)
    return convert(output, TYPES[""]) if output_kind in RESULTS else output.value


def _reals(spec: dict, bound: dict) -> list:
    real = []
    for key, kind in spec["params"]:
        if key == "out":
            continue
        if kind == "s":
            real.append(bound[key])
        elif kind in {"p", "b"}:
            real.extend(bound[key])
    for value in real:
        if isinstance(value, bool):
            _checked(value)
    return real


def _wrap(name: str, plain: Callable, single: Callable) -> Callable:
    base = name.removesuffix("_f32")
    spec = SPECS[base]
    sig = signature(plain)

    @wraps(plain)
    def invoke(*args: object, **kwargs: object) -> object:
        bound = sig.bind(*args, **kwargs)
        real = _reals(spec, bound.arguments)
        # Measured values stay with the existing uncertainty dispatcher.
        if any(hasattr(value, "nominal") for value in real):
            return plain(*args, **kwargs)
        use_single = name.endswith("_f32") or (
            spec["f32"] and bool(real) and all(_is_float32(value) for value in real)
        )
        for value in real:
            _checked(value, single=use_single)
        exact = real and all(isinstance(value, (int, Fraction)) for value in real)
        if exact and spec["ratio"] != "-" and not use_single:
            return _call_ratio(base, spec, bound.arguments)
        if exact and any(isinstance(value, Fraction) for value in real) and spec["ratio"] == "-":
            message = f"{base}: ratio form needs a caller-owned conversion ABI"
            raise TypeError(message)
        for key, kind in spec["params"]:
            if key != "out" and kind == "s":
                bound.arguments[key] = _checked(bound.arguments[key], single=use_single)
        return (single if use_single else plain)(*bound.args, **bound.kwargs)

    return invoke


def _install(selected: dict[str, Callable]) -> None:
    original = selected.copy()
    for name, plain in original.items():
        base = name.removesuffix("_f32")
        if base in SPECS and any(kind in {"s", "p", "b"} for _, kind in SPECS[base]["params"]):
            selected[name] = _wrap(name, plain, original.get(base + "_f32", plain))
