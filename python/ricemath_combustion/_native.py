# Copyright (c) 2026 Kevin J. Rice
"""C ABI mirrors and the single ordered prototype registry."""

import ctypes as ct
import os
import re
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The selected native library is absent."""


def load() -> ct.CDLL:
    """Load the environment override or the repository release library."""
    suffix = {"darwin": "dylib", "win32": "dll"}.get(sys.platform, "so")
    default = Path(__file__).resolve().parents[2] / "target/release"
    default /= f"libricemath_combustion_capi.{suffix}"
    selected = Path(os.environ.get("RICEMATH_COMBUSTION_LIB", default))
    if not selected.is_file():
        message = f"Library not found: RICEMATH_COMBUSTION_LIB={selected}; default={default}"
        raise LibraryNotFoundError(message)
    return ct.CDLL(str(selected.resolve()))


# Read the canonical generated ABI declarations; no compiler or third-party parser is needed.
LIB = load()
HEADER = Path(__file__).resolve().parents[2] / "capi/include/ricemath_combustion.h"
C_TYPES = {
    "void": None,
    "void *": ct.c_void_p,
    "double": ct.c_double,
    "float": ct.c_float,
    "size_t": ct.c_size_t,
    "int32_t": ct.c_int32,
    "uint32_t": ct.c_uint32,
    "uint64_t": ct.c_uint64,
    "char": ct.c_char,
    "char *": ct.c_char_p,
}
TYPES, PROTOTYPES = {}, {}


def ctype(declaration: str) -> object:
    """Translate the generated header's primitive, struct and pointer types."""
    declaration = declaration.removeprefix("const ").strip()
    if declaration in C_TYPES:
        return C_TYPES[declaration]
    return ct.POINTER(ctype(declaration.removesuffix("*").strip()))


for body, name in re.findall(r"typedef struct \{ (.*?) \} (\w+);", HEADER.read_text()):
    fields = []
    for declaration in body.split("; "):
        declaration = declaration.rstrip(";")
        callback = re.fullmatch(r"(\w+) \(\*(\w+)\)\((.*?)\)", declaration)
        if callback:
            result, key, args = callback.groups()
            kind = ct.CFUNCTYPE(ctype(result), *(ctype(arg) for arg in args.split(", ")))
        else:
            kind, key, count = re.fullmatch(r"(.+?)[ *]*(\w+)(?:\[(\d+)\])?", declaration).groups()
            kind = ctype(declaration[: declaration.rfind(key)].strip())
            kind = kind * int(count) if count else kind
        fields.append((key, kind))
    C_TYPES[name] = type(name, (ct.Structure,), {"_fields_": fields})
for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
    names = "t:Thermo y:System o:Options e:Equilibrium d:Detonation r:Rocket h:Shock"
    types = {
        key: C_TYPES["RmCombustion" + name + suffix]
        for key, name in (part.split(":") for part in names.split())
    }
    types.update(s=scalar, p=ct.POINTER(scalar), b=ct.POINTER(scalar))
    types["f"], types["t"] = types["t"]._fields_[-1][1], ct.POINTER(types["t"])
    TYPES[suffix] = types
DETAIL = C_TYPES["RmCombustionErrorDetail"]
for result, name, args in re.findall(
    r"^(.+?) rm_combustion_(\w+)\((.*?)\);", HEADER.read_text(), re.M
):
    params, arguments = [], []
    for arg in args.split(", ") if args != "void" else ():
        declaration, key = arg.rsplit(" ", 1)
        declaration += " *" if key.startswith("*") else ""
        key = key.lstrip("*")
        arguments.append(ctype(declaration))
        kind = "b" if declaration in {"double *", "float *"} else "p"
        kind = {"thermo": "t", "system": "y", "options": "o"}.get(key, kind)
        if key == "out":
            kind = {"size_t *": "c"}.get(declaration, kind)
            for tag in "edrh":
                if arguments[-1] == ct.POINTER(TYPES[""][tag]) or arguments[-1] == ct.POINTER(
                    TYPES["_f32"][tag]
                ):
                    kind = tag
        params.append((key, kind))
    function = getattr(LIB, "rm_combustion_" + name)
    function.argtypes, function.restype = arguments, ctype(result)
    PROTOTYPES[name] = (params[:-1] if params and params[-1][0] == "detail" else params, arguments)
