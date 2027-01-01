"""Write fresh oracle points that are not in tests/fixtures/ or tests/data/ (SVERIF 2, D2 and D3).

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH] [--date YYYY-MM-DD]
The oracle comes from tools/oracle/ (mpmath, 40 digits); no reference value is typed here.
The upstream column holds the independent route X of tools/oracle/gen_normalshock.py (needs
numpy and scipy) for normal_shock, or `-`. With --upstream-src the path is put on sys.path
so that the upstream code of PROVENANCE.md can be imported by the oracle modules.
"""

from __future__ import annotations

import argparse
import importlib
import pathlib
import re
import struct
import sys
import types
from typing import TYPE_CHECKING, Any, TypeAlias

if TYPE_CHECKING:
    # mpmath exposes mpf as a context factory rather than a static type.
    OracleFloat: TypeAlias = Any

ROOT = pathlib.Path(__file__).resolve().parents[2]


def round_to(value: float, typ: str) -> float:
    """Round a float to f32 (struct) or keep f64."""
    if typ != "f32":
        return value
    try:
        return struct.unpack("<f", struct.pack("<f", value))[0]
    except OverflowError:
        return float("inf")


NUMBER = re.compile(r"[-+]?\d+\.?\d*(?:[eE][-+]?\d+)?")


def fixture_lines(function: str) -> list[set[float]]:
    """Return the set of floats of every fixture line that names the function."""
    out: list[set[float]] = []
    folders = [ROOT / "tests" / "fixtures", ROOT / "tests" / "data"]
    for path in [p for folder in folders for p in folder.glob("*.tsv")]:
        for line in path.read_text().splitlines():
            wanted = not line.startswith("#") and function in line
            out.extend([{float(n) for n in NUMBER.findall(line)}] if wanted else [])
    return out


def in_fixtures(held: list[set[float]], point: tuple[float, ...], typ: str) -> bool:
    """Tell whether one fixture line holds every input of the point (after rounding)."""
    return any(all(round_to(v, typ) in {round_to(h, typ) for h in line} for v in point)
               for line in held)


def inputs() -> dict[str, list[tuple[float, ...]]]:
    """Return the inputs: inside the range, near each end, each side of M = 1 and q = 0."""
    return {
        "cj_detonation": [(1.13, 0.5), (1.27, 3.7), (1.33, 55.0), (1.0001, 2.5),
                          (1.9, 1e-3), (1.27, 1e-12)],
        "normal_shock": [(1.13, 1.000123), (1.27, 1.37), (1.4, 3.3), (1.667, 7.7),
                         (1.27, 250.5)],
        "area_ratio_from_mach": [(1.17, 0.31), (1.17, 0.9987), (1.17, 1.0013),
                                 (1.31, 2.6), (1.31, 9.9)],
        "characteristic_velocity": [(1.17, 287.3, 3010.0), (1.23, 411.9, 2480.5),
                                    (1.61, 2077.1, 330.2)],
        "exhaust_velocity": [(1.17, 287.3, 3010.0, 0.0123), (1.23, 411.9, 2480.5, 0.5),
                             (1.31, 361.7, 3500.0, 0.99)],
        "mach_from_shock_pressure_ratio": [(1.13, 1.7), (1.27, 6.25), (1.4, 31.5),
                                           (1.667, 1.0003)],
        "arrhenius_rate": [(3.1e6, 0.7, 5200.0, 850.0), (1.9e-3, -1.3, 12000.0, 1900.0),
                           (7.7e12, 0.0, 0.0, 410.0), (4.4e9, 1.9, 2300.0, 2750.0)],
        "reverse_rate_constant": [(2.3e5, 1.7), (8.1e3, -4.2), (6.6e8, 11.5)],
        # kf, kr, c1, c2, nu1, nu2: two species, reactant first, product second
        "rate_of_progress": [(2.5e3, 1.1e-2, 0.37, 1.9, -1.0, 1.0),
                             (7.1e4, 3.3, 1.6, 0.21, -2.0, 1.0),
                             (9.7e2, 0.0, 0.45, 0.8, -1.5, 2.0)],
        # n_r1, n_r2, t_r, n_p1, n_p2, t_p
        "explosion_pressure_ratio": [(1.0, 3.76, 301.0, 1.0, 3.76, 2407.5),
                                     (2.0, 0.5, 455.5, 0.3, 2.9, 3010.0),
                                     (0.7, 1.9, 288.0, 1.3, 1.1, 1203.0)],
        # valence 2, fuel 2, oxidizer 2, ratio
        "equivalence_ratio": [(1.0, -2.0, 2.0, 0.0, 0.0, 2.0, 0.25),
                              (4.0, -2.0, 3.0, 1.0, 0.0, 1.0, 17.2),
                              (1.0, -2.0, 3.0, 0.5, 0.1, 1.9, 2.7),
                              (3.0, -1.0, 1.7, 0.9, 0.2, 1.4, 0.61)],
    }


