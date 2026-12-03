# Copyright (c) 2026 Kevin J. Rice

from collections.abc import MutableSequence, Sequence
from typing import TypeAlias

V: TypeAlias = MutableSequence[float]
T: TypeAlias = Sequence[object]

def equilibrium_work_len(elements: int, species: int) -> int: ...
def mixture_cp_r(thermo: T, n: V, t: float) -> float: ...
def mixture_h_r(thermo: T, n: V, t: float) -> float: ...
def mixture_s_r(
    thermo: T,
    n: V,
    t: float,
    p_ratio: float,
) -> float: ...
def temperature_from_enthalpy(
    thermo: T,
    n: V,
    h_r: float,
) -> float: ...
def temperature_from_entropy(
    thermo: T,
    n: V,
    s_r: float,
    p_ratio: float,
) -> float: ...
def equilibrium_tp(
    system: object,
    t: float,
    p_ratio: float,
    options: object,
    n: V,
    work: V,
) -> object: ...
def equilibrium_hp(
    system: object,
    h_r: float,
    p_ratio: float,
    options: object,
    n: V,
    work: V,
) -> object: ...
def equilibrium_sp(
    system: object,
    s_r: float,
    p_ratio: float,
    options: object,
    n: V,
    work: V,
) -> object: ...
def solve_dense(n: int, a: V, b: V) -> None: ...
def mixture_u_r(thermo: T, n: V, t: float) -> float: ...
def flame_temperature_hp(
    thermo: T,
    reactants: V,
    t_reactants: float,
    products: V,
) -> float: ...
def flame_temperature_uv(
    thermo: T,
    reactants: V,
    t_reactants: float,
    products: V,
) -> float: ...
def explosion_pressure_ratio(
    reactants: V,
    t_reactants: float,
    products: V,
    t_products: float,
) -> float: ...
def flame_temperature_hp_loss(
    thermo: T,
    reactants: V,
    t_reactants: float,
    products: V,
    heat_loss_r: float,
) -> float: ...
def preheat_temperature_hp(
    thermo: T,
    reactants: V,
    products: V,
    t_flame: float,
) -> float: ...
def cj_detonation(gamma: float, q_rt: float) -> object: ...
def equilibrium_work_len_f32(elements: int, species: int) -> int: ...
def mixture_cp_r_f32(thermo: T, n: V, t: float) -> float: ...
def mixture_h_r_f32(thermo: T, n: V, t: float) -> float: ...
def mixture_s_r_f32(
    thermo: T,
    n: V,
    t: float,
    p_ratio: float,
) -> float: ...
def temperature_from_enthalpy_f32(
    thermo: T,
    n: V,
    h_r: float,
) -> float: ...
def temperature_from_entropy_f32(
    thermo: T,
    n: V,
    s_r: float,
    p_ratio: float,
) -> float: ...
def equilibrium_tp_f32(
    system: object,
    t: float,
    p_ratio: float,
    options: object,
    n: V,
    work: V,
) -> object: ...
def equilibrium_hp_f32(
    system: object,
    h_r: float,
    p_ratio: float,
    options: object,
    n: V,
    work: V,
) -> object: ...
def equilibrium_sp_f32(
    system: object,
    s_r: float,
    p_ratio: float,
    options: object,
    n: V,
    work: V,
) -> object: ...
def solve_dense_f32(n: int, a: V, b: V) -> None: ...
def mixture_u_r_f32(thermo: T, n: V, t: float) -> float: ...
def flame_temperature_hp_f32(
    thermo: T,
    reactants: V,
    t_reactants: float,
    products: V,
) -> float: ...
def flame_temperature_uv_f32(
    thermo: T,
    reactants: V,
    t_reactants: float,
    products: V,
) -> float: ...
def explosion_pressure_ratio_f32(
    reactants: V,
    t_reactants: float,
    products: V,
    t_products: float,
) -> float: ...
def flame_temperature_hp_loss_f32(
    thermo: T,
    reactants: V,
    t_reactants: float,
    products: V,
    heat_loss_r: float,
) -> float: ...
def preheat_temperature_hp_f32(
    thermo: T,
    reactants: V,
    products: V,
    t_flame: float,
) -> float: ...
def cj_detonation_f32(gamma: float, q_rt: float) -> object: ...
