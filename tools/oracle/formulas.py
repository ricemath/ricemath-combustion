"""Oracle formulas of ricemath-combustion (mpmath; routes O and S).

The synthetic test chemistry (elements X, Y, Z; NASA 7-term and 9-term species made here from
chosen heat-capacity shapes), the species thermodynamics, mixture sums, the dense solve, the
gas-phase chemical equilibrium (route O: element potentials; route S: the Gordon-McBride
iteration in ln n), the equilibrium at fixed enthalpy or entropy, the constant-gamma rocket
relations, and the frozen and shifting rocket expansions.

Every function takes plain numbers (the inputs rounded to the type of the fixture file) and
works in mpmath at the working precision that the generator sets. The data are synthetic: they
are not the NASA values of any real substance.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import NamedTuple

import mpmath as mp
from mpmath import mpf

R_SI = mpf("8.31446261815324")  # J/(mol K), exact since the 2019 SI
T_REF = mpf("298.15")
MAX_GM_ITER = 500

ELEMENTS = ["X", "Y", "Z"]
ELEMENT_MASS = {"X": mpf("0.001"), "Y": mpf("0.016"), "Z": mpf("0.014")}  # kg/mol, synthetic


@dataclass(frozen=True)
class Shape7:
    """The chosen shape of one synthetic NASA 7-term species."""

    name: str
    formula: dict[str, int]
    low: tuple[str, ...]  # cp/R = sum p_k (T/1000)^k on [200, 1000], k = 0..4
    high: tuple[str, ...]  # q_1 .. q_4 on [1000, 6000]; q_0 makes cp continuous at 1000
    hf: str  # h/R at 298.15 K, in K
    s298: str  # s/R at 298.15 K and the reference pressure


SHAPES7 = [
    Shape7("X2", {"X": 2}, ("3.3", "0.3", "-0.1", "0.05", "-0.01"),
           ("0.45", "-0.06", "0.003", "0"), "0", "15.7"),
    Shape7("Y2", {"Y": 2}, ("3.4", "0.6", "-0.2", "0.04", "-0.005"),
           ("0.4", "-0.05", "0.003", "0"), "0", "24.7"),
    Shape7("X2Y", {"X": 2, "Y": 1}, ("4.0", "0.9", "0.4", "-0.2", "0.03"),
           ("1.3", "-0.15", "0.007", "0"), "-29000", "22.6"),
    Shape7("XY", {"X": 1, "Y": 1}, ("3.6", "-0.2", "0.5", "-0.2", "0.025"),
           ("0.35", "-0.04", "0.002", "0"), "4500", "22.0"),
    Shape7("X", {"X": 1}, ("2.5", "0", "0", "0", "0"), ("0", "0", "0", "0"), "26000", "13.8"),
    Shape7("Y", {"Y": 1}, ("2.6", "-0.3", "0.3", "-0.1", "0.012"),
           ("-0.05", "0.01", "0", "0"), "30000", "19.4"),
    Shape7("Z2", {"Z": 2}, ("3.5", "-0.1", "0.4", "-0.2", "0.03"),
           ("0.4", "-0.05", "0.003", "0"), "0", "23.0"),
    Shape7("ZY", {"Z": 1, "Y": 1}, ("3.6", "-0.3", "0.6", "-0.3", "0.05"),
           ("0.35", "-0.04", "0.002", "-0.00005"), "10900", "25.3"),
]


@dataclass(frozen=True)
class Shape9:
    """The chosen shape of one synthetic NASA 9-term species (per interval a1, a2, a4..a7)."""

    name: str
    formula: dict[str, int]
    bounds: tuple[str, ...]
    parts: tuple[tuple[str, ...], ...]  # (a1, a2, a3, a4, a5, a6, a7); a3 of the 2nd, 3rd fixed
    hf: str
    s298: str


SHAPES9 = [
    Shape9("N9A", {"X": 2, "Y": 1}, ("200", "1000", "6000", "20000"),
           (("-3.0e4", "150", "3.2", "2.0e-3", "-1.0e-6", "4.0e-10", "-6.0e-14"),
            ("4.0e5", "-900", "0", "6.0e-4", "-1.2e-7", "1.4e-11", "-6.0e-16"),
            ("-2.0e8", "6.0e4", "0", "-1.0e-4", "6.0e-9", "-1.2e-13", "8.0e-19")),
           "-29000", "22.6"),
    Shape9("N9B", {"X": 1, "Y": 1}, ("200", "1000", "6000"),
           (("1.5e4", "-120", "3.9", "-1.5e-3", "3.0e-6", "-2.0e-9", "4.5e-13"),
            ("-6.0e5", "1100", "0", "2.0e-4", "-4.0e-8", "4.0e-12", "-1.5e-16")),
           "4500", "22.0"),
]


def m(x: object) -> mpf:
    """Return x as an mpf (a float or a decimal text, exactly)."""
    return mpf(x)


def poly_h7(a: list[mpf], t: mpf) -> mpf:
    """Return h/R of the NASA 7-term form without a6."""
    return sum(a[k] * t ** (k + 1) / (k + 1) for k in range(5))


def poly_s7(a: list[mpf], t: mpf) -> mpf:
    """Return s/R of the NASA 7-term form without a7."""
    return a[0] * mp.log(t) + sum(a[k] * t**k / k for k in range(1, 5))


def make_nasa7(sh: Shape7) -> dict:
    """Build the coefficients of a synthetic NASA 7-term species (exact, then rounded)."""
    p = [m(v) for v in sh.low]
    q = [m(v) for v in sh.high]
    scale = mpf(1000)
    low = [p[k] / scale**k for k in range(5)]
    cp_mid = sum(p)
    q0 = cp_mid - sum(q)
    high = [q0] + [q[k - 1] / scale**k for k in range(1, 5)]
    low6 = m(sh.hf) - poly_h7(low, T_REF)
    low7 = m(sh.s298) - poly_s7(low, T_REF)
    tm = mpf(1000)
    h_mid = poly_h7(low, tm) + low6
    s_mid = poly_s7(low, tm) + low7
    high6 = h_mid - poly_h7(high, tm)
    high7 = s_mid - poly_s7(high, tm)
    lo = [float(v) for v in [*low, low6, low7]]
    hi = [float(v) for v in [*high, high6, high7]]
    return {"name": sh.name, "kind": "nasa7", "formula": sh.formula,
            "t": [200.0, 1000.0, 6000.0], "coef": [lo, hi]}


def h9_part(a: list[mpf], t: mpf) -> mpf:
    """Return h/R of the NASA 9-term form without b1."""
    return (-a[0] / t + a[1] * mp.log(t) + a[2] * t + a[3] * t**2 / 2 + a[4] * t**3 / 3
            + a[5] * t**4 / 4 + a[6] * t**5 / 5)


def s9_part(a: list[mpf], t: mpf) -> mpf:
    """Return s/R of the NASA 9-term form without b2."""
    return (-a[0] / (2 * t**2) - a[1] / t + a[2] * mp.log(t) + a[3] * t + a[4] * t**2 / 2
            + a[5] * t**3 / 3 + a[6] * t**4 / 4)


def cp9(a: list[mpf], t: mpf) -> mpf:
    """Return cp/R of the NASA 9-term form."""
    return (a[0] / t**2 + a[1] / t + a[2] + a[3] * t + a[4] * t**2 + a[5] * t**3
            + a[6] * t**4)


def make_nasa9(sh: Shape9) -> dict:
    """Build a synthetic NASA 9-term species: a3 of each later interval keeps cp continuous."""
    bounds = [m(v) for v in sh.bounds]
    parts = [[m(v) for v in part] for part in sh.parts]
    for i in range(1, len(parts)):
        tb = bounds[i]
        parts[i][2] = cp9(parts[i - 1], tb) - (cp9(parts[i], tb) - parts[i][2])
    first = parts[0]
    b1 = m(sh.hf) - h9_part(first, T_REF)
    b2 = m(sh.s298) - s9_part(first, T_REF)
    coef = [[*first, b1, b2]]
    for i in range(1, len(parts)):
        tb = bounds[i]
        prev = coef[-1]
        h_b = h9_part(prev[:7], tb) + prev[7]
        s_b = s9_part(prev[:7], tb) + prev[8]
        a = parts[i]
        coef.append([*a, h_b - h9_part(a, tb), s_b - s9_part(a, tb)])
    return {"name": sh.name, "kind": "nasa9", "formula": sh.formula,
            "t": [float(b) for b in bounds], "coef": [[float(v) for v in c] for c in coef]}


def all_species() -> list[dict]:
    """Return every synthetic species (f64 coefficients) with its molar mass."""
    out = [make_nasa7(s) for s in SHAPES7] + [make_nasa9(s) for s in SHAPES9]
    for sp in out:
        sp["molar_mass"] = float(sum(ELEMENT_MASS[e] * k for e, k in sp["formula"].items()))
    return out


# ---- species thermodynamics (route O: the closed forms; route S: quadrature of cp) ----

def interval(sp: dict, t: mpf) -> int:
    """Return the interval index of t: the first interval whose upper bound is at least t."""
    bounds = [m(v) for v in sp["t"]]
    for i in range(len(bounds) - 1):
        if t <= bounds[i + 1]:
            return i
    return len(bounds) - 2


def cp_r(sp: dict, t: mpf) -> mpf:
    """Return cp/R."""
    a = [m(v) for v in sp["coef"][interval(sp, t)]]
    if sp["kind"] == "nasa7":
        return sum(a[k] * t**k for k in range(5))
    return cp9(a, t)


def h_rt(sp: dict, t: mpf) -> mpf:
    """Return h/(R T)."""
    a = [m(v) for v in sp["coef"][interval(sp, t)]]
    if sp["kind"] == "nasa7":
        return (poly_h7(a, t) + a[5]) / t
    return (h9_part(a, t) + a[7]) / t


def s_r(sp: dict, t: mpf) -> mpf:
    """Return s/R at the reference pressure."""
    a = [m(v) for v in sp["coef"][interval(sp, t)]]
    if sp["kind"] == "nasa7":
        return poly_s7(a, t) + a[6]
    return s9_part(a, t) + a[8]


def g_rt(sp: dict, t: mpf) -> mpf:
    """Return g/(R T) = h/(R T) - s/R."""
    return h_rt(sp, t) - s_r(sp, t)


def h_rt_quad(sp: dict, t: mpf) -> mpf:
    """Route S of h/(R T): the anchor value at the interval start plus the integral of cp."""
    i = interval(sp, t)
    t0 = m(sp["t"][i])
    a = [m(v) for v in sp["coef"][i]]
    h0 = (poly_h7(a, t0) + a[5]) if sp["kind"] == "nasa7" else (h9_part(a, t0) + a[7])
    return (h0 + mp.quad(lambda x: cp_in(sp, i, x), [t0, t])) / t


def s_r_quad(sp: dict, t: mpf) -> mpf:
    """Route S of s/R: the anchor value plus the integral of cp/T."""
    i = interval(sp, t)
    t0 = m(sp["t"][i])
    a = [m(v) for v in sp["coef"][i]]
    s0 = (poly_s7(a, t0) + a[6]) if sp["kind"] == "nasa7" else (s9_part(a, t0) + a[8])
    return s0 + mp.quad(lambda x: cp_in(sp, i, x) / x, [t0, t])


def cp_in(sp: dict, i: int, t: mpf) -> mpf:
    """Return cp/R with the coefficients of interval i."""
    a = [m(v) for v in sp["coef"][i]]
    if sp["kind"] == "nasa7":
        return sum(a[k] * t**k for k in range(5))
    return cp9(a, t)


def h_scale(sp: dict, t: mpf) -> mpf:
    """Return the rounding scale of h/(R T): the sum of the absolute terms."""
    a = [m(v) for v in sp["coef"][interval(sp, t)]]
    if sp["kind"] == "nasa7":
        return sum(abs(a[k] * t**k / (k + 1)) for k in range(5)) + abs(a[5] / t)
    terms = [a[0] / t**2, a[1] * mp.log(t) / t, a[2], a[3] * t / 2, a[4] * t**2 / 3,
             a[5] * t**3 / 4, a[6] * t**4 / 5, a[7] / t]
    return sum(abs(v) for v in terms)


def s_scale(sp: dict, t: mpf) -> mpf:
    """Return the rounding scale of s/R."""
    a = [m(v) for v in sp["coef"][interval(sp, t)]]
    if sp["kind"] == "nasa7":
        return abs(a[0] * mp.log(t)) + sum(abs(a[k] * t**k / k) for k in range(1, 5)) + abs(a[6])
    terms = [a[0] / (2 * t**2), a[1] / t, a[2] * mp.log(t), a[3] * t, a[4] * t**2 / 2,
             a[5] * t**3 / 3, a[6] * t**4 / 4, a[8]]
    return sum(abs(v) for v in terms)


def cp_scale(sp: dict, t: mpf) -> mpf:
    """Return the rounding scale of cp/R."""
    a = [m(v) for v in sp["coef"][interval(sp, t)]]
    if sp["kind"] == "nasa7":
        return sum(abs(a[k] * t**k) for k in range(5))
    terms = [a[0] / t**2, a[1] / t, a[2], a[3] * t, a[4] * t**2, a[5] * t**3, a[6] * t**4]
    return sum(abs(v) for v in terms)


# ---- mixtures ----

def mix_cp(sps: list[dict], n: list[mpf], t: mpf) -> mpf:
    """Return the sum of n_j cp_j/R."""
    return mp.fsum(nj * cp_r(sp, t) for sp, nj in zip(sps, n, strict=True))


def mix_h(sps: list[dict], n: list[mpf], t: mpf) -> mpf:
    """Return H/R = T * sum n_j h_j/(R T), in mol K."""
    return t * mp.fsum(nj * h_rt(sp, t) for sp, nj in zip(sps, n, strict=True))


def mix_s(sps: list[dict], n: list[mpf], t: mpf, p_ratio: mpf) -> mpf:
    """Return S/R = sum n_j (s_j/R - ln(n_j / n) - ln p_ratio); a zero n_j adds nothing."""
    total = mp.fsum(n)
    return mp.fsum(nj * (s_r(sp, t) - mp.log(nj / total) - mp.log(p_ratio))
                   for sp, nj in zip(sps, n, strict=True) if nj > 0)


def common_range(sps: list[dict]) -> tuple[mpf, mpf]:
    """Return the temperature range that all species cover."""
    return max(m(sp["t"][0]) for sp in sps), min(m(sp["t"][-1]) for sp in sps)


def bisect(f: object, lo: mpf, hi: mpf, rel: mpf) -> mpf:
    """Return the root of the rising or falling f in [lo, hi] by bisection (route S)."""
    flo = f(lo)
    for _ in range(400):
        mid = (lo + hi) / 2
        fm = f(mid)
        if (fm > 0) == (flo > 0):
            lo, flo = mid, fm
        else:
            hi = mid
        if hi - lo <= rel * abs(hi):
            break
    return (lo + hi) / 2


def secant_root(f: object, lo: mpf, hi: mpf) -> mpf:
    """Return the root of f in [lo, hi]: a short bisection, then mpmath.findroot (route O)."""
    x = bisect(f, lo, hi, mpf("1e-6"))
    return mp.findroot(f, (x * (1 - mpf("1e-7")), x * (1 + mpf("1e-7"))), solver="secant")


# ---- the dense solve ----

def solve_lu(n: int, a: list[float], b: list[float]) -> list[mpf]:
    """Route O of the dense solve: mpmath.lu_solve."""
    mat = mp.matrix(n, n)
    for i in range(n):
        for j in range(n):
            mat[i, j] = m(a[i * n + j])
    return list(mp.lu_solve(mat, mp.matrix([m(v) for v in b])))


def solve_cramer(n: int, a: list[float], b: list[float]) -> list[mpf]:
    """Route S of the dense solve: Cramer's rule with mpmath.det."""
    mat = mp.matrix(n, n)
    for i in range(n):
        for j in range(n):
            mat[i, j] = m(a[i * n + j])
    d = mp.det(mat)
    out = []
    for k in range(n):
        mk = mat.copy()
        for i in range(n):
            mk[i, k] = m(b[i])
        out.append(mp.det(mk) / d)
    return out