SPECIES = ["X2", "Y2", "X2Y", "XY"]  # synthetic species of tests/fixtures/species.tsv


def additional_inputs() -> dict[str, list[tuple[float, ...]]]:
    """Return inputs for previously missing arithmetic, nozzle and frozen-property checks."""
    return {
        "solve_dense": [(3.7, 0.2, -0.4, 2.9, 1.3, -0.7),
                        (0.1, 3.3, 2.7, -0.6, 7.1, 2.3),
                        (7.9, -1.2, 0.8, 4.1, -2.7, 6.3)],
        "element_totals": [(2.0, 1.0, 0.0, 3.0, 0.73, 1.31),
                           (1.0, 2.0, 3.0, 1.0, 2.13, 0.41),
                           (3.0, 0.0, 1.0, 2.0, 0.29, 4.17)],
        "stoichiometric_ratio": [(1.0, -2.0, 2.3, 0.1, 0.2, 1.7),
                                 (4.0, -1.0, 0.7, 0.3, 0.1, 2.9),
                                 (3.0, -2.0, 1.9, 0.4, 0.3, 1.1)],
        "pressure_ratio_from_mach": [(1.19, 0.43), (1.37, 1.73), (1.51, 4.31)],
        "thrust_coefficient": [(1.19, 0.031, 0.011, 3.7),
                               (1.37, 0.071, 0.031, 2.9),
                               (1.51, 0.017, 0.0, 7.3)],
        "mach_from_area_ratio": [(1.19, 1.43, 0.0), (1.37, 2.73, 1.0),
                                 (1.51, 4.31, 0.0), (1.23, 1.17, 1.0)],
        "frozen_gamma": [(0.37, 1.13, 0.19, 0.41, 713.0),
                          (1.17, 0.29, 0.43, 0.11, 1837.0),
                          (0.23, 0.61, 1.31, 0.17, 4139.0)],
        "frozen_sound_speed": [(0.37, 1.13, 0.19, 0.41, 713.0, 0.023, 0.037, 0.041, 0.029),
                                (1.17, 0.29, 0.43, 0.11, 1837.0, 0.031, 0.047, 0.053, 0.039),
                                (0.23, 0.61, 1.31, 0.17, 4139.0, 0.019, 0.043, 0.061, 0.033)],
    }


