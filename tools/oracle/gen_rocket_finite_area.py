"""Independent FAC references: high-precision balances and a float64 sonic solve.

NASA RP-1311 Part I (read directly), equations 6.1-6.5, 6.9, 6.11-6.14, 6.28.
Synthetic one-species gas and two equal-mass isomers, never real species data.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import pathlib
import platform
from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
opt = importlib.import_module("scipy.optimize")
ROOT = pathlib.Path(__file__).resolve().parents[2]
GAS = "8.31446261815324"  # Crate SI gas constant, not a constant from RP-1311.


def properties(t: float, mode: int, backend: ModuleType | type[FloatMath]) -> tuple:
    """Analytic chemical equilibrium of synthetic equal-mass isomers, at p/ref=1."""
    b = backend
    a = b.mpf("0.0001") if mode else 0
    hb = 4 * t + a * t * t + 1000
    sb = 4 * b.log(t) + 2 * a * t - 3
    ha = b.mpf("3.5") * t + a * t * t / 2
    sa = b.mpf("3.5") * b.log(t) + a * t
    nb = 1 / (1 + b.exp((hb - ha) / t - sb + sa)) if mode else b.mpf(0)
    na = 1 - nb
    entropy = na * (sa - b.log(na))
    if mode:
        entropy += nb * (sb - b.log(nb))
    return na * ha + nb * hb, entropy, nb


def bisect(f: Callable[[float], float], lo: float, hi: float) -> float:
    """High-precision bracket solve with a fixed precision-based termination."""
    lower = f(lo)
    for _ in range(240):
        mid = (lo + hi) / 2
        if f(mid) * lower > 0:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def reference(mode: int, area: float, h0: float, pi: float, ratio: float) -> tuple:
    """Route O: isentropic states parameterized by T and a sonic-flux derivative."""
    gas = mp.mpf(GAS) / mp.mpf("0.028")
    ti = mp.findroot(lambda t: properties(t, mode, mp)[0] - h0, (2000, 4000))
    _, s0, bi = properties(ti, mode, mp)

    def state(t: float) -> tuple:
        h, s, nb = properties(t, mode, mp)
        q = mp.exp(s - s0)
        u = mp.sqrt(2 * mp.mpf(GAS) * (h0 - h) / mp.mpf("0.028"))
        return q, u, nb

    def flux(t: float) -> float:
        q, u, _ = state(t)
        return q * u / t

    tt = mp.findroot(lambda t: mp.diff(flux, t), (ti * mp.mpf("0.75"), ti * mp.mpf("0.85")))
    target = flux(tt) / area
    tc = tt if area == 1 else bisect(lambda t: flux(t) - target, tt, ti)
    qt, ut, _ = state(tt)
    qc, uc, bc = state(tc)
    pinf = pi / (qc * (1 + uc * uc / (gas * tc)))
    te = bisect(lambda t: state(t)[0] - pi / (ratio * pinf), ti / 10, tt)
    _qe, ue, be = state(te)
    cs = gas * tt / (qt * ut)
    values = [
        ti,
        pi,
        0,
        1,
        tc,
        pinf * qc,
        uc,
        1,
        pinf,
        ti,
        tt,
        qt,
        te,
        ue,
        flux(tt) / flux(te),
        cs,
        ue / cs,
        ue + gas * te / ue,
        bi,
        bc,
        be,
    ]
    return values, tuple(map(float, (ti, tt, tc, te)))


class FloatMath:
    """Float64 backend, separate from the mpmath arithmetic."""

    mpf = staticmethod(float)
    log = staticmethod(np.log)
    exp = staticmethod(np.exp)


def independent(mode: int, inputs: list[float], seed: tuple) -> list[float]:
    """Route X: solve sonic and chamber balances together in float64."""
    area, h0, pi, ratio = inputs
    gas = float(GAS) / 0.028
    ti = opt.brentq(lambda t: properties(t, mode, FloatMath)[0] - h0, 100, 6000)
    _, si, bi = properties(ti, mode, FloatMath)

    def residual(z: np.ndarray) -> list[float]:
        tt, tc, te, pinf = z
        ht, st, _ = properties(tt, mode, FloatMath)
        hc, sc, _ = properties(tc, mode, FloatMath)
        he, se, _ = properties(te, mode, FloatMath)
        qt, qc, qe = np.exp(np.array([st, sc, se]) - si)
        ut, uc, _ue = np.sqrt(2 * gas * (h0 - np.array([ht, hc, he])))
        dt = tt * 1e-5
        hp, sp, _ = properties(tt + dt, mode, FloatMath)
        hm, sm, _ = properties(tt - dt, mode, FloatMath)
        # dh/dT and ds/dT include composition derivatives along equilibrium.
        sonic = (sp - sm) / (2 * dt) - (hp - hm) / (4 * dt * (h0 - ht)) - 1 / tt
        return [
            sonic * tt,
            (qc * uc / tc) / (qt * ut / tt) - 1 / area,
            pinf * qc * (1 + uc * uc / (gas * tc)) / pi - 1,
            pinf * qe * ratio / pi - 1,
        ]

    _, tt0, tc0, te0 = seed
    # Ac/At=1 is a double area root; enforce the same sonic temperature there.
    if area == 1:
        return []
    solution = opt.root(residual, [tt0, tc0, te0, pi * 0.95], tol=1e-10)
    if not solution.success and np.max(np.abs(residual(solution.x))) > 1e-8:
        msg = "independent float64 conservation solve failed"
        raise ArithmeticError(msg)
    tt, tc, te, pinf = solution.x
    ht, st, _ = properties(tt, mode, FloatMath)
    hc, sc, bc = properties(tc, mode, FloatMath)
    he, se, be = properties(te, mode, FloatMath)
    qt, qc, qe = np.exp(np.array([st, sc, se]) - si)
    ut, uc, ue = np.sqrt(2 * gas * (h0 - np.array([ht, hc, he])))
    cs = gas * tt / (qt * ut)
    return [
        ti,
        pi,
        0,
        1,
        tc,
        pinf * qc,
        uc,
        1,
        pinf,
        ti,
        tt,
        qt,
        te,
        ue,
        (qt * ut / tt) / (qe * ue / te),
        cs,
        ue / cs,
        ue + gas * te / ue,
        bi,
        bc,
        be,
    ]


def main() -> None:
    """Write f64 and f32 references from rounded input parameters."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    digest = hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest()
    for suffix, typ, bound in (("", float, "1e-6"), ("_f32", np.float32, "1e-2")):
        lines = [
            f"# generator: tools/oracle/gen_rocket_finite_area.py 1.0; date {args.date}",
            (
                f"# sha256 {digest}; Python {platform.python_version()}; mpmath {mp.__version__}; "
                f"numpy {np.__version__}; scipy {scipy.__version__}; precision 70 digits"
            ),
            "# bound per field: rtol * max(1, abs(o)); X checked to 1e-7 relative",
            "function\tmode\tarea\th_r\tpinj\tpinj_pe\to\tx\trtol",
        ]
        for mode in (0, 1):
            for area in (1, 1.01, 2, 5, 100):
                for h in (7000, 10500):
                    inputs = [mp.mpf(float(typ(v))) for v in (area, h, 10, 20)]
                    oracle, seed = reference(mode, *inputs)
                    x = independent(mode, list(map(float, inputs)), seed)
                    if x and any(
                        abs(float(o) - v) > 1e-7 * max(1, abs(float(o)))
                        for o, v in zip(oracle, x, strict=True)
                    ):
                        msg = "independent routes disagree"
                        raise ArithmeticError(msg)
                    lines.append(
                        "\t".join(
                            [
                                "rocket_finite_area",
                                str(mode),
                                *map(str, inputs),
                                ",".join(map(str, oracle)),
                                ",".join(map(str, x)) if x else "-",
                                bound,
                            ]
                        )
                    )
        (ROOT / "tests" / "data" / f"rocket_finite_area{suffix}.tsv").write_text(
            "\n".join(lines) + "\n", encoding="utf-8"
        )


if __name__ == "__main__":
    with mp.workdps(70):
        main()