# ---- chemical equilibrium of an ideal-gas mixture ----

def formula_matrix(sps: list[dict], elements: list[str]) -> list[list[mpf]]:
    """Return a[i][j]: atoms of element i in species j."""
    return [[mpf(sp["formula"].get(e, 0)) for sp in sps] for e in elements]


class Problem(NamedTuple):
    """The species, the formula matrix a[i][j] and the element amounts b of a mixture."""

    sps: list[dict]
    a: list[list[mpf]]
    b: list[mpf]


class Isentrope(NamedTuple):
    """The entropy s_c and the chamber-to-reference pressure ratio of an expansion."""

    s_c: mpf
    pc_ratio: mpf


def gm_tp(prob: Problem, t: mpf, p_ratio: mpf,
          start: list[mpf] | None = None, tol: mpf | None = None) -> list[mpf]:
    """Route S: the Gordon-McBride iteration in ln n_j at fixed T and p (gas phase only)."""
    sps, a, b = prob
    ne, ns = len(b), len(sps)
    g = [g_rt(sp, t) for sp in sps]
    lnp = mp.log(p_ratio)
    tol = tol or mpf(10) ** (-(mp.mp.dps - 12))
    if start is None:
        ln_n = [mp.log(mpf("0.1") / ns)] * ns
        ln_tot = mp.log(mpf("0.1"))
    else:
        ln_n = [mp.log(v) for v in start]
        ln_tot = mp.log(mp.fsum(start))
    for _ in range(MAX_GM_ITER):
        n = [mp.exp(v) for v in ln_n]
        tot = mp.exp(ln_tot)
        mu = [g[j] + ln_n[j] - ln_tot + lnp for j in range(ns)]
        mat = mp.matrix(ne + 1, ne + 1)
        rhs = mp.matrix(ne + 1, 1)
        for k in range(ne):
            for i in range(ne):
                mat[k, i] = mp.fsum(a[k][j] * a[i][j] * n[j] for j in range(ns))
            mat[k, ne] = mp.fsum(a[k][j] * n[j] for j in range(ns))
            rhs[k] = b[k] - mp.fsum(a[k][j] * n[j] for j in range(ns)) + mp.fsum(
                a[k][j] * n[j] * mu[j] for j in range(ns))
        for i in range(ne):
            mat[ne, i] = mp.fsum(a[i][j] * n[j] for j in range(ns))
        mat[ne, ne] = mp.fsum(n) - tot
        rhs[ne] = tot - mp.fsum(n) + mp.fsum(n[j] * mu[j] for j in range(ns))
        x = mp.lu_solve(mat, rhs)
        dln_tot = x[ne]
        d = [-mu[j] + mp.fsum(a[i][j] * x[i] for i in range(ne)) + dln_tot for j in range(ns)]
        lam = damping(ln_n, ln_tot, d, dln_tot)
        ln_n = [ln_n[j] + lam * d[j] for j in range(ns)]
        ln_tot += lam * dln_tot
        size = max([abs(dln_tot)] + [mp.exp(ln_n[j] - ln_tot) * abs(d[j]) for j in range(ns)])
        if lam == 1 and size < tol:
            return [mp.exp(v) for v in ln_n]
    msg = "Gordon-McBride iteration did not converge"
    raise ArithmeticError(msg)