def additional_oracle(function: str, values: list, typ: str) -> tuple[list, list]:
    """Use high-precision linear algebra and condition derivatives, never crate outputs."""
    mp = importlib.import_module("mpmath")
    fm = importlib.import_module("formulas")
    if function == "solve_dense":
        matrix = mp.matrix([values[:2], values[2:4]])
        rhs = mp.matrix(values[4:])
        solution = mp.lu_solve(matrix, rhs)
        inverse = matrix**-1
        magnitudes = [mp.fsum(abs(matrix[i, j] * solution[j]) for j in range(2))
                      + abs(rhs[i]) for i in range(2)]
        # 16 n = 32 for n=2; replay multiplies each component scale by 32 eps.
        scales = [mp.fsum(abs(inverse[i, j]) * magnitudes[j] for j in range(2))
                  for i in range(2)]
        return list(solution), scales
    if function == "element_totals":
        result = [mp.fsum(values[2*i+j] * values[4+j] for j in range(2)) for i in range(2)]
        # 16 eps sum, represented using the replay's 32 eps multiplier.
        return result, [abs(v) / 2 for v in result]
    if function == "stoichiometric_ratio":
        def evaluate(*v: OracleFloat) -> OracleFloat:
            return -(v[0]*v[2] + v[1]*v[3]) / (v[0]*v[4] + v[1]*v[5])
    elif function == "mach_from_area_ratio":
        branch = bool(values[2])
        values = values[:2]
        def evaluate(*v: OracleFloat) -> OracleFloat:
            return fm.mach_from_area(v[0], v[1], supersonic=branch)[0]
    elif function.startswith("frozen_"):
        gen = importlib.import_module("gen_fixtures")
        sps = [gen.species_of(typ)[name] for name in SPECIES]
        gas = mp.mpf(gen.rnd(fm.R_SI, typ))
        def evaluate(*v: OracleFloat) -> OracleFloat:
            gamma = fm.frozen_gamma(sps, list(v[:4]), v[4])
            if function == "frozen_gamma":
                return gamma
            mass = mp.fsum(a*b for a, b in zip(v[:4], v[5:], strict=True))
            return mp.sqrt(gamma * mp.fsum(v[:4]) * gas * v[4] / mass)
    else:
        evaluate = {"pressure_ratio_from_mach": fm.pressure_from_mach,
                    "thrust_coefficient": fm.thrust_coefficient}[function]
    value = evaluate(*values)
    scale = abs(value) + mp.fsum(abs(v * mp.diff(
        lambda x, i=i: evaluate(*values[:i], x, *values[i+1:]), v))
                               for i, v in enumerate(values))
    # Stoichiometric sums and ratios use 16 eps, the other forms use 32 eps.
    return [value], [scale / 2 if function == "stoichiometric_ratio" else scale]


def additional_rows(mp: types.ModuleType) -> list:
    """Build additional fresh points with separate bounds for every output component."""
    rows = []
    for function, points in additional_inputs().items():
        held = fixture_lines(function)
        for typ in ("f64", "f32"):
            for point in points:
                rounded = tuple(round_to(x, typ) for x in point)
                if in_fixtures(held, rounded, typ):
                    msg = f"additional point already in fixtures: {function} {typ} {rounded}"
                    raise ValueError(msg)
                values, scales = additional_oracle(function, [mp.mpf(x) for x in rounded], typ)
                rows.append((function, typ, ",".join(map(repr, rounded)),
                             ",".join(mp.nstr(v, 17) for v in values), "-",
                             ",".join(mp.nstr(v, 17) for v in scales)))
    return rows


