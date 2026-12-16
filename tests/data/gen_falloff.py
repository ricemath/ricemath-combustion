"""Write tests/data/falloff.tsv with mpmath at 40 digits: python3 -I tests/data/gen_falloff.py.

The formulas are written from the mathematics. This script shares no code with the crate.
"""

from __future__ import annotations

import pathlib

from mpmath import exp, log10, mp, mpf, nstr

mp.dps = 40

# name, k0, kinf, m, t, parameters (Troe: a t3 t1 [t2]; SRI: a b c d e)
CASES = [
    ("lindemann", "1.5e3", "2.0e6", "40", "1000", []),
    ("lindemann", "3.0e8", "5.0e4", "12", "700", []),
    ("lindemann", "2.0", "4.0", "2.0", "300", []),
    ("troe", "1.5e3", "2.0e6", "40", "1000", ["0.6", "100", "2000", "5000"]),
    ("troe", "3.0e8", "5.0e4", "12", "700", ["0.7", "200", "1500"]),
    ("troe", "1.0e2", "7.0e7", "3", "1800", ["0.45", "150", "900", "3500"]),
    ("troe", "2.0e5", "1.0e5", "0.5", "2500", ["0.9", "300", "3000"]),
    ("sri", "1.5e3", "2.0e6", "40", "1000", ["0.54", "201", "1024", "1", "0"]),
    ("sri", "3.0e8", "5.0e4", "12", "700", ["1.1", "700", "1500", "0.8", "0.1"]),
    ("sri", "1.0e2", "7.0e7", "3", "1800", ["0.3", "-150", "900", "1.2", "-0.05"]),
]


def rate(name: str, state: list[mpf], p: list[mpf]) -> mpf:
    """Return the falloff rate constant of one method at the state `k0, kinf, m, t`."""
    k0, kinf, m, t = state
    pr = k0 * m / kinf
    f = mpf(1)
    if name == "troe":
        fc = (1 - p[0]) * exp(-t / p[1]) + p[0] * exp(-t / p[2])
        if len(p) > 3:
            fc += exp(-p[3] / t)
        lf = log10(fc)
        c = mpf("-0.4") - mpf("0.67") * lf
        n = mpf("0.75") - mpf("1.27") * lf
        u = log10(pr) + c
        f = mpf(10) ** (lf / (1 + (u / (n - mpf("0.14") * u)) ** 2))
    elif name == "sri":
        a, b, c, d, e = p
        x = 1 / (1 + log10(pr) ** 2)
        f = d * (a * exp(-b / t) + exp(-t / c)) ** x * t**e
    return kinf * pr / (1 + pr) * f


def main() -> None:
    """Write the reference table."""
    lines = ["# gen_falloff.py, mpmath, 40 digits", "name\tk0\tkinf\tm\tt\tparams\tk"]
    for name, k0, kinf, m, t, p in CASES:
        value = rate(name, [mpf(v) for v in (k0, kinf, m, t)], [mpf(v) for v in p])
        lines.append(
            "\t".join([name, k0, kinf, m, t, ",".join(p) or "-", nstr(value, 25)])
        )
    out = pathlib.Path(__file__).with_name("falloff.tsv")
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
