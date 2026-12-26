# Copyright (c) 2026 Kevin J. Rice
"""Numbers with an uncertainty: the same function names accept objects with `nominal` and `std_dev`.

The plain path is tried first and does not change. Only when an argument is not a plain number
does this module look for the attributes `nominal` and `std_dev` (for example a
`pyrmathuncertain.Uncertain`). No uncertainty package is imported here.
"""

import ctypes as ct
import warnings
from collections.abc import Callable
from functools import wraps
from inspect import Parameter, Signature, signature
from itertools import chain
from operator import attrgetter
from typing import Any

from ._errors import check
from ._functions import RESULTS
from ._native import DETAIL, LIB

# name: (input names in the order of the plain function, result key or None).
SPECS = {
    "arrhenius_rate": (("a", "b", "ea_r", "t"), None),
    "reverse_rate_constant": (("kf", "ln_kc"), None),
    "falloff_rate_lindemann": (("k0", "kinf", "m"), None),
    "falloff_rate_troe": (("k0", "kinf", "m", "t", "a", "t3", "t1", "t2"), None),
    "falloff_rate_sri": (("k0", "kinf", "m", "t", "a", "b", "c", "d", "e"), None),
    "characteristic_velocity": (("gamma", "r_specific", "t_c"), None),
    "thrust_coefficient": (("gamma", "pe_pc", "ambient_pc", "area_ratio"), None),
    "exhaust_velocity": (("gamma", "r_specific", "t_c", "pe_pc"), None),
    "area_ratio_from_mach": (("gamma", "mach"), None),
    "pressure_ratio_from_mach": (("gamma", "mach"), None),
    "mach_from_area_ratio": (("gamma", "area_ratio"), None),
    "mach_from_shock_pressure_ratio": (("gamma", "p2_p1"), None),
    "cj_detonation": (("gamma", "q_rt"), "d"),
    "normal_shock": (("gamma", "mach"), "h"),
}
# A flag that is not a real number: it follows the real inputs and is never measured.
EXTRA = {"mach_from_area_ratio": "supersonic", "falloff_rate_troe": "has_t2"}
NUMBERS = frozenset({float, int, bool})


class NearLimitWarning(UserWarning):
    """An input is within 2 standard deviations of the end of its range; the result is valid."""


def _is_measured(x: object) -> bool:
    return hasattr(x, "nominal") and hasattr(x, "std_dev")


def _result_class(key: str) -> type:
    base = RESULTS[key]

    def text(self: object) -> str:
        shown = base.__repr__(self)
        return f"{shown[:-1]}, unavailable={attrgetter('unavailable')(self)!r})"

    return type(base.__name__, (base,), {"__repr__": text, "__doc__": base.__doc__})


UNCERTAIN_RESULTS = {key: _result_class(key) for key in ("d", "h")}


def _correlation(objects: list) -> list | None:
    """Return the n x n correlation matrix of the measured inputs, or None for the identity."""
    n = len(objects)
    rows = [[1.0 if i == j else 0.0 for j in range(n)] for i in range(n)]
    linked = False
    for i in range(n):
        for j in range(i + 1, n):
            x, y = objects[i], objects[j]
            sx, sy = float(x.std_dev), float(y.std_dev)
            if x is y:
                value = 1.0 if sx > 0 else 0.0
            elif sx > 0 and sy > 0 and callable(getattr(x, "covariance", None)):
                value = float(x.covariance(y)) / (sx * sy)
            else:
                value = 0.0
            rows[i][j] = rows[j][i] = value
            linked = linked or value != 0.0
    return rows if linked else None


