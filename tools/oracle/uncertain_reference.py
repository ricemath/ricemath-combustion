"""Reference derivatives for the uncertain forms (`_propagate`), at 50 digits with mpmath.

The formulas are the closed forms of the functions (perfect gas, Arrhenius, Lindemann, nozzle
flow). They are written here from the mathematics, not from the Rust code. Each derivative is a
numerical derivative of mpmath at 50 digits (`mpmath.diff`); the error is far below 1e-9.

Writes tests/data/uncertain_reference.tsv. Columns: function, point, flag, inputs (comma
separated), output index, value, gradient (comma separated). The test of the crate replays it.
Run: python3 -I tools/oracle/uncertain_reference.py
"""

import pathlib
import sys
from collections.abc import Callable, Iterator
from typing import Any

import mpmath as mp

mp.mp.dps = 50
OUT = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data" / "uncertain_reference.tsv"

Num = Any  # an mpmath number; its stubs make `mp.mpf` a variable, not a type
Outs = list[Any]


def arrhenius(a: Num, b: Num, ea: Num, t: Num) -> Outs:
    """Arrhenius rate a t^b exp(-ea/t)."""
    return [a * t**b * mp.exp(-ea / t)]


def reverse(kf: Num, lkc: Num) -> Outs:
    """Reverse rate constant kf exp(-ln kc)."""
    return [kf * mp.exp(-lkc)]


def lindemann(k0: Num, kinf: Num, m: Num) -> Outs:
    """Lindemann falloff rate."""
    return [kinf * (k0 * m / kinf) / (1 + k0 * m / kinf)]


def cj(g: Num, q: Num) -> Outs:
    """Chapman-Jouguet detonation: Mach, p ratio, density ratio, temperature ratio."""
    h = (g * g - 1) * q / (2 * g)
    mach = mp.sqrt(1 + h) + mp.sqrt(h)
    m2 = mach * mach
    p = (1 + g * m2) / (g + 1)
    rho = (g + 1) * m2 / (1 + g * m2)
    return [mach, p, rho, p / rho]


def reflected(g: Num, m: Num) -> Outs:
    """Reflected shock: Mach, p ratio, density ratio, temperature ratio."""
    b, h, q = 1 / g, (g - 1) / g, 1 / m
    d = (m - 1) / m * (1 + q)
    a = (1 + b) * d / mp.sqrt((2 - h * q * q) * (h + 2 * b * q * q))
    mr = (a + mp.sqrt(a * a + 4)) / 2
    p = 1 + 2 / (1 + b) * (mr * mr - 1)
    r = 1 / mr
    rho = 1 + 2 * b * (1 - r * r) / (h + 2 * b * r * r)
    return [mr, p, rho, p / rho]


def cstar(g: Num, r: Num, t: Num) -> Outs:
    """Characteristic velocity."""
    return [mp.sqrt(r * t) / mp.sqrt(g) * ((g + 1) / 2) ** ((g + 1) / (2 * (g - 1)))]


def thrust(g: Num, pe: Num, pa: Num, ar: Num) -> Outs:
    """Thrust coefficient."""
    t = mp.sqrt(
        2
        * g
        * g
        / (g - 1)
        * (2 / (g + 1)) ** ((g + 1) / (g - 1))
        * (1 - pe ** ((g - 1) / g))
    )
    return [t + (pe - pa) * ar]


def exhaust(g: Num, r: Num, t: Num, pe: Num) -> Outs:
    """Exhaust velocity."""
    return [mp.sqrt(2 * g / (g - 1) * r * t * (1 - pe ** ((g - 1) / g)))]


def area(g: Num, m: Num) -> Outs:
    """Area ratio from Mach."""
    return [(1 / m) * ((2 / (g + 1)) * (1 + (g - 1) / 2 * m * m)) ** ((g + 1) / (2 * (g - 1)))]


def pratio(g: Num, m: Num) -> Outs:
    """Pressure ratio from Mach."""
    return [(1 + (g - 1) / 2 * m * m) ** (-g / (g - 1))]


def mach_area(g: Num, ar: Num, *, sup: bool) -> Outs:
    """Mach number from area ratio on the supersonic or the subsonic branch."""
    # Bisect the branch (subsonic in (1e-6, 1), supersonic in (1, 60)) to a good start, then
    # polish with the secant method at full precision.
    lo, hi = (mp.mpf(1), mp.mpf(60)) if sup else (mp.mpf("1e-6"), mp.mpf(1))
    sign = 1 if sup else -1
    for _ in range(60):
        mid = (lo + hi) / 2
        if sign * (area(g, mid)[0] - ar) > 0:
            hi = mid
        else:
            lo = mid
    return [mp.findroot(lambda m: area(g, m)[0] - ar, (lo + hi) / 2)]


