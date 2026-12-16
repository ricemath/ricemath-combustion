"""Write tests/data/falloff.tsv with mpmath at 40 digits: python3 -I tests/data/gen_falloff.py.

The formulas are written from the mathematics. This script shares no code with the crate.
"""

from __future__ import annotations

import pathlib

import numpy as np

from mpmath import exp, log10, mp, mpf, nstr

mp.dps = 40

# name, k0, kinf, m, t, parameters (Troe: a t3 t1 [t2]; SRI: a b c d e)
CASES = [
    ("falloff_rate_lindemann", "1.5e3", "2.0e6", "40", "1000", []),
    ("falloff_rate_lindemann", "3.0e8", "5.0e4", "12", "700", []),
    ("falloff_rate_lindemann", "2.0", "4.0", "2.0", "300", []),
    (
        "falloff_rate_troe",
        "1.5e3",
        "2.0e6",
        "40",
        "1000",
        ["0.6", "100", "2000", "5000"],
    ),
    ("falloff_rate_troe", "3.0e8", "5.0e4", "12", "700", ["0.7", "200", "1500"]),
    (
        "falloff_rate_troe",
        "1.0e2",
        "7.0e7",
        "3",
        "1800",
        ["0.45", "150", "900", "3500"],
    ),
    ("falloff_rate_troe", "2.0e5", "1.0e5", "0.5", "2500", ["0.9", "300", "3000"]),
    (
        "falloff_rate_sri",
        "1.5e3",
        "2.0e6",
        "40",
        "1000",
        ["0.54", "201", "1024", "1", "0"],
    ),
    (
        "falloff_rate_sri",
        "3.0e8",
        "5.0e4",
        "12",
        "700",
        ["1.1", "700", "1500", "0.8", "0.1"],
    ),
    (
        "falloff_rate_sri",
        "1.0e2",
        "7.0e7",
        "3",
        "1800",
        ["0.3", "-150", "900", "1.2", "-0.05"],
    ),
]


def rate(name: str, state: list[mpf], p: list[mpf]) -> mpf:
    """Return the falloff rate constant of one method at the state `k0, kinf, m, t`."""
    k0, kinf, m, t = state
    pr = k0 * m / kinf
    f = mpf(1)
    if name == "falloff_rate_troe":
        fc = (1 - p[0]) * exp(-t / p[1]) + p[0] * exp(-t / p[2])
        if len(p) > 3:
            fc += exp(-p[3] / t)
        lf = log10(fc)
        c = mpf("-0.4") - mpf("0.67") * lf
        n = mpf("0.75") - mpf("1.27") * lf
        u = log10(pr) + c
        f = mpf(10) ** (lf / (1 + (u / (n - mpf("0.14") * u)) ** 2))
    elif name == "falloff_rate_sri":
        a, b, c, d, e = p
        x = 1 / (1 + log10(pr) ** 2)
        f = d * (a * exp(-b / t) + exp(-t / c)) ** x * t**e
    return kinf * pr / (1 + pr) * f


def rate_float64(name: str, state: list[float], p: list[float]) -> float:
    """Return the same rate constant with numpy in float64 (route X)."""
    k0, kinf, m, t = state
    pr = np.float64(k0) * m / kinf
    f = np.float64(1.0)
    if name == "falloff_rate_troe":
        fc = (1 - p[0]) * np.exp(-t / p[1]) + p[0] * np.exp(-t / p[2])
        if len(p) > 3:
            fc += np.exp(-p[3] / t)
        lf = np.log10(fc)
        u = np.log10(pr) - 0.4 - 0.67 * lf
        f = 10.0 ** (lf / (1 + np.square(u / (0.75 - 1.27 * lf - 0.14 * u))))
    elif name == "falloff_rate_sri":
        a, b, c, d, e = p
        base = a * np.exp(-b / t) + np.exp(-t / c)
        f = d * np.power(base, 1 / (1 + np.square(np.log10(pr)))) * np.power(t, e)
    return float(kinf * pr / (1 + pr) * f)


def main() -> None:
    """Write the reference table."""
    lines = [
        "# gen_falloff.py, mpmath 40 digits (k), numpy float64 (k_x)",
        "name\tk0\tkinf\tm\tt\tparams\tk\tk_x",
    ]
    for name, k0, kinf, m, t, p in CASES:
        value = rate(name, [mpf(v) for v in (k0, kinf, m, t)], [mpf(v) for v in p])
        other = rate_float64(
            name, [float(v) for v in (k0, kinf, m, t)], [float(v) for v in p]
        )
        lines.append(
            "\t".join(
                [name, k0, kinf, m, t, ",".join(p) or "-", nstr(value, 25), repr(other)]
            )
        )
    out = pathlib.Path(__file__).with_name("falloff.tsv")
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
