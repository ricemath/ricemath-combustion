"""Independent neutral X, X+ and electron equilibrium references.

Invented species: cp/R=h/(RT)=0, g/(RT)=(0,gi,ge). Charge neutrality
makes n_ion=n_e=x. Mass action: p*x^2/(b^2-x^2)=exp(-gi-ge).
O uses this closed form. S solves its logarithmic equation with mpmath.
"""

from __future__ import annotations

import argparse
import pathlib
import platform

import mpmath as mp


def main() -> None:
    """Write 60-digit reference mole amounts without calling crate code."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(60):
        rows = []
        for p0, gi0, ge0, b0 in (
            (1, 2, 0, 1),
            (10, 2, 0, 1),
            ("0.01", 2, 0, 1),
            (1, 40, 0, 1),
            (1, -8, 0, 1),
            (1, 2, 3, 5),
            (100, 10, 2, "0.01"),
        ):
            p, gi, ge, b = map(mp.mpf, (p0, gi0, ge0, b0))
            k = mp.exp(-gi - ge)
            x = b * mp.sqrt(k / (p + k))
            sx = mp.findroot(
                lambda z, p=p, b=b, gi=gi, ge=ge: (
                    mp.log(p) + 2 * z - mp.log(b * b - mp.exp(2 * z)) + gi + ge
                ),
                mp.log(x),
            )
            assert abs(mp.exp(sx) - x) < mp.mpf("1e-50")
            rows.append(
                [
                    "equilibrium_ions_tp",
                    p,
                    gi,
                    ge,
                    b,
                    b - x,
                    x,
                    mp.mpf("1e-10"),
                    mp.mpf("2e-6"),
                ]
            )
        dest = (
            pathlib.Path(__file__).resolve().parents[2]
            / "tests/data/equilibrium_ions.tsv"
        )
        header = (
            f"# generator: tools/oracle/gen_equilibrium_ions.py 1.0; date {args.date}\n"
            f"# Python {platform.python_version()}; mpmath {mp.__version__}; precision 60 digits\n"
            "# numpy/scipy not used; tol times b for neutral, times x for ions; "
            "O closed form, S findroot\n"
        )
        dest.write_text(
            header
            + "function\tp\tgi\tge\tb\tn0\tx\ttol64\ttol32\n"
            + "\n".join(
                "\t".join(
                    str(mp.nstr(v, 45)) if not isinstance(v, str) else v for v in row
                )
                for row in rows
            )
            + "\n",
            encoding="utf-8",
        )


if __name__ == "__main__":
    main()
