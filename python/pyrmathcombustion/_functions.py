# Copyright (c) 2026 Kevin J. Rice
"""Rust-shaped calls; mutable input sequences receive native buffer changes."""

import ctypes as ct
from dataclasses import make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature
from typing import Any

from ._errors import check
from ._native import DETAIL, LIB, PROTOTYPES, TYPES


def _fields_of(record: type) -> list:
    """Give the field list of a ctypes record class."""
    return record._fields_


ThermoKind = IntEnum("ThermoKind", "CP_R H_RT S_R G_RT", start=0)
RESULTS = {}
for _key, _name in (
    ("e", "Equilibrium"),
    ("d", "Detonation"),
    ("r", "Rocket"),
    ("h", "Shock"),
    ("g", "EquilibriumDerivatives"),
    ("k", "ReflectedShock"),
    ("m", "CombustorState"),
    ("a", "FiniteAreaRocket"),
):
    _nested = {id(TYPES[""][k]): c for k, c in RESULTS.items()}
    RESULTS[_key] = make_dataclass(
        _name,
        [
            (
                field,
                _nested.get(id(kind), int if kind == ct.c_uint32 else float),
            )
            for field, kind in _fields_of(TYPES[""][_key])
        ],
        frozen=True,
    )


def convert(structure: object, types: dict) -> object:
    """Turn a C result record into its dataclass, nested records included."""
    cls = RESULTS[next(k for k in RESULTS if _fields_of(types[k]) == _fields_of(type(structure)))]
    values = []
    for field, kind in _fields_of(type(structure)):
        value = getattr(structure, field)
        values.append(convert(value, types) if hasattr(kind, "_fields_") else value)
    return cls(*values)


def factory(name: str) -> object:
    """Build a checked wrapper from the ordered ABI registry."""
    params, _ = PROTOTYPES[name]
    keys = [key for key, _ in params if key != "out" and not key.endswith("_len")]
    keys = ["ambient_pc" if key == "pa_pc" else key for key in keys]
    signature = Signature([Parameter(key, Parameter.POSITIONAL_OR_KEYWORD) for key in keys])
    types = TYPES["_f32" if name.endswith("_f32") else ""]

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        if "ambient_pc" in bound:
            bound["pa_pc"] = bound.pop("ambient_pc")
        buffers = {
            key: ((types["t"]._type_ if kind == "t" else types["s"]) * len(bound[key]))(*bound[key])
            for key, kind in params
            if kind in {"p", "b", "t"} and key != "out"
        }
        result_kind = params[-1][1] if params[-1][0] == "out" else ""
        outputs = {"c": ct.c_size_t, "b": types["s"]}
        output = outputs.get(result_kind, types.get(result_kind, ct.c_int))()
        native = []
        for key, _ in params:
            if key == "out":
                native.append(ct.byref(output))
            elif key.endswith("_len"):
                native.append(len(buffers[key.removesuffix("_len")]))
            else:
                native.append(buffers[key] if key in buffers else bound[key])
        detail = DETAIL()
        code = getattr(LIB, "rm_combustion_" + name)(*native, ct.byref(detail))
        for key, kind in params:
            if kind == "b" and key != "out":
                bound[key][:] = buffers[key][:]
        check(code, detail)
        if result_kind in RESULTS:
            return convert(output, types)
        return output.value if result_kind else None

    invoke.__name__, invoke.__doc__ = name, f"Call Rust {name}; buffers update in place."
    invoke.__signature__ = signature
    return invoke


FUNCTIONS = {name: factory(name) for name in list(PROTOTYPES)[:-3]}