def shock(g: Num, m: Num) -> Outs:
    """Give the normal shock: downstream Mach, p ratio, density ratio, T ratio, total p ratio."""
    p = 1 + 2 * g / (g + 1) * (m * m - 1)
    rho = (g + 1) * m * m / ((g - 1) * m * m + 2)
    m2 = mp.sqrt((1 + (g - 1) / 2 * m * m) / (g * m * m - (g - 1) / 2))
    p0 = (rho**g / p) ** (1 / (g - 1))
    return [m2, p, rho, p / rho, p0]


def shock_ratio(g: Num, p: Num) -> Outs:
    """Shock Mach number from the pressure ratio."""
    return [mp.sqrt(1 + (p - 1) * (g + 1) / (2 * g))]


def mach_supersonic(g: Num, ar: Num) -> Outs:
    """Supersonic branch of the Mach number from area ratio."""
    return mach_area(g, ar, sup=True)


def mach_subsonic(g: Num, ar: Num) -> Outs:
    """Subsonic branch of the Mach number from area ratio."""
    return mach_area(g, ar, sup=False)


def cases() -> Iterator[tuple[str, Callable[..., Outs], str, list[list[float]]]]:
    """Yield (function name, formula, flag, test points)."""
    yield (
        "arrhenius_rate",
        arrhenius,
        "",
        [[1e10, 0.5, 8000, 1000], [3e8, -1.2, 1500, 650]],
    )
    yield "reverse_rate_constant", reverse, "", [[2.0, 1.0], [5e3, -3.5]]
    yield "falloff_rate_lindemann", lindemann, "", [[1e3, 1e9, 40.0], [2e5, 3e6, 0.7]]
    yield "cj_detonation", cj, "", [[1.4, 10.0], [1.25, 3.0]]
    yield "reflected_shock", reflected, "", [[1.4, 2.0], [1.67, 5.5]]
    yield (
        "characteristic_velocity",
        cstar,
        "",
        [[1.2, 300.0, 3500.0], [1.4, 287.0, 2200.0]],
    )
    yield (
        "thrust_coefficient",
        thrust,
        "",
        [[1.2, 0.02, 0.01, 10.0], [1.3, 0.05, 0.0, 30.0]],
    )
    yield (
        "exhaust_velocity",
        exhaust,
        "",
        [[1.2, 300.0, 3500.0, 0.02], [1.4, 287.0, 2200.0, 0.1]],
    )
    yield "area_ratio_from_mach", area, "", [[1.2, 3.0], [1.4, 0.6]]
    yield "pressure_ratio_from_mach", pratio, "", [[1.2, 3.0], [1.4, 0.6]]
    yield "mach_from_area_ratio", mach_supersonic, "supersonic", [[1.2, 5.0], [1.4, 12.0]]
    yield "mach_from_area_ratio", mach_subsonic, "subsonic", [[1.2, 5.0], [1.4, 1.5]]
    yield "normal_shock", shock, "", [[1.4, 2.0], [1.2, 3.5]]
    yield "mach_from_shock_pressure_ratio", shock_ratio, "", [[1.4, 4.0], [1.2, 9.0]]


def main() -> int:
    """Write the reference table."""
    rows = []
    for name, f, flag, points in cases():
        for pi, x in enumerate(points):
            xs = [mp.mpf(v) for v in x]
            outs = f(*xs)
            for k, val in enumerate(outs):
                grad = []
                for i in range(len(xs)):

                    def one(
                        t: Num,
                        i: int = i,
                        k: int = k,
                        xs: list[Num] = xs,
                        f: Callable[..., Outs] = f,
                    ) -> Num:
                        y = xs.copy()
                        y[i] = t
                        return f(*y)[k]

                    grad.append(mp.diff(one, xs[i]))
                rows.append(
                    "\t".join(
                        [
                            name,
                            str(pi),
                            flag or "-",
                            ",".join(repr(v) for v in x),
                            str(k),
                            mp.nstr(val, 30),
                            ",".join(mp.nstr(g, 30) for g in grad),
                        ]
                    )
                )
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(rows) + "\n")
    print(f"wrote {len(rows)} rows to {OUT}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