SIZE_LN = mp.log(mpf("1e-8"))


def damping(ln_n: list[mpf], ln_tot: mpf, d: list[mpf], dln_tot: mpf) -> mpf:
    """Return the step factor of the iteration (the rule of the stub doc)."""
    big = 5 * abs(dln_tot)
    lam2 = mpf(1)
    for j, dj in enumerate(d):
        frac = ln_n[j] - ln_tot
        if frac > SIZE_LN:
            big = max(big, abs(dj))
        elif dj - dln_tot > 0:
            lam2 = min(lam2, abs((-frac - mpf("9.2103404")) / (dj - dln_tot)))
    lam1 = 2 / big if big > 2 else mpf(1)
    return min(mpf(1), lam1, lam2)


def ep_tp(prob: Problem, t: mpf, p_ratio: mpf, start: list[mpf]) -> list[mpf]:
    """Route O: the element-potential equations solved by mpmath.findroot from `start`.

    n_j = n exp(-g_j/RT - ln p_ratio + sum_i a_ij lam_i); unknowns lam_i and ln n.
    """
    sps, a, b = prob
    ne, ns = len(b), len(sps)
    g = [g_rt(sp, t) for sp in sps]
    lnp = mp.log(p_ratio)
    tot0 = mp.fsum(start)

    # lam from a least-squares fit of ln(n_j / n) + g_j + ln p = sum_i a_ij lam_i
    rows = mp.matrix(ns, ne)
    rhs = mp.matrix(ns, 1)
    for j in range(ns):
        for i in range(ne):
            rows[j, i] = a[i][j]
        rhs[j] = mp.log(start[j] / tot0) + g[j] + lnp
    lam0 = mp.qr_solve(rows, rhs)[0]

    def eqs(*v: mpf) -> list[mpf]:
        lam, ln_tot = v[:ne], v[ne]
        n = [mp.exp(ln_tot - g[j] - lnp + mp.fsum(a[i][j] * lam[i] for i in range(ne)))
             for j in range(ns)]
        out = [(mp.fsum(a[i][j] * n[j] for j in range(ns)) - b[i]) / b[i] for i in range(ne)]
        out.append(mp.fsum(n) / mp.exp(ln_tot) - 1)
        return out

    sol = mp.findroot(eqs, [*list(lam0), mp.log(tot0)], tol=mpf(10) ** (-(2 * mp.mp.dps - 20)))
    lam, ln_tot = sol[:ne], sol[ne]
    return [mp.exp(ln_tot - g[j] - lnp + mp.fsum(a[i][j] * lam[i] for i in range(ne)))
            for j in range(ns)]


