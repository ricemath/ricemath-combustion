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


STRUCTS = """t Thermo ctx:v t_low:s t_high:s eval:f
o Options tol:s max_iter:u
e Equilibrium t:s n_total:s iterations:u
d Detonation mach:s p_ratio:s rho_ratio:s t_ratio:s
r Rocket t_chamber:s t_throat:s pt_pc:s t_exit:s velocity_exit:s area_ratio:s cstar:s cf:s
 isp_vacuum:s
h Shock mach:s p_ratio:s rho_ratio:s t_ratio:s p0_ratio:s
y System thermo:t thermo_len:z formula:p formula_len:z b:p b_len:z""".replace("\n ", " ")
DIAGNOSTICS = (
    "code:i set:u expected:q found:q index:q expected_value:x found_value:x field:c reason:r"
)
TYPES, PROTOTYPES = {}, {}
for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
    # fmt: off
    types = {
        "s": scalar, "z": ct.c_size_t, "i": ct.c_int32, "v": ct.c_void_p,
        "f": ct.CFUNCTYPE(scalar, ct.c_void_p, ct.c_int32, scalar), "u": ct.c_uint32,
        "p": ct.POINTER(scalar), "b": ct.POINTER(scalar), "q": ct.c_uint64, "x": ct.c_double,
        "c": ct.c_char * 32, "r": ct.c_char * 128,
    }
    # fmt: on
    for row in ("detail ErrorDetail " + DIAGNOSTICS, *STRUCTS.splitlines()):
        key, name, *fields = row.split()
        fields = [(field, types[kind]) for field, kind in (p.split(":") for p in fields)]
        types[key] = type(name + suffix, (ct.Structure,), {"_fields_": fields})
        if key == "t":
            types[key] = ct.POINTER(types[key])
    types["c"] = ct.POINTER(ct.c_size_t)
    TYPES[suffix] = types
DETAIL = TYPES[""]["detail"]
LIB = load()
# The generated header is the canonical ordered ABI table in this repository package.
HEADER = Path(__file__).resolve().parents[2] / "capi/include/ricemath_combustion.h"
C_TYPES = {"int32_t": ct.c_int32, "const char *": ct.c_char_p, "size_t *": ct.POINTER(ct.c_size_t)}
for suffix, types in TYPES.items():
    scalar = "float" if suffix else "double"
    C_TYPES.update({scalar: types["s"], f"const {scalar} *": types["p"], f"{scalar} *": types["b"]})
    for key in "tyoedrh":
        kind = types[key]
        name = kind._type_.__name__ if key == "t" else kind.__name__
        name = "RmCombustion" + name
        C_TYPES[("const " if key in "ty" else "") + name + " *"] = (
            kind if key == "t" else ct.POINTER(kind)
        )
for result, name, args in re.findall(
    r"^(.+?) (rm_combustion_\w+)\((.*?)\);", HEADER.read_text(), re.MULTILINE
):
    params, arguments = [], []
    for declaration in args.split(", ") if args != "void" else ():
        match = re.fullmatch(r"(.+?)(\w+)$", declaration)
        ctype, key = match.groups()
        ctype = ctype.strip()
        arguments.append(ct.POINTER(DETAIL) if key == "detail" else C_TYPES[ctype])
        kind = {"thermo": "t", "system": "y", "options": "o"}.get(key, "s")
        if ctype.endswith("*") and ctype.removeprefix("const ").split()[0] in {"float", "double"}:
            kind = "p" if ctype.startswith("const") else "b"
        if key == "out":
            kind = next(
                (
                    k
                    for k in "edrh"
                    if arguments[-1] in (ct.POINTER(TYPES[""][k]), ct.POINTER(TYPES["_f32"][k]))
                ),
                "c" if ctype == "size_t *" else "b",
            )
        params.append((key, kind))
    function = getattr(LIB, name)
    function.argtypes, function.restype = arguments, C_TYPES[result]
    PROTOTYPES[name.removeprefix("rm_combustion_")] = (params[:-1], arguments)
