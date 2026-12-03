# Copyright (c) 2026 Kevin J. Rice
"""C ABI mirrors and the single ordered prototype registry."""

import ctypes as ct
import os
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


DETAIL = type(
    "ErrorDetail",
    (ct.Structure,),
    {
        "_fields_": list(
            zip(
                [
                    "code",
                    "set",
                    "expected",
                    "found",
                    "index",
                    "expected_value",
                    "found_value",
                    "field",
                    "reason",
                ],
                [
                    ct.c_int32,
                    ct.c_uint32,
                    *[ct.c_uint64] * 3,
                    *[ct.c_double] * 2,
                    ct.c_char * 32,
                    ct.c_char * 128,
                ],
                strict=True,
            )
        )
    },
)
LAYOUTS = """equilibrium_work_len elements:z species:z out:c;
mixture_cp_r thermo:t thermo_len:z n:p n_len:z t:s out:b;
mixture_h_r thermo:t thermo_len:z n:p n_len:z t:s out:b;
mixture_s_r thermo:t thermo_len:z n:p n_len:z t:s p_ratio:s out:b;
temperature_from_enthalpy thermo:t thermo_len:z n:p n_len:z h_r:s out:b;
temperature_from_entropy thermo:t thermo_len:z n:p n_len:z s_r:s p_ratio:s out:b;
equilibrium_tp system:y t:s p_ratio:s options:o n:b n_len:z work:b work_len:z out:e;
equilibrium_hp system:y h_r:s p_ratio:s options:o n:b n_len:z work:b work_len:z out:e;
equilibrium_sp system:y s_r:s p_ratio:s options:o n:b n_len:z work:b work_len:z out:e;
solve_dense n:z a:b a_len:z b:b b_len:z;
mixture_u_r thermo:t thermo_len:z n:p n_len:z t:s out:b;
flame_temperature_hp thermo:t thermo_len:z reactants:p reactants_len:z t_reactants:s products:p
 products_len:z out:b;
flame_temperature_uv thermo:t thermo_len:z reactants:p reactants_len:z t_reactants:s products:p
 products_len:z out:b;
explosion_pressure_ratio reactants:p reactants_len:z t_reactants:s products:p products_len:z
 t_products:s out:b;
flame_temperature_hp_loss thermo:t thermo_len:z reactants:p reactants_len:z t_reactants:s
 products:p products_len:z heat_loss_r:s out:b;
preheat_temperature_hp thermo:t thermo_len:z reactants:p reactants_len:z products:p
 products_len:z t_flame:s out:b;
cj_detonation gamma:s q_rt:s out:d;
element_totals formula:p formula_len:z n:p n_len:z b:b b_len:z;
stoichiometric_ratio valence:p valence_len:z fuel:p fuel_len:z oxidizer:p oxidizer_len:z out:b;
equivalence_ratio valence:p valence_len:z fuel:p fuel_len:z oxidizer:p oxidizer_len:z ratio:s
 out:b;
reaction_h_r thermo:t thermo_len:z nu:p nu_len:z t:s out:b;
reaction_ln_kp thermo:t thermo_len:z nu:p nu_len:z t:s out:b;
reaction_s_r thermo:t thermo_len:z nu:p nu_len:z t:s out:b;
reaction_cp_r thermo:t thermo_len:z nu:p nu_len:z t:s out:b;
reaction_ln_kc thermo:t thermo_len:z nu:p nu_len:z t:s p_ref:s out:b;
arrhenius_rate a:s b:s ea_r:s t:s out:b;
reverse_rate_constant kf:s ln_kc:s out:b;
rate_of_progress kf:s kr:s conc:p conc_len:z nu:p nu_len:z out:b;
frozen_gamma thermo:t thermo_len:z n:p n_len:z t:s out:b;
frozen_sound_speed thermo:t thermo_len:z n:p n_len:z molar_mass:p molar_mass_len:z t:s out:b;
rocket_frozen thermo:t thermo_len:z n:p n_len:z molar_mass:p molar_mass_len:z t_c:s pc_pe:s
 out:r;
characteristic_velocity gamma:s r_specific:s t_c:s out:b;
thrust_coefficient gamma:s pe_pc:s pa_pc:s area_ratio:s out:b;
exhaust_velocity gamma:s r_specific:s t_c:s pe_pc:s out:b;
area_ratio_from_mach gamma:s mach:s out:b;
pressure_ratio_from_mach gamma:s mach:s out:b;
mach_from_area_ratio gamma:s area_ratio:s supersonic:i out:b;
normal_shock gamma:s mach:s out:h;
mach_from_shock_pressure_ratio gamma:s p2_p1:s out:b;
rocket_shifting system:y molar_mass:p molar_mass_len:z h_r:s pc_ratio:s pc_pe:s options:o n:b
 n_len:z work:b work_len:z out:r;"""