def eq_tp(prob: Problem, t: mpf, p_ratio: mpf,
          start: list[mpf] | None = None) -> tuple[list[mpf], list[mpf]]:
    """Return (route O, route S) of the equilibrium at fixed T and p."""
    s = gm_tp(prob, t, p_ratio, start)
    o = ep_tp(prob, t, p_ratio, s)
    return o, s


def eq_xp(prob: Problem, target: mpf, p_ratio: mpf,
          prop: str) -> tuple[mpf, list[mpf], mpf, list[mpf]]:
    """Return (T, n) of route O (findroot) and route S (bisection) at fixed H or S and p."""
    sps = prob.sps
    lo, hi = common_range(sps)
    cache: dict = {"n": None}

    def f(t: mpf) -> mpf:
        n = gm_tp(prob, t, p_ratio, cache["n"], tol=mpf(10) ** (-(mp.mp.dps - 12)))
        cache["n"] = n
        v = mix_h(sps, n, t) if prop == "h" else mix_s(sps, n, t, p_ratio)
        return v - target

    t_s = bisect(f, lo, hi, mpf(10) ** (-(mp.mp.dps - 15)))
    n_s = gm_tp(prob, t_s, p_ratio, cache["n"])
    t_o = mp.findroot(f, (t_s * (1 - mpf("1e-9")), t_s * (1 + mpf("1e-9"))), solver="secant")
    n_o = ep_tp(prob, t_o, p_ratio, gm_tp(prob, t_o, p_ratio, n_s))
    return t_o, n_o, t_s, n_s


