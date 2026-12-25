# Copyright (c) 2026 Kevin J. Rice
"""C ABI mirrors and the single ordered prototype registry."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The selected native library is absent."""


def library_name() -> str:
    """Return the file name of the C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_combustion_capi.dll"
    suffix = "dylib" if sys.platform == "darwin" else "so"
    return f"libricemath_combustion_capi.{suffix}"


def module_file() -> Path | None:
    """Return the file of the pyo3 module without importing it, or None when it is absent."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin) if spec is not None and spec.origin else None


def load() -> ct.CDLL:
    """Load the environment override, _lib/, the repository library or the pyo3 module file."""
    name = library_name()
    bundled = Path(__file__).resolve().parent / "_lib" / name
    default = Path(__file__).resolve().parents[2] / "target/release" / name
    override = os.environ.get("RICEMATH_COMBUSTION_LIB")
    module = module_file()
    candidates = [Path(override)] if override else [bundled, default]
    if not override and module is not None:
        # The module file keeps the exported C functions (a source package has no _lib/).
        candidates.append(module)
    for selected in candidates:
        if selected.is_file():
            return ct.CDLL(str(selected.resolve()))
    message = (
        f"Library not found: RICEMATH_COMBUSTION_LIB={override or '(unset)'}; "
        f"wheel={bundled}; default={default}; module={module or '(not installed)'}"
    )
    raise LibraryNotFoundError(message)


LAYOUTS = """equilibrium_work_len elements:z species:z out:c
mixture_cp_r thermo:t n:p t:s out:b
mixture_h_r thermo:t n:p t:s out:b
mixture_s_r thermo:t n:p t:s p_ratio:s out:b
temperature_from_enthalpy thermo:t n:p h_r:s out:b
temperature_from_entropy thermo:t n:p s_r:s p_ratio:s out:b
equilibrium_tp system:y t:s p_ratio:s options:o n:b work:b out:e
equilibrium_hp system:y h_r:s p_ratio:s options:o n:b work:b out:e
equilibrium_sp system:y s_r:s p_ratio:s options:o n:b work:b out:e
solve_dense n:z a:b b:b
mixture_u_r thermo:t n:p t:s out:b
flame_temperature_hp thermo:t reactants:p t_reactants:s products:p out:b
flame_temperature_uv thermo:t reactants:p t_reactants:s products:p out:b
explosion_pressure_ratio reactants:p t_reactants:s products:p t_products:s out:b
flame_temperature_hp_loss thermo:t reactants:p t_reactants:s products:p heat_loss_r:s out:b
preheat_temperature_hp thermo:t reactants:p products:p t_flame:s out:b
cj_detonation gamma:s q_rt:s out:d
element_totals formula:p n:p b:b
stoichiometric_ratio valence:p fuel:p oxidizer:p out:b
equivalence_ratio valence:p fuel:p oxidizer:p ratio:s out:b
reaction_h_r thermo:t nu:p t:s out:b
reaction_ln_kp thermo:t nu:p t:s out:b
reaction_s_r thermo:t nu:p t:s out:b
reaction_cp_r thermo:t nu:p t:s out:b
reaction_ln_kc thermo:t nu:p t:s p_ref:s out:b
arrhenius_rate a:s b:s ea_r:s t:s out:b
reverse_rate_constant kf:s ln_kc:s out:b
rate_of_progress kf:s kr:s conc:p nu:p out:b
falloff_rate_lindemann k0:s kinf:s m:s out:b
falloff_rate_troe k0:s kinf:s m:s t:s a:s t3:s t1:s t2:s has_t2:i out:b
falloff_rate_sri k0:s kinf:s m:s t:s a:s b:s c:s d:s e:s out:b
frozen_gamma thermo:t n:p t:s out:b
frozen_sound_speed thermo:t n:p molar_mass:p t:s out:b
rocket_frozen thermo:t n:p molar_mass:p t_c:s pc_pe:s out:r
characteristic_velocity gamma:s r_specific:s t_c:s out:b
thrust_coefficient gamma:s pe_pc:s pa_pc:s area_ratio:s out:b
exhaust_velocity gamma:s r_specific:s t_c:s pe_pc:s out:b
area_ratio_from_mach gamma:s mach:s out:b
pressure_ratio_from_mach gamma:s mach:s out:b
mach_from_area_ratio gamma:s area_ratio:s supersonic:i out:b
normal_shock gamma:s mach:s out:h
mach_from_shock_pressure_ratio gamma:s p2_p1:s out:b
rocket_shifting system:y molar_mass:p h_r:s pc_ratio:s pc_pe:s options:o n:b work:b out:r
equilibrium_condensed_tp system:y gas_species:z t:s p_ratio:s options:o n:b work:b out:e
equilibrium_derivatives system:y t:s p_ratio:s options:o n:b work:b out:g
equilibrium_ions_tp system:y charges:p electron:z t:s p_ratio:s options:o n:b work:b out:e
equilibrium_newton_tp system:y t:s p_ratio:s options:o n:b work:b out:e
equilibrium_newton_hp system:y h_r:s p_ratio:s t_start:s options:o n:b work:b out:e
equilibrium_newton_sp system:y s_r:s p_ratio:s t_start:s options:o n:b work:b out:e
equilibrium_sound_speed system:y t:s p_ratio:s molar_mass:p options:o n:b work:b out:b
reflected_shock gamma:s mach:s out:k
rocket_finite_area system:y molar_mass:p h_r:s pinj_ratio:s pinj_pe:s ac_at:s
 n_injector:b n_combustor:b n_exit:b work:b out:a
rocket_finite_area_with_options system:y molar_mass:p h_r:s pinj_ratio:s pinj_pe:s ac_at:s options:o
 n_injector:b n_combustor:b n_exit:b work:b out:a""".replace("\n ", " ")
STRUCTS = """t Thermo ctx:v t_low:s t_high:s eval:f
o Options tol:s max_iter:u
e Equilibrium t:s n_total:s iterations:u
d Detonation mach:s p_ratio:s rho_ratio:s t_ratio:s
r Rocket t_chamber:s t_throat:s pt_pc:s t_exit:s velocity_exit:s area_ratio:s cstar:s cf:s
 isp_vacuum:s
h Shock mach:s p_ratio:s rho_ratio:s t_ratio:s p0_ratio:s
y System thermo:t thermo_len:z formula:p formula_len:z b:p b_len:z
g EquilibriumDerivatives equilibrium:e cp_r:s cv_r:s dlnv_dlnt:s dlnv_dlnp:s gamma:s gamma_s:s
k ReflectedShock mach:s p_ratio:s rho_ratio:s t_ratio:s
m CombustorState t:s p_ratio:s velocity:s n_total:s
a FiniteAreaRocket injector:m combustor:m p_inf_ratio:s rocket:r""".replace("\n ", " ")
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
    for row in LAYOUTS.splitlines():
        name, *fields = row.split()
        params = []
        for key, kind in (p.split(":") for p in fields):
            params.append((key, kind))
            if kind in {"t", "p", "b"} and key != "out":
                params.append((key + "_len", "z"))
        arguments = [
            ct.POINTER(types[kind]) if key == "out" and kind not in {"p", "b", "c"} else types[kind]
            for key, kind in params
        ]
        PROTOTYPES[name + suffix] = (params, [*arguments, ct.POINTER(TYPES[""]["detail"])])
DETAIL = TYPES[""]["detail"]
PROTOTYPES = {
    name + suffix: PROTOTYPES[name + suffix]
    for row in LAYOUTS.splitlines()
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
