"""Generate normal-shock references independently of the Rust implementation."""

from __future__ import annotations

import argparse
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy
from scipy.optimize import fsolve

def shock(g: object, m: object) -> tuple:
    """Route O: perfect-gas jump relations at 40 decimal digits."""
    gm, gp, d = g - 1, g + 1, (m - 1) * (m + 1)
    p, r = 1 + 2 * g / gp * d, 1 + 2 * d / (gp + gm * d)
    return (mp.sqrt((1 + gm / gp * d) / p), p, r, p / r,
            mp.exp((g * mp.log(r) - mp.log(p)) / gm))

def independent(g: float, m: float) -> list[float]:
    """Route X: solve conservation for velocity, pressure and density."""
    u1, cp = m * np.sqrt(g), g / (g - 1)
    energy, momentum = cp + u1 * u1 / 2, 1 + u1 * u1

    def residual(state: np.ndarray) -> list[float]:
        u, p, rho = state
        return [(rho * u - u1) / u1, (p + rho * u * u - momentum) / momentum,
                (cp * p / rho + u * u / 2 - energy) / energy]

    # The compressed branch has u2/u1 below the sonic value; avoid the trivial root.
    compression = (g + 1) / (g - 1 + 2 / (m * m))
    u, p, rho = fsolve(residual, [u1 / compression, momentum * 0.9, compression],
                       xtol=1e-11)
    downstream = u / np.sqrt(g * p / rho)
    stagnation = p * np.exp(g / (g - 1) * (
        np.log1p((g - 1) * downstream**2 / 2) - np.log1p((g - 1) * m**2 / 2)))
    return [downstream, p, rho, p / rho, stagnation]

def main() -> None:
    """Write rounded-input O, condition scales, X and invalid-input rows."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    mp.mp.dps = 40
    folder = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    for typ, suffix in ((np.float64, ""), (np.float32, "_f32")):
        rows = []
        for gamma in (1.05, 1.2, 1.4, 5 / 3):
            g = mp.mpf(float(typ(gamma)))
            for mach in (1, 1 + 2**-20, 1.01, 1.1, 2, 5, 20, 1000):
                m = mp.mpf(float(typ(mach)))
                oracle = shock(g, m)
                if any(0 < abs(o) < np.finfo(typ).tiny for o in oracle):
                    continue
                scales = [abs(o) + abs(g * mp.diff(lambda v, m=m, i=i: shock(v, m)[i], g))
                          + abs(m * mp.diff(lambda v, g=g, i=i: shock(g, v)[i], m))
                          for i, o in enumerate(oracle)]
                x = independent(float(g), float(m))
                kept = [str(v) if abs(mp.mpf(v) - o) <= abs(o) * mp.mpf("1e-9")
                        else "-" for v, o in zip(x, oracle, strict=True)]
                rows.append(["normal_shock", str(g), str(m), "-", pack(oracle),
                             pack(scales), ",".join(kept)])
            p = mp.mpf(float(typ(shock(g, mp.mpf(2))[1])))
            def inverse(v: object, g: object = g) -> object:
                return mp.sqrt(1 + (v - 1) * (g + 1) / (2 * g))
            o = inverse(p)
            scale = abs(o) + abs(p * mp.diff(inverse, p)) + abs(g * mp.diff(
                lambda v, p=p: mp.sqrt(1 + (p - 1) * (v + 1) / (2 * v)), g))
            x = fsolve(lambda v, g=g, p=p: independent(float(g), v[0])[1] - float(p),
                       [2.0], xtol=1e-11, full_output=True)[0][0]
            rows.append(["mach_from_shock_pressure_ratio", str(g), str(p), "-",
                         str(o), str(scale), str(x) if abs(x - float(o)) <= 1e-9 * o else "-"])
        for function, name in (("normal_shock", "mach"),
                               ("mach_from_shock_pressure_ratio", "p2_p1")):
            rows.extend([[function, bad, "nan", "gamma", "-", "-", "-"]
                         for bad in ("nan", "1")])
            rows.extend([[function, "1.4", bad, name, "-", "-", "-"]
                         for bad in ("nan", "inf", "-inf", "0.5")])
        header = [("# generator: tools/oracle/gen_normalshock.py 1.0; "
                   f"python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
                  f"date {date}; precision 40 decimal digits; type {typ.__name__}"),
                  "# Bound: 32 eps scale; scale = |o| + |gamma do/dgamma| + |input do/dinput|.",
                  "# O: jumps; X: conservation fsolve, drop beyond 1e-9 relative; omit nonnormal O.",
                  "function\tgamma\tinput\terror\toracle\tscale\tx"]
        (folder / f"normalshock{suffix}.tsv").write_text(
            "\n".join(header + ["\t".join(row) for row in rows]) + "\n", encoding="utf-8")

def pack(values: object) -> str:
    """Serialize vector columns without rounding reference precision."""
    return ",".join(str(v) for v in values)

if __name__ == "__main__":
    main()