# ---- rocket relations with a constant ratio of heat capacities ----

def gamma_terms(gamma: mpf) -> tuple[mpf, mpf]:
    """Return (gp, gm) = (gamma + 1, gamma - 1)."""
    return gamma + 1, gamma - 1


def cstar_gamma(gamma: mpf, r_spec: mpf, t_c: mpf) -> mpf:
    """Route O: c* = sqrt(R T) / (sqrt(gamma) (2/(gamma+1))^((gamma+1)/(2(gamma-1))))."""
    gp, gm = gamma_terms(gamma)
    return mp.sqrt(r_spec * t_c) / (mp.sqrt(gamma) * (2 / gp) ** (gp / (2 * gm)))


def cstar_gamma_s(gamma: mpf, r_spec: mpf, t_c: mpf) -> mpf:
    """Route S: c* = p_c / (rho* a*) from the sonic state (unit p_c and rho_c = p_c/(R T_c))."""
    gp, _ = gamma_terms(gamma)
    t_star = t_c * 2 / gp
    p_star = (t_star / t_c) ** (gamma / (gamma - 1))
    rho_star = p_star / (r_spec * t_star)
    return 1 / (rho_star * mp.sqrt(gamma * r_spec * t_star))


def pressure_from_mach(gamma: mpf, mach: mpf) -> mpf:
    """Route O: p/p0 = (1 + (gamma-1)/2 M^2)^(-gamma/(gamma-1))."""
    return (1 + (gamma - 1) / 2 * mach**2) ** (-gamma / (gamma - 1))