def species_inputs() -> dict[str, list[tuple[float, ...]]]:
    """Return the inputs of the functions that take the synthetic species (SPECIES order).

    Mixture: n1..n4, t (and p_ratio). Reaction: nu1..nu4, t (and p_ref). Flame: reactants
    n1..n4, t_reactants, products n1..n4 (and heat_loss_r). Preheat: reactants, products, t_flame.
    """
    rxn = [(-1.0, -0.5, 1.0, 0.0, 730.0), (-0.5, -0.5, 0.0, 1.0, 1715.0),
           (0.0, -0.5, 1.0, -1.0, 3310.0), (-1.0, -0.5, 1.0, 0.0, 5420.0)]
    reac, prod = (1.0, 2.5, 0.0, 0.0), (0.0, 2.0, 1.0, 0.0)
    reac2, prod2 = (0.7, 0.9, 0.3, 0.1), (0.2, 0.65, 0.5, 0.3)
    return {
        "mixture_cp_r": [(0.3, 1.7, 0.0, 0.25, 455.0), (2.1, 0.4, 0.9, 0.0, 1333.0),
                         (0.5, 0.5, 0.5, 0.5, 4870.0)],
        "mixture_h_r": [(0.3, 1.7, 0.0, 0.25, 455.0), (2.1, 0.4, 0.9, 0.0, 1333.0),
                        (0.5, 0.5, 0.5, 0.5, 4870.0)],
        "mixture_u_r": [(0.3, 1.7, 0.0, 0.25, 455.0), (2.1, 0.4, 0.9, 0.0, 1333.0),
                        (0.5, 0.5, 0.5, 0.5, 4870.0)],
        "mixture_s_r": [(0.3, 1.7, 0.0, 0.25, 455.0, 0.37), (2.1, 0.4, 0.9, 0.0, 1333.0, 7.5),
                        (0.5, 0.5, 0.5, 0.5, 4870.0, 1.0)],
        "temperature_from_enthalpy": [(0.3, 1.7, 0.0, 0.25, 455.0), (2.1, 0.4, 0.9, 0.0, 1333.0),
                                      (0.5, 0.5, 0.5, 0.5, 4870.0)],
        "temperature_from_entropy": [(0.3, 1.7, 0.0, 0.25, 455.0, 0.37),
                                     (2.1, 0.4, 0.9, 0.0, 1333.0, 7.5),
                                     (0.5, 0.5, 0.5, 0.5, 4870.0, 1.0)],
        "reaction_h_r": rxn[:3],
        "reaction_ln_kp": rxn[:3],
        "reaction_s_r": rxn,
        "reaction_cp_r": rxn,
        "reaction_ln_kc": [(*r, p) for r, p in zip(rxn, (1e5, 101325.0, 2.5e6, 750.0),
                                                   strict=True)],
        "flame_temperature_hp": [(*reac, 300.0, *prod), (*reac2, 410.0, *prod2),
                                 (*reac, 820.0, *prod)],
        "flame_temperature_uv": [(*reac, 300.0, *prod), (*reac2, 410.0, *prod2),
                                 (*reac, 820.0, *prod)],
        "flame_temperature_hp_loss": [(*reac, 300.0, *prod, 1500.0),
                                      (*reac2, 410.0, *prod2, 250.5),
                                      (*reac, 820.0, *prod, -730.0)],
        "preheat_temperature_hp": [(*reac, *prod, 2950.0), (*reac2, *prod2, 1120.0),
                                   (*reac, *prod, 4430.0)],
    }


def species_oracle(function: str, typ: str, q: tuple[float, ...]) -> tuple[list, object]:
    """Return the oracle value and its rounding scale (route O bound: 32 u scale)."""
    fm = importlib.import_module("formulas")
    gen = importlib.import_module("gen_fixtures")
    mp = importlib.import_module("mpmath")
    sps_all = gen.species_of(typ)
    c = types.SimpleNamespace(fm=fm, gen=gen, mp=mp, typ=typ,
                              sps=[sps_all[s] for s in SPECIES],
                              v=[mp.mpf(x) for x in q])
    c.n, c.t = c.v[:4], c.v[4] if len(c.v) > 4 else None
    if function in ("temperature_from_enthalpy", "temperature_from_entropy"):
        return [], None  # handled in species_points: the target is made from t first
    if function.startswith("mixture_"):
        return _mixture_oracle(function, c)
    if function.startswith("reaction_"):
        return _reaction_oracle(function, c)
    return _flame_oracle(function, c)


def _h_sc(c: types.SimpleNamespace, n: list, t: OracleFloat) -> OracleFloat:
    """Return the enthalpy rounding scale of the amounts n at t."""
    return t * c.mp.fsum(abs(a) * c.fm.h_scale(sp, t) for sp, a in zip(c.sps, n, strict=True))


