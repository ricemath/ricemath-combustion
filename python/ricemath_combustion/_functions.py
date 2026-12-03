# Copyright (c) 2026 Kevin J. Rice
"""Rust-shaped calls; mutable input sequences receive native buffer changes."""

import ctypes as ct
from dataclasses import make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature

from ._errors import check
from ._native import DETAIL, LIB, PROTOTYPES, TYPES

ThermoKind = IntEnum("ThermoKind", "CP_R H_RT S_R G_RT", start=0)
RESULTS = {
    key: make_dataclass(
        name,
        [(field, int if kind == ct.c_uint32 else float) for field, kind in TYPES[""][key]._fields_],
        frozen=True,
    )
    for key, name in (("e", "Equilibrium"), ("d", "Detonation"))
}


def factory(name: str) -> object:
    """Build a checked wrapper from the ordered ABI registry."""
    params, _ = PROTOTYPES[name]
    signature = Signature(
        [
            Parameter(key, Parameter.POSITIONAL_OR_KEYWORD)
            for key, _ in params
            if key != "out" and not key.endswith("_len")
        ],
    )
    types = TYPES["_f32" if name.endswith("_f32") else ""]

    def invoke(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        native, buffers = [], {}
        output, result_kind = None, None
        for key, kind in params:
            if key == "out":
                result_kind = kind
                output = (
                    ct.c_size_t if kind == "c" else types["s"] if kind == "b" else types[kind]
                )()
                native.append(ct.byref(output))
            elif key.endswith("_len"):
                native.append(len(buffers[key.removesuffix("_len")]))
            elif kind in {"p", "b", "t"}:
                value = bound[key]
                array = (types["s"] if kind in {"p", "b"} else types["t"]._type_) * len(value)
                buffers[key] = array(*value)
                native.append(buffers[key])
            else:
                native.append(bound[key])
        detail = DETAIL()
        code = getattr(LIB, "rm_combustion_" + name)(*native, ct.byref(detail))
        for key, kind in params:
            if kind != "b" or key == "out":
                continue
            bound[key][:] = buffers[key][:]
        check(code, detail)
        if result_kind in RESULTS:
            return RESULTS[result_kind](
                *(getattr(output, field) for field, _ in types[result_kind]._fields_),
            )
        return output.value if output is not None else None

    invoke.__name__, invoke.__doc__ = name, f"Call Rust {name}; buffers update in place."
    invoke.__signature__ = signature
    return invoke


FUNCTIONS = {
    name: factory(name)
    for name in [key for key in PROTOTYPES if key.removesuffix("_f32") in list(PROTOTYPES)[:17]]
}