def area_from_mach(gamma: mpf, mach: mpf) -> mpf:
    """Route O: A/A* = (1/M) ((2/(gamma+1)) (1 + (gamma-1)/2 M^2))^((gamma+1)/(2(gamma-1)))."""
    gp, gm = gamma_terms(gamma)
    return (2 / gp * (1 + gm / 2 * mach**2)) ** (gp / (2 * gm)) / mach


def area_from_mach_s(gamma: mpf, mach: mpf) -> mpf:
    """Route S: A/A* as the ratio of the mass fluxes rho* a* / (rho u) (unit stagnation)."""

    def flux(mm: mpf) -> mpf:
        tr = 1 / (1 + (gamma - 1) / 2 * mm**2)
        return tr ** (1 / (gamma - 1)) * mm * mp.sqrt(tr)

    return flux(mpf(1)) / flux(mach)


def exhaust_velocity(gamma: mpf, r_spec: mpf, t_c: mpf, pe_pc: mpf) -> mpf:
    """Route O: u_e = sqrt(2 gamma/(gamma-1) R T_c (1 - (pe/pc)^((gamma-1)/gamma)))."""
    return mp.sqrt(2 * gamma / (gamma - 1) * r_spec * t_c
                   * (1 - pe_pc ** ((gamma - 1) / gamma)))


def exhaust_velocity_s(gamma: mpf, r_spec: mpf, t_c: mpf, pe_pc: mpf) -> mpf:
    """Route S: u_e = M_e a_e with the Mach number of the pressure ratio."""
    mach = mp.sqrt(2 / (gamma - 1) * (pe_pc ** (-(gamma - 1) / gamma) - 1))
    t_e = t_c / (1 + (gamma - 1) / 2 * mach**2)
    return mach * mp.sqrt(gamma * r_spec * t_e)


