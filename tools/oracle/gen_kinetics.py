"""Generate independent Arrhenius and mass-action fixtures (mpmath O, numpy X)."""

from __future__ import annotations

import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
COLS = "function\tcase\tinputs\terror\to\tunit\tscale\tk\tx"


def write_tables(date: str, rows: list[tuple]) -> None:
    """Write type-specific fixture tables."""
    for suffix, typ in (("", "f64"), ("_f32", "f32")):
        _write_table(date, rows, suffix, typ)


def _write_table(date: str, rows: list[tuple], suffix: str, typ: str) -> None:
    """Write one fixture table."""
    head = (
        f"# generator: tools/oracle/gen_kinetics.py 1.0; date {date}; type {typ}\n"
        f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
        f"numpy {np.__version__}; precision 40 digits; "
        "bound 32 eps times condition scale\n" + COLS + "\n"
    )
    lines = []
    for fn, case, inputs, err, oracle, unit, condition, factor, independent in rows:
        if typ == "f32" and err == "-":
            oracle_out = float(np.float32(oracle))
            condition_out = float(np.float32(condition))
            independent_out = float(np.float32(independent))
        else:
            oracle_out, condition_out, independent_out = oracle, condition, independent
        lines.append(
            "\t".join(
                map(
                    str,
                    (
                        fn,
                        case,
                        inputs,
                        err,
                        oracle_out,
                        unit,
                        condition_out,
                        factor,
                        independent_out,
                    ),
                )
            )
        )
    (ROOT / "tests" / "data" / f"kinetics{suffix}.tsv").write_text(
        head + "\n".join(lines) + "\n", encoding="utf-8"
    )


def main() -> None:
    """Write f64 and f32 independent fixture tables."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rows = []
    with mp.workdps(40):
        for i, t in enumerate(
            (
                300.0,
                500.0,
                800.0,
                1000.0,
                1500.0,
                2000.0,
                3500.0,
                5000.0,
                6000.0,
                7000.0,
            )
        ):
            for b in (-2.0, -1.0, 0.0, 1.0, 2.0, 3.0):
                a, ea = 2.5, 7000.0
                o = mp.mpf(a) * mp.mpf(t) ** b * mp.exp(-mp.mpf(ea) / t)
                x = a * t**b * math.exp(-ea / t)
                rows.append(
                    (
                        "arrhenius_rate",
                        f"a{i}{b}",
                        f"a={a};b={b};ea_r={ea};t={t}",
                        "-",
                        float(o),
                        "eps",
                        abs(float(o)),
                        32,
                        x,
                    )
                )
        for i, ln in enumerate((-5.0, -1.0, 0.0, 2.0, 5.0)):
            kf = 2.0
            o = mp.mpf(kf) * mp.exp(-mp.mpf(ln))
            x = kf * math.exp(-ln)
            rows.append(
                (
                    "reverse_rate_constant",
                    f"r{i}",
                    f"kf={kf};ln_kc={ln}",
                    "-",
                    float(o),
                    "eps",
                    abs(float(o)),
                    32,
                    x,
                )
            )
        for i, (nu, conc) in enumerate(
            (
                ([-1.0, 1.0], [1.0, 0.5]),
                ([-2.0, 1.0], [0.0, 1.0]),
                ([1.0, -1.0], [0.4, 0.7]),
                ([-1.0, 2.0], [2.0, 0.5]),
            )
        ):
            kf, kr = 2.0, 0.7
            fo = mp.mpf(kf)
            ro = mp.mpf(kr)
            fx = kf
            rx = kr
            for c, v in zip(conc, nu, strict=True):
                if v < 0:
                    fo *= mp.mpf(c) ** (-v)
                    fx *= c ** (-v)
                if v > 0:
                    ro *= mp.mpf(c) ** v
                    rx *= c**v
            o = fo - ro
            x = fx - rx
            scale = float(abs(fo) + abs(ro))
            rows.append(
                (
                    "rate_of_progress",
                    f"q{i}",
                    (
                        f"kf={kf};kr={kr};conc={','.join(map(str, conc))};"
                        f"nu={','.join(map(str, nu))}"
                    ),
                    "-",
                    float(o),
                    "eps",
                    scale,
                    32,
                    x,
                )
            )
        rows.extend(
            [
                (
                    "arrhenius_rate",
                    "bad_a",
                    "a=0;b=1;ea_r=1;t=300",
                    "InvalidInput:a",
                    math.nan,
                    "-",
                    math.nan,
                    math.nan,
                    "-",
                ),
                (
                    "reverse_rate_constant",
                    "bad_ln",
                    "kf=1;ln_kc=inf",
                    "InvalidInput:ln_kc",
                    math.nan,
                    "-",
                    math.nan,
                    math.nan,
                    "-",
                ),
                (
                    "rate_of_progress",
                    "bad_c",
                    "kf=1;kr=1;conc=-1;nu=-1",
                    "InvalidInput:conc",
                    math.nan,
                    "-",
                    math.nan,
                    math.nan,
                    "-",
                ),
            ]
        )
    write_tables(date, rows)


if __name__ == "__main__":
    main()