def _propagate(name: str, inputs: tuple, flag: object, count: int) -> list:
    """Call the C function; return (value, std_dev, note, gradient row) for each output."""
    scalar = ct.c_float if name.endswith("_f32") else ct.c_double
    n = len(inputs)
    positions = [i for i, x in enumerate(inputs) if _is_measured(x)]
    values = [float(x.nominal) if _is_measured(x) else float(x) for x in inputs]
    sds = [float(x.std_dev) if _is_measured(x) else 0.0 for x in inputs]
    sub = _correlation([inputs[i] for i in positions])
    corr = None
    if sub is not None:
        full = [[1.0 if i == j else 0.0 for j in range(n)] for i in range(n)]
        for a, i in enumerate(positions):
            for b, j in enumerate(positions):
                full[i][j] = sub[a][b]
        corr = (scalar * (n * n))(*chain.from_iterable(full))
    out_value, out_sd = (scalar * count)(), (scalar * count)()
    out_note, out_grad = (ct.c_int32 * count)(), (scalar * (count * n))()
    detail = DETAIL()
    function = getattr(LIB, "rm_combustion_" + name + "_propagate")
    pointer = ct.POINTER(scalar)
    function.restype = ct.c_int32
    function.argtypes = (
        [pointer] * 3
        + ([ct.c_int32] if flag is not None else [])
        + [pointer, pointer, ct.POINTER(ct.c_int32), pointer, ct.POINTER(DETAIL)]
    )
    call = [(scalar * n)(*values), (scalar * n)(*sds), corr]
    call += [] if flag is None else [int(bool(flag))]
    call += [out_value, out_sd, out_note, out_grad, ct.byref(detail)]
    check(function(*call), detail)
    return [
        (out_value[k], out_sd[k], out_note[k], out_grad[k * n : (k + 1) * n].copy())
        for k in range(count)
    ]


def _combine(inputs: tuple, value: float, grad: list) -> object:
    """Return value + sum of g[i] * (x[i] - x[i].nominal), with the caller's operators."""
    total = None
    for x, g in zip(inputs, grad, strict=True):
        if _is_measured(x):
            term = g * (x - x.nominal)
            total = term if total is None else total + term
    return value if total is None else value + total


def _input_name(names: tuple, note: int) -> str:
    return names[(note >> 8) - 1] if 0 < note >> 8 <= len(names) else "an input"


def _is_plain(args: tuple, kwargs: dict) -> bool:
    """Tell whether no argument is a measured number (the plain path, tried first)."""
    return not any(
        x.__class__ not in NUMBERS and _is_measured(x)
        for x in (*args, *kwargs.values())
    )


def _field(
    names: tuple, inputs: tuple, row: tuple, warned: set
) -> tuple[object, str | None]:
    """Return (the uncertain field value, the reason when unavailable) for one C output row."""
    value, _sd, note, grad = row
    kind = note & 255
    if kind == 2:
        text = (
            ct.cast(LIB.rm_combustion_note_text(note), ct.c_char_p).value or b""
        ).decode()
        return None, f"{text} (input {_input_name(names, note)})"
    if kind == 1 and note not in warned:
        warned.add(note)
        message = f"near_limit: input {_input_name(names, note)} is within 2 std_dev of its limit"
        warnings.warn(NearLimitWarning(message), stacklevel=3)
    return _combine(inputs, value, grad), None


def wrap(name: str, plain: Callable[..., Any]) -> Callable[..., Any]:
    """Return `plain` extended for measured arguments; a plain call takes the original path."""
    base = name.removesuffix("_f32")
    names, key = SPECS[base]
    extra = EXTRA.get(base)
    order = names + ((extra,) if extra else ())
    own = Signature([Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in order])
    fields = list(RESULTS[key].__dataclass_fields__) if key else ["value"]

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        if not kwargs and all(x.__class__ in NUMBERS for x in args):
            return plain(*args)
        if _is_plain(args, kwargs):
            return plain(*args, **kwargs)
        bound = own.bind(*args, **kwargs).arguments
        inputs = tuple(bound[p] for p in names)
        flag = bound[extra] if extra else None
        rows = _propagate(name, inputs, flag, len(fields))
        results, unavailable, warned = [], {}, set()
        for field, row in zip(fields, rows, strict=True):
            made, reason = _field(names, inputs, row, warned)
            results.append(made)
            if reason is not None:
                unavailable[field] = reason
        if not key:
            return results[0]
        made = UNCERTAIN_RESULTS[key](*results)
        object.__setattr__(made, "unavailable", unavailable)
        return made

    try:
        call.__dict__["__signature__"] = signature(plain)
    except (TypeError, ValueError):
        call.__dict__["__signature__"] = own
    return call