def thrust_coefficient(gamma: mpf, pe_pc: mpf, pa_pc: mpf, eps: mpf) -> mpf:
    """Route O: the ideal thrust coefficient with the pressure term."""
    gp, gm = gamma_terms(gamma)
    mom = mp.sqrt(2 * gamma**2 / gm * (2 / gp) ** (gp / gm)
                  * (1 - pe_pc ** (gm / gamma)))
    return mom + (pe_pc - pa_pc) * eps


def thrust_coefficient_s(gamma: mpf, pe_pc: mpf, pa_pc: mpf, eps: mpf) -> mpf:
    """Route S: Cf = (mdot u_e) / (p_c A_t) + (pe - pa) eps, from c* and u_e (R T_c = 1)."""
    return exhaust_velocity_s(gamma, mpf(1), mpf(1), pe_pc) / cstar_gamma_s(
        gamma, mpf(1), mpf(1)) + (pe_pc - pa_pc) * eps


def mach_from_area(gamma: mpf, eps: mpf, *, supersonic: bool) -> tuple[mpf, mpf]:
    """Return (route O findroot, route S bisection) of the Mach number of an area ratio."""
    if eps == 1:
        return mpf(1), mpf(1)
    lo, hi = (mpf(1), mpf(200)) if supersonic else (mpf(10) ** -30, mpf(1))

    def f(mm: mpf) -> mpf:
        return mp.log(area_from_mach(gamma, mm)) - mp.log(eps)

    s = bisect(f, lo, hi, mpf(10) ** (-(mp.mp.dps - 10)))
    o = mp.findroot(f, (s * (1 - mpf("1e-9")), s * (1 + mpf("1e-9"))), solver="secant")
    return o, s


# ---- rocket expansions (frozen and shifting) ----

def mass_of(sps: list[dict], n: list[mpf]) -> mpf:
    """Return the mass sum n_j M_j in kg."""
    return mp.fsum(nj * m(sp["molar_mass"]) for sp, nj in zip(sps, n, strict=True))


def frozen_gamma(sps: list[dict], n: list[mpf], t: mpf) -> mpf:
    """Return cp / (cp - n R) of a frozen mixture."""
    c = mix_cp(sps, n, t)
    return c / (c - mp.fsum(n))


def frozen_sound(sps: list[dict], n: list[mpf], t: mpf) -> mpf:
    """Return the frozen speed of sound sqrt(gamma n R T / mass) in m/s."""
    return mp.sqrt(frozen_gamma(sps, n, t) * mp.fsum(n) * R_SI * t / mass_of(sps, n))


@dataclass
class State:
    """A point of an isentropic expansion: pressure ratio p/pc, T, H/R and moles."""

    p: mpf
    t: mpf
    h: mpf
    n: list[mpf]


def rocket_outputs(sps: list[dict], chamber: State, throat: State, exit_: State) -> dict:
    """Return the outputs of the rocket expansion from three states (pc = 1)."""
    mass = mass_of(sps, chamber.n)

    def speed(st: State) -> mpf:
        return mp.sqrt(2 * R_SI * (chamber.h - st.h) / mass)

    def flux(st: State) -> mpf:
        return st.p * mass / (mp.fsum(st.n) * R_SI * st.t) * speed(st)

    u_e = speed(exit_)
    cstar = 1 / flux(throat)
    return {"t_chamber": chamber.t, "t_throat": throat.t, "pt_pc": throat.p, "t_exit": exit_.t,
            "velocity_exit": u_e, "area_ratio": flux(throat) / flux(exit_), "cstar": cstar,
            "cf": u_e / cstar,
            "isp_vacuum": u_e + exit_.p / flux(exit_)}


def warm_root(f: object, lo: mpf, hi: mpf, cache: dict) -> mpf:
    """Return the root of f: findroot from the last root in `cache`, else secant_root."""
    t = None
    if "t" in cache:
        try:
            t = mp.findroot(f, (cache["t"] * (1 - mpf("1e-4")), cache["t"]), solver="secant")
        except (TypeError, ValueError, ZeroDivisionError):
            t = None
        if t is not None and (not isinstance(t, mpf) or not lo <= t <= hi):
            t = None
    if t is None:
        t = secant_root(f, lo, hi)
    cache["t"] = t
    return t