def _mixture_oracle(function: str, c: types.SimpleNamespace) -> tuple[list, object]:
    """Return the oracle value and scale of a mixture_ function."""
    fm, mp, sps, n, t, v = c.fm, c.mp, c.sps, c.n, c.t, c.v
    if function == "mixture_cp_r":
        sc = mp.fsum(a * fm.cp_scale(sp, t) for sp, a in zip(sps, n, strict=True))
        return [fm.mix_cp(sps, n, t)], sc
    if function == "mixture_h_r":
        return [fm.mix_h(sps, n, t)], _h_sc(c, n, t)
    if function == "mixture_u_r":
        return [fm.mix_h(sps, n, t) - mp.fsum(n) * t], _h_sc(c, n, t) + mp.fsum(n) * t
    tot = mp.fsum(n)
    sc = mp.fsum(a * (fm.s_scale(sp, t) + abs(mp.log(a / tot)) + abs(mp.log(v[5])))
                 for sp, a in zip(sps, n, strict=True) if a > 0)
    return [fm.mix_s(sps, n, t, v[5])], sc


def _reaction_oracle(function: str, c: types.SimpleNamespace) -> tuple[list, object]:
    """Return the oracle value and scale of a reaction_ function."""
    fm, mp, n, t, v = c.fm, c.mp, c.n, c.t, c.v
    pairs = list(zip(c.sps, n, strict=True))
    sch = mp.fsum(abs(a) * fm.h_scale(sp, t) for sp, a in pairs)
    scs = mp.fsum(abs(a) * fm.s_scale(sp, t) for sp, a in pairs)
    table = {
        "reaction_h_r": lambda: ([t * mp.fsum(a * fm.h_rt(sp, t) for sp, a in pairs)],
                                 t * sch),
        "reaction_ln_kp": lambda: ([-mp.fsum(a * fm.g_rt(sp, t) for sp, a in pairs)],
                                   sch + scs),
        "reaction_s_r": lambda: ([mp.fsum(a * fm.s_r(sp, t) for sp, a in pairs)], scs),
        "reaction_cp_r": lambda: ([mp.fsum(a * fm.cp_r(sp, t) for sp, a in pairs)],
                                  mp.fsum(abs(a) * fm.cp_scale(sp, t) for sp, a in pairs)),
    }
    if function in table:
        return table[function]()
    gas = mp.mpf(c.gen.rnd(8.31446261815324, c.typ))
    dn = mp.fsum(n)
    factor = mp.log(gas * t / v[5])
    value = -mp.fsum(a * fm.g_rt(sp, t) for sp, a in pairs) - dn * factor
    return [value], sch + scs + abs(dn) * (abs(factor) + 2)


def _flame_oracle(function: str, c: types.SimpleNamespace) -> tuple[list, object]:
    """Return the oracle value and scale of a flame or preheat temperature function."""
    fm, mp, sps, v = c.fm, c.mp, c.sps, c.v
    lo, hi = fm.common_range(sps)
    if function == "preheat_temperature_hp":
        r, p, tf = v[:4], v[4:8], v[8]
        target = fm.mix_h(sps, p, tf)
        to = fm.secant_root(lambda x: fm.mix_h(sps, r, x) - target, lo, hi)
        return [to], to + (_h_sc(c, r, to) + _h_sc(c, p, tf)) / fm.mix_cp(sps, r, to)
    r, tr, p = v[:4], v[4], v[5:9]
    uv = function == "flame_temperature_uv"
    loss = v[9] if function == "flame_temperature_hp_loss" else mp.mpf(0)
    target = fm.mix_h(sps, r, tr) - loss - (mp.fsum(r) * tr if uv else 0)

    def f(x: object) -> object:
        return fm.mix_h(sps, p, x) - (mp.fsum(p) * x if uv else 0) - target

    to = fm.secant_root(f, lo, hi)
    cp = fm.mix_cp(sps, p, to) - (mp.fsum(p) if uv else 0)
    extra = mp.fsum(r) * tr + mp.fsum(p) * to if uv else 0
    return [to], to + (_h_sc(c, r, tr) + _h_sc(c, p, to) + abs(loss) + extra) / cp


