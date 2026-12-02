"""Generate one-gamma Chapman-Jouguet references; never calls the Rust crate."""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import sys
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from gen_fixtures import Out

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
g = importlib.import_module("gen_fixtures")
mp = g.mp
optimize = g.optimize
NAMES = ("m", "p", "rho", "t")
GAMMAS = (1.1, 1.2, 1.4)
HEATS = (0.0, 1e-8, 1.0, 10.0, 30.0, 100.0)


def oracle(gamma: object, q: object) -> list:
    """The stated closed form in mpmath: M = sqrt(1 + h) + sqrt(h), h = (g^2 - 1) q / (2 g)."""
    h = (gamma * gamma - 1) * q / (2 * gamma)
    m2 = (mp.sqrt(1 + h) + mp.sqrt(h)) ** 2
    d = 1 + gamma * m2
    return [mp.sqrt(m2), d / (gamma + 1), (gamma + 1) * m2 / d,
            d * d / ((gamma + 1) ** 2 * m2)]


def solve_x(gamma: float, q: float, guess: list[float]) -> list[float] | None:
    """Route X: fsolve of the conservation equations with M2 = 1 (p1 = rho1 = 1, a1^2 = gamma)."""
    def eqs(v: list[float]) -> list[float]:
        mach, p, rho = v
        u1 = mach * math.sqrt(gamma)
        u2 = u1 / rho
        return [p - 1 - u1 * u1 * (1 - 1 / rho),
                gamma / (gamma - 1) + u1 * u1 / 2 + q - gamma / (gamma - 1) * p / rho - u2 * u2 / 2,
                u2 * u2 - gamma * p / rho]
    sol, _, ier, _ = optimize.fsolve(eqs, [guess[0] * 1.01, guess[1] * 1.01, guess[2] * 0.99],
                                     full_output=True, xtol=1e-12)
    if ier != 1 and max(abs(v) for v in eqs(list(sol))) > 1e-10:
        return None
    return [sol[0], sol[1], sol[2], sol[1] / sol[2]]


def min_wave_speed(gamma: float, q: float) -> float:
    """Minimum wave Mach number over the Hugoniot (the Rayleigh line touches it there)."""
    top = (gamma + 1) / (gamma - 1)

    def mach_of(r: float) -> float:
        half = (1 + 1 / r) / 2
        p = (q + gamma / (gamma - 1) - half) / (gamma / ((gamma - 1) * r) - half)
        return math.sqrt((p - 1) / (1 - 1 / r) / gamma)
    res = optimize.minimize_scalar(mach_of, bounds=(1 + 1e-4, top * 0.999), method="bounded",
                                   options={"xatol": 1e-12})
    return float(res.fun)


def rows(typ: str) -> Out:
    """Compute the O rows, the X check and the bounds."""
    out = g.Out(typ)
    for gam in GAMMAS:
        for heat in HEATS:
            gv, qv = g.rnd(gam, typ), g.rnd(heat, typ)
            o = oracle(mp.mpf(gv), mp.mpf(qv))
            x = solve_x(gv, qv, [float(v) for v in o[:3]])
            tag = f"gamma={g.fmt(gv)};q_rt={g.fmt(qv)}"
            if qv >= 1.0:
                wall = min_wave_speed(gv, qv)
                if abs(wall - float(o[0])) > 1e-6 * float(o[0]):
                    msg = f"Rayleigh line does not touch the Hugoniot: {tag}: {wall}"
                    raise ArithmeticError(msg)
            for i, name in enumerate(NAMES):
                xi = x[i] if x is not None and abs(x[i] - float(o[i])) <= 1e-8 * abs(o[i]) \
                    else None
                out.value("cj_detonation", f"g{gam}_q{heat}", tag, name, o[i], abs(o[i]), 32,
                          x=xi)
    for case, inputs, err in (("gamma_one", "gamma=1.0;q_rt=1.0", "InvalidInput:gamma"),
                              ("gamma_nan", "gamma=nan;q_rt=1.0", "InvalidInput:gamma"),
                              ("q_neg", "gamma=1.4;q_rt=-1.0", "InvalidInput:q_rt"),
                              ("q_inf", "gamma=1.4;q_rt=inf", "InvalidInput:q_rt")):
        out.error("cj_detonation", case, "-", inputs, err)
    return out


def main() -> None:
    """Write both files with version, precision and bound metadata."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    folder = g.ROOT / "tests" / "data"
    folder.mkdir(exist_ok=True)
    for typ, suffix in (("f64", ""), ("f32", "_f32")):
        with mp.workdps(g.DPS):
            out = rows(typ)
        header = [(f"# generator: tools/oracle/gen_cjdetonation.py 1.0; "
                   f"python {g.platform.python_version()}; mpmath {mp.__version__}; "
                   f"numpy {g.np.__version__}; scipy {g.scipy.__version__}; "
                   f"date {args.date}; precision 40 decimal digits; type {typ}"),
                  "# Inputs rounded to the file type; index m, p, rho, t = M_cj, p2/p1, rho2/rho1, T2/T1.",
                  "# Bound: |y-o| <= k * eps * scale; scale = |o|.",
                  "# O: mpmath closed form; X: float64 fsolve of the conservation laws with M2 = 1,"
                  " dropped when farther than 1e-8; Rayleigh line touch checked by minimum wave speed.",
                  "\t".join(g.COLUMNS)]
        (folder / f"cjdetonation{suffix}.tsv").write_text(
            "\n".join(header + ["\t".join(row) for row in out.rows]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