def frozen_state(sps: list[dict], n: list[mpf], iso: Isentrope, p: mpf,
                 cache: dict) -> State:
    """Return the frozen state at p/pc on the isentrope s_c (T by findroot)."""
    s_c, pc_ratio = iso
    lo, hi = common_range(sps)

    def f(t: mpf) -> mpf:
        return mix_s(sps, n, t, pc_ratio * p) - s_c

    t = warm_root(f, lo, hi, cache)
    return State(p, t, mix_h(sps, n, t), n)


def golden_max(f: object, lo: mpf, hi: mpf, rel: mpf) -> mpf:
    """Return the maximizer of a unimodal f on [lo, hi] by golden-section search."""
    g = (3 - mp.sqrt(5)) / 2
    x1, x2 = lo + g * (hi - lo), hi - g * (hi - lo)
    f1, f2 = f(x1), f(x2)
    while hi - lo > rel * hi:
        if f1 >= f2:
            hi, x2, f2 = x2, x1, f1
            x1 = lo + g * (hi - lo)
            f1 = f(x1)
        else:
            lo, x1, f1 = x1, x2, f2
            x2 = hi - g * (hi - lo)
            f2 = f(x2)
    return (lo + hi) / 2


def throat(state_at: object, chamber: State, mass: mpf, rel: mpf) -> tuple[State, State]:
    """Return the throat state by route O (findroot of the flux slope) and route S (golden)."""

    def flux(p: mpf) -> mpf:
        st = state_at(p)
        return st.p / (mp.fsum(st.n) * st.t) * mp.sqrt(2 * (chamber.h - st.h) / mass)

    p_s = golden_max(flux, mpf("0.25"), mpf("0.95"), rel)

    def slope(p: mpf) -> mpf:
        return mp.diff(flux, p)

    p_o = mp.findroot(slope, (p_s * (1 - mpf("1e-6")), p_s * (1 + mpf("1e-6"))),
                      solver="secant")
    return state_at(p_o), state_at(p_s)


def rocket_frozen(sps: list[dict], n: list[mpf], t_c: mpf, pc_pe: mpf) -> tuple[dict, dict]:
    """Return route O and route S outputs of the frozen expansion."""
    pc_ratio = mpf(1)
    chamber = State(mpf(1), t_c, mix_h(sps, n, t_c), n)
    s_c = mix_s(sps, n, t_c, pc_ratio)
    mass = mass_of(sps, n)

    cache: dict = {}

    def state_at(p: mpf) -> State:
        return frozen_state(sps, n, Isentrope(s_c, pc_ratio), p, cache)

    th_o, th_s = throat(state_at, chamber, mass, mpf(10) ** (-(mp.mp.dps // 2 - 2)))
    ex = state_at(1 / pc_pe)
    return rocket_outputs(sps, chamber, th_o, ex), rocket_outputs(sps, chamber, th_s, ex)


def shifting_state(prob: Problem, iso: Isentrope, p: mpf, cache: dict) -> State:
    """Return the equilibrium state at p/pc on the isentrope s_c."""
    sps = prob.sps
    s_c, pc_ratio = iso
    lo, hi = common_range(sps)

    def f(t: mpf) -> mpf:
        n = gm_tp(prob, t, pc_ratio * p, cache.get("n"))
        cache["n"] = n
        return mix_s(sps, n, t, pc_ratio * p) - s_c

    t = warm_root(f, lo, hi, cache)
    n = gm_tp(prob, t, pc_ratio * p, cache["n"])
    return State(p, t, mix_h(sps, n, t), n)


def rocket_shifting(prob: Problem, h0: mpf, pc_ratio: mpf, pc_pe: mpf) -> tuple[dict, dict]:
    """Return route O and route S outputs of the shifting-equilibrium expansion."""
    sps = prob.sps
    t_c, n_c, _, _ = eq_xp(prob, h0, pc_ratio, "h")
    chamber = State(mpf(1), t_c, mix_h(sps, n_c, t_c), n_c)
    s_c = mix_s(sps, n_c, t_c, pc_ratio)
    mass = mass_of(sps, n_c)

    cache: dict = {"n": n_c}

    def state_at(p: mpf) -> State:
        return shifting_state(prob, Isentrope(s_c, pc_ratio), p, cache)

    th_o, th_s = throat(state_at, chamber, mass, mpf(10) ** (-(mp.mp.dps // 2 - 2)))
    ex = state_at(1 / pc_pe)
    return rocket_outputs(sps, chamber, th_o, ex), rocket_outputs(sps, chamber, th_s, ex)