def inverse_point(function: str, typ: str, q: tuple[float, ...]) -> tuple[tuple, list, object]:
    """Return the inputs (target rounded to the type), the temperature and its scale."""
    fm = importlib.import_module("formulas")
    gen = importlib.import_module("gen_fixtures")
    mp = importlib.import_module("mpmath")
    sps_all = gen.species_of(typ)
    sps = [sps_all[s] for s in SPECIES]
    n = [mp.mpf(x) for x in q[:4]]
    lo, hi = fm.common_range(sps)
    if function == "temperature_from_enthalpy":
        h = round_to(float(fm.mix_h(sps, n, mp.mpf(q[4]))), typ)
        to = fm.secant_root(lambda x: fm.mix_h(sps, n, x) - mp.mpf(h), lo, hi)
        hs = to * mp.fsum(a * fm.h_scale(sp, to) for sp, a in zip(sps, n, strict=True))
        return (*q[:4], h), [to], to + hs / fm.mix_cp(sps, n, to)
    pm = mp.mpf(q[5])
    s = round_to(float(fm.mix_s(sps, n, mp.mpf(q[4]), pm)), typ)
    to = fm.secant_root(lambda x: fm.mix_s(sps, n, x, pm) - mp.mpf(s), lo, hi)
    tot = mp.fsum(n)
    ss = mp.fsum(a * (fm.s_scale(sp, to) + abs(mp.log(a / tot)) + abs(mp.log(pm)))
                 for sp, a in zip(sps, n, strict=True) if a > 0)
    return (*q[:4], s, q[5]), [to], to + ss / fm.mix_cp(sps, n, to) * to


def oracle(function: str, m: list) -> list:
    """Call the oracle function of tools/oracle/ that belongs to the public function."""
    formulas = importlib.import_module("formulas")
    mp = importlib.import_module("mpmath")
    table = {
        "cj_detonation": importlib.import_module("gen_cjdetonation").oracle,
        "normal_shock": lambda *a: list(importlib.import_module("gen_normalshock").shock(*a)),
        "area_ratio_from_mach": lambda *a: [formulas.area_from_mach(*a)],
        "characteristic_velocity": lambda *a: [formulas.cstar_gamma(*a)],
        "exhaust_velocity": lambda *a: [formulas.exhaust_velocity(*a)],
        "mach_from_shock_pressure_ratio": lambda g, p: [
            mp.sqrt(1 + (p - 1) * (g + 1) / (2 * g))],
        "arrhenius_rate": lambda a, b, e, t: [mp.exp(mp.log(a) + b * mp.log(t) - e / t)],
        "reverse_rate_constant": lambda kf, lk: [kf / mp.exp(lk)],
        "rate_of_progress": lambda kf, kr, c1, c2, n1, n2: [
            kf * c1 ** (-n1) - kr * c2 ** n2],
        "explosion_pressure_ratio": lambda a, b, tr, c, d, tp: [(c + d) * tp / ((a + b) * tr)],
        "equivalence_ratio": lambda v1, v2, f1, f2, o1, o2, r: [
            -(v1 * f1 + v2 * f2) / (v1 * o1 + v2 * o2) / r],
    }
    return table[function](*m)


def upstream_version() -> str:
    """Return the numpy and scipy versions, or none."""
    try:
        np = importlib.import_module("numpy")
        sp = importlib.import_module("scipy")
    except ImportError:
        return "none"
    return f"numpy {np.__version__} scipy {sp.__version__}"


