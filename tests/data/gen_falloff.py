"""Write tests/data/falloff.tsv with mpmath at 40 digits: python3 -I tests/data/gen_falloff.py.

The formulas are written from the mathematics. This script shares no code with the crate.
"""

from __future__ import annotations

import pathlib
from typing import TYPE_CHECKING

import mpmath
import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence
    from types import ModuleType

# method, k0, kinf, m, t, parameters (Troe: a t3 t1 [t2]; SRI: a b c d e; "-": none)
CASES = """
lindemann 1.5e3 2.0e6 40 1000 -
lindemann 3.0e8 5.0e4 12 700 -
lindemann 2.0 4.0 2.0 300 -
troe 1.5e3 2.0e6 40 1000 0.6,100,2000,5000
troe 3.0e8 5.0e4 12 700 0.7,200,1500
troe 1.0e2 7.0e7 3 1800 0.45,150,900,3500
troe 2.0e5 1.0e5 0.5 2500 0.9,300,3000
sri 1.5e3 2.0e6 40 1000 0.54,201,1024,1,0
sri 3.0e8 5.0e4 12 700 1.1,700,1500,0.8,0.1
sri 1.0e2 7.0e7 3 1800 0.3,-150,900,1.2,-0.05
"""


def rate(
    lib: ModuleType, num: Callable, method: str, fields: Sequence[str], out: Callable
) -> str:
    """Return `out` of the rate constant, computed with `lib` functions and `num`."""
    k0, kinf, m, t = (num(v) for v in fields[:4])
    p = [num(v) for v in fields[4].split(",") if v != "-"]
    pr = k0 * m / kinf
    f = num(1)
    if method == "troe":
        fc = (1 - p[0]) * lib.exp(-t / p[1]) + p[0] * lib.exp(-t / p[2])
        if len(p) > 3:
            fc += lib.exp(-p[3] / t)
        lf = lib.log10(fc)
        u = lib.log10(pr) - num("0.4") - num("0.67") * lf
        n = num("0.75") - num("1.27") * lf
        f = num(10) ** (lf / (1 + (u / (n - num("0.14") * u)) ** 2))
    elif method == "sri":
        a, b, c, d, e = p
        x = 1 / (1 + lib.log10(pr) ** 2)
        f = d * (a * lib.exp(-b / t) + lib.exp(-t / c)) ** x * t**e
    return out(kinf * pr / (1 + pr) * f)


def main() -> None:
    """Write the reference table: mpmath (`k`) and numpy float64 (`k_x`)."""
    lines = [
        "# gen_falloff.py, mpmath 40 digits (k), numpy float64 (k_x)",
        "name\tk0\tkinf\tm\tt\tparams\tk\tk_x",
    ]
    for case in CASES.split("\n")[1:-1]:
        method, *fields = case.split()
        with mpmath.workdps(40):
            k = rate(mpmath, mpmath.mpf, method, fields, lambda v: mpmath.nstr(v, 25))
        k_x = rate(np, np.float64, method, fields, lambda v: repr(float(v)))
        lines.append("\t".join([f"falloff_rate_{method}", *fields, k, k_x]))
    out = pathlib.Path(__file__).with_name("falloff.tsv")
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