TYPES = {}
PROTOTYPES = {}
for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
    callback = ct.CFUNCTYPE(scalar, ct.c_void_p, ct.c_int32, scalar)
    types = dict(
        zip(
            ["s", "z", "i", "v", "f", "u", "p", "b"],
            [
                scalar,
                ct.c_size_t,
                ct.c_int32,
                ct.c_void_p,
                callback,
                ct.c_uint32,
                ct.POINTER(scalar),
                ct.POINTER(scalar),
            ],
            strict=True,
        )
    )
    for key, name, fields in (
        ("t", "Thermo", "ctx:v t_low:s t_high:s eval:f"),
        ("o", "Options", "tol:s max_iter:u"),
        ("e", "Equilibrium", "t:s n_total:s iterations:u"),
        ("d", "Detonation", "mach:s p_ratio:s rho_ratio:s t_ratio:s"),
        (
            "r",
            "Rocket",
            "t_chamber:s t_throat:s pt_pc:s t_exit:s velocity_exit:s "
            "area_ratio:s cstar:s cf:s isp_vacuum:s",
        ),
        ("h", "Shock", "mach:s p_ratio:s rho_ratio:s t_ratio:s p0_ratio:s"),
        ("y", "System", "thermo:t thermo_len:z formula:p formula_len:z b:p b_len:z"),
    ):
        types[key] = type(
            name + suffix,
            (ct.Structure,),
            {
                "_fields_": [
                    (field, types[kind])
                    for field, kind in (pair.split(":") for pair in fields.split())
                ]
            },
        )
        if key == "t":
            types[key] = ct.POINTER(types[key])
    types.update(c=ct.POINTER(ct.c_size_t))
    TYPES[suffix] = types
    for row in LAYOUTS.split(";"):
        if row.strip():
            name, *params = row.split()
            params = [param.split(":") for param in params]
            arguments = [
                ct.POINTER(types[kind])
                if key == "out" and kind not in {"p", "b", "c"}
                else types[kind]
                for key, kind in params
            ]
            PROTOTYPES[name + suffix] = (params, [*arguments, ct.POINTER(DETAIL)])
PROTOTYPES = {
    name + suffix: PROTOTYPES[name + suffix]
    for row in LAYOUTS.split(";")
    if row.strip()
    for name in [row.split()[0]]
    for suffix in ("", "_f32")
}
LIB = load()
for name, (_, arguments) in PROTOTYPES.items():
    function = getattr(LIB, "rm_combustion_" + name)
    function.argtypes, function.restype = arguments, ct.c_int32
for name, arguments, result in (
    ("error_kind", [ct.c_int32], ct.c_int32),
    ("error_kind_name", [ct.c_int32], ct.c_char_p),
    ("version", [], ct.c_char_p),
):
    function = getattr(LIB, "rm_combustion_" + name)
    function.argtypes, function.restype = arguments, result
    PROTOTYPES[name] = ([], arguments)