def plain_rows(mp: types.ModuleType) -> tuple[list, int]:
    """Return the rows of the functions that need no species data, and the dropped count."""
    rows, dropped = [], 0
    for function, points in inputs().items():
        held = fixture_lines(function)
        for typ in ("f64", "f32"):
            for p in points:
                q = tuple(round_to(x, typ) for x in p)
                if in_fixtures(held, q, typ):
                    dropped += 1
                    continue
                values = [mp.mpf(x) for x in q]
                o = oracle(function, values)
                scales = [abs(value) + mp.fsum(abs(v * mp.diff(
                    lambda z, i=i, j=j, fn=function, vals=values: oracle(
                        fn, [*vals[:i], z, *vals[i+1:]])[j], v))
                                              for i, v in enumerate(values))
                          for j, value in enumerate(o)]
                x = "-"
                if function == "normal_shock":
                    shock = importlib.import_module("gen_normalshock")
                    x = ",".join(repr(float(v)) for v in shock.independent(*q))
                rows.append((function, typ, ",".join(repr(v) for v in q),
                             ",".join(mp.nstr(v, 17) for v in o), x,
                             ",".join(mp.nstr(v, 17) for v in scales)))
    return rows, dropped


def species_rows(mp: types.ModuleType) -> tuple[list, int]:
    """Return the rows of the species functions, and the dropped count."""
    rows, dropped = [], 0
    for function, points in species_inputs().items():
        held = fixture_lines(function)
        for typ in ("f64", "f32"):
            for p in points:
                q = tuple(round_to(x, typ) for x in p)
                if function.startswith("temperature_from_"):
                    q, o, sc = inverse_point(function, typ, q)
                else:
                    o, sc = species_oracle(function, typ, q)
                if in_fixtures(held, q, typ):
                    dropped += 1
                    continue
                rows.append((function, typ, ",".join(repr(v) for v in q),
                             ",".join(mp.nstr(v, 17) for v in o), "-", mp.nstr(sc, 6)))
    return rows, dropped


def equilibrium_rows(mp: types.ModuleType) -> list:
    """Solve fresh equilibrium states and rounded H/S targets using independent equations."""
    fm = importlib.import_module("formulas")
    gen = importlib.import_module("gen_fixtures")
    rows = []
    for typ in ("f64", "f32"):
        sps = [gen.species_of(typ)[name] for name in SPECIES]
        matrix = fm.formula_matrix(sps, ["X", "Y"])
        for case in ((2.31, 1.17, 1733.0, 0.73), (1.73, 2.19, 2731.0, 3.17),
                     (3.13, 0.91, 4139.0, 0.31)):
            b1, b2, t, pressure = [mp.mpf(round_to(v, typ)) for v in case]
            problem = fm.Problem(sps, matrix, [b1, b2])
            n, _ = fm.eq_tp(problem, t, pressure)
            for function in ("equilibrium_tp", "equilibrium_hp", "equilibrium_sp"):
                target = t
                temperature, amounts = t, n
                if function != "equilibrium_tp":
                    entropy = function == "equilibrium_sp"
                    value = fm.mix_s(sps, n, t, pressure) if entropy else fm.mix_h(sps, n, t)
                    target = mp.mpf(round_to(float(value), typ))
                    prop = "s" if entropy else "h"
                    temperature, amounts, _, _ = fm.eq_xp(problem, target, pressure, prop)
                inputs_ = (b1, b2, target, pressure)
                if in_fixtures(fixture_lines(function), tuple(map(float, inputs_)), typ):
                    msg = f"equilibrium point already in fixtures: {function} {inputs_}"
                    raise ValueError(msg)
                output = [temperature, mp.fsum(amounts), *amounts]
                rows.append((function, typ, ",".join(repr(float(v)) for v in inputs_),
                             ",".join(mp.nstr(v, 17) for v in output), "-", "equilibrium"))
    return rows


