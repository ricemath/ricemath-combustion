"""Typed signatures for the first binding row."""

from collections.abc import MutableSequence, Sequence

def equilibrium_work_len(elements: int, species: int) -> int: ...
def mixture_cp_r(thermo: Sequence[object], n: MutableSequence[float], t: float) -> float: ...
def mixture_h_r(thermo: Sequence[object], n: MutableSequence[float], t: float) -> float: ...
def mixture_s_r(
    thermo: Sequence[object], n: MutableSequence[float], t: float, p_ratio: float
) -> float: ...
def temperature_from_enthalpy(
    thermo: Sequence[object], n: MutableSequence[float], h_r: float
) -> float: ...
def temperature_from_entropy(
    thermo: Sequence[object], n: MutableSequence[float], s_r: float, p_ratio: float
) -> float: ...
def equilibrium_tp(
    system: object,
    t: float,
    p_ratio: float,
    options: object,
    n: MutableSequence[float],
    work: MutableSequence[float],
) -> object: ...
def equilibrium_hp(
    system: object,
    h_r: float,
    p_ratio: float,
    options: object,
    n: MutableSequence[float],
    work: MutableSequence[float],
) -> object: ...
def equilibrium_sp(
    system: object,
    s_r: float,
    p_ratio: float,
    options: object,
    n: MutableSequence[float],
    work: MutableSequence[float],
) -> object: ...
def solve_dense(n: int, a: MutableSequence[float], b: MutableSequence[float]) -> None: ...
def mixture_u_r(thermo: Sequence[object], n: MutableSequence[float], t: float) -> float: ...
def flame_temperature_hp(
    thermo: Sequence[object],
    reactants: MutableSequence[float],
    t_reactants: float,
    products: MutableSequence[float],
) -> float: ...
def flame_temperature_uv(
    thermo: Sequence[object],
    reactants: MutableSequence[float],
    t_reactants: float,
    products: MutableSequence[float],
) -> float: ...
def explosion_pressure_ratio(
    reactants: MutableSequence[float],
    t_reactants: float,
    products: MutableSequence[float],
    t_products: float,
) -> float: ...
def flame_temperature_hp_loss(
    thermo: Sequence[object],
    reactants: MutableSequence[float],
    t_reactants: float,
    products: MutableSequence[float],
    heat_loss_r: float,
) -> float: ...
def preheat_temperature_hp(
    thermo: Sequence[object],
    reactants: MutableSequence[float],
    products: MutableSequence[float],
    t_flame: float,
) -> float: ...
def cj_detonation(gamma: float, q_rt: float) -> object: ...
def equilibrium_work_len_f32(elements: int, species: int) -> int: ...
def mixture_cp_r_f32(thermo: Sequence[object], n: MutableSequence[float], t: float) -> float: ...
def mixture_h_r_f32(thermo: Sequence[object], n: MutableSequence[float], t: float) -> float: ...
def mixture_s_r_f32(
    thermo: Sequence[object], n: MutableSequence[float], t: float, p_ratio: float
) -> float: ...
def temperature_from_enthalpy_f32(
    thermo: Sequence[object], n: MutableSequence[float], h_r: float
) -> float: ...
def temperature_from_entropy_f32(
    thermo: Sequence[object], n: MutableSequence[float], s_r: float, p_ratio: float
) -> float: ...
def equilibrium_tp_f32(
    system: object,
    t: float,
    p_ratio: float,
    options: object,
    n: MutableSequence[float],
    work: MutableSequence[float],
) -> object: ...
def equilibrium_hp_f32(
    system: object,
    h_r: float,
    p_ratio: float,
    options: object,
    n: MutableSequence[float],
    work: MutableSequence[float],
) -> object: ...
def equilibrium_sp_f32(
    system: object,
    s_r: float,
    p_ratio: float,
    options: object,
    n: MutableSequence[float],
    work: MutableSequence[float],
) -> object: ...
def solve_dense_f32(n: int, a: MutableSequence[float], b: MutableSequence[float]) -> None: ...
def mixture_u_r_f32(thermo: Sequence[object], n: MutableSequence[float], t: float) -> float: ...
def flame_temperature_hp_f32(
    thermo: Sequence[object],
    reactants: MutableSequence[float],
    t_reactants: float,
    products: MutableSequence[float],
) -> float: ...
def flame_temperature_uv_f32(
    thermo: Sequence[object],
    reactants: MutableSequence[float],
    t_reactants: float,
    products: MutableSequence[float],
) -> float: ...
def explosion_pressure_ratio_f32(
    reactants: MutableSequence[float],
    t_reactants: float,
    products: MutableSequence[float],
    t_products: float,
) -> float: ...
def flame_temperature_hp_loss_f32(
    thermo: Sequence[object],
    reactants: MutableSequence[float],
    t_reactants: float,
    products: MutableSequence[float],
    heat_loss_r: float,
) -> float: ...
def preheat_temperature_hp_f32(
    thermo: Sequence[object],
    reactants: MutableSequence[float],
    products: MutableSequence[float],
    t_flame: float,
) -> float: ...
def cj_detonation_f32(gamma: float, q_rt: float) -> object: ...