def species_property_rows(mp: types.ModuleType) -> list:
    """Evaluate NASA7 and NASA9 closed forms in every interval of fresh synthetic inputs."""
    fm = importlib.import_module("formulas")
    gen = importlib.import_module("gen_fixtures")
    rows = []
    cases = {"nasa7_properties": [("X2", 0, t) for t in (413.0, 817.0, 2731.0)]
             + [("XY", 1, t) for t in (617.0, 1837.0, 4139.0)],
             "nasa9_properties": [("N9A", 0, t) for t in (413.0, 2731.0, 13171.0)]
             + [("N9B", 1, t) for t in (617.0, 1837.0, 4139.0)]}
    for function, points in cases.items():
        for typ in ("f64", "f32"):
            species = gen.species_of(typ)
            for name, index, temperature in points:
                t = mp.mpf(round_to(temperature, typ))
                sp = species[name]
                output = [fm.cp_r(sp,t), fm.h_rt(sp,t), fm.s_r(sp,t), fm.g_rt(sp,t)]
                coefficients = list(map(mp.mpf, sp["coef"][fm.interval(sp,t)]))
                if function == "nasa7_properties":
                    a = coefficients
                    terms = [a[0]*(1-mp.log(t)), -a[1]*t/2, -a[2]*t**2/6,
                             -a[3]*t**3/12, -a[4]*t**4/20, a[5]/t, -a[6]]
                else:
                    a = coefficients
                    terms = [-a[0]/(2*t*t), a[1]*(1+mp.log(t))/t, a[2]*(1-mp.log(t)),
                             -a[3]*t/2, -a[4]*t**2/6, -a[5]*t**3/12,
                             -a[6]*t**4/20, a[7]/t, -a[8]]
                scales = [fm.cp_scale(sp,t), fm.h_scale(sp,t), fm.s_scale(sp,t),
                          mp.fsum(abs(v) for v in terms)]
                # Check the actual public property names against every original fixture.
                prefix = "nasa7" if function == "nasa7_properties" else "nasa9"
                for suffix in ("cp_r", "h_rt", "s_r", "g_rt"):
                    if in_fixtures(fixture_lines(prefix+"_"+suffix), (float(t),), typ):
                        msg = f"species temperature already in fixtures: {name} {t}"
                        raise ValueError(msg)
                rows.append((function, typ, f"{index},{float(t)!r}",
                             ",".join(mp.nstr(v,17) for v in output), "-",
                             ",".join(mp.nstr(v,17) for v in scales)))
    return rows


def main() -> None:
    """Draw inputs, drop any that a fixture holds, write the tsv."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", default=None)
    parser.add_argument("--date", default="2026-12-06")
    args = parser.parse_args()
    if args.upstream_src:
        sys.path.insert(0, args.upstream_src)
    sys.path.insert(0, str(ROOT / "tools" / "oracle"))
    mp = importlib.import_module("mpmath")
    mp.mp.dps = 40
    rows, d1 = plain_rows(mp)
    srows, d2 = species_rows(mp)
    rows += srows
    rows += additional_rows(mp)
    rows += equilibrium_rows(mp)
    rows += species_property_rows(mp)
    dropped = d1 + d2
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    head = (f"# generator: tools/sverif/fresh_points.py {args.date} "
            f"mpmath {mp.__version__} upstream {upstream_version()}\n"
            f"# scale: `-` gives the bound rel |oracle|; a number gives the route O bound "
            f"32 u scale (comma-separated component scales allowed); dense n=2: 16 n eps; "
            f"sums/ratios: scales include factor 1/2 for 16 eps (species {','.join(SPECIES)} of "
            f"tests/fixtures/species.tsv)\n")
    with out.open("w") as f:
        f.write(head + "function\ttype\tinputs\toracle\tupstream\tscale\n")
        for r in rows:
            f.write("\t".join(r) + "\n")
    print(f"{len(rows)} rows, {dropped} dropped as fixture rows")


if __name__ == "__main__":
    main()
