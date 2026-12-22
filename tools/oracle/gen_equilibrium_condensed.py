"""Independent pure-X solid / X,Y ideal gas references; no crate code is used.

Invented species: cp/R=h/(RT)=0; g/(RT)=0 for gases and gc for solid.
O is the exact vapor fraction relation. S solves the active phase mass-action
and balance equations with mpmath. Bounds include binary32 replay roundoff.
"""

from __future__ import annotations

import argparse
import pathlib
import platform

import mpmath as mp


def main() -> None:
    """Write synthetic equilibrium reference values at 60 decimal digits."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(60):
        rows = []
        for p0, gc0, bx0, by0 in (
            (1, -2, 1, 1),
            (10, -2, 1, 1),
            (1, 2, 1, 1),
            (1, -2, 3, 2),
            (1, -2, "0.01", 1),
            (1, -8, 1, 1),
            ("0.01", -2, 1, 1),
        ):
            p, gc, bx, by = map(mp.mpf, (p0, gc0, bx0, by0))
            y = mp.exp(gc) / p
            nx = bx if y >= 1 else min(bx, by * y / (1 - y))
            solid = bx - nx
            if solid > 0:
                sx, sc = mp.findroot(
                    lambda x, c, p=p, by=by, gc=gc, bx=bx: (
                        mp.log(p * x / (x + by)) - gc,
                        x + c - bx,
                    ),
                    (nx, solid),
                )
                assert abs(sx - nx) + abs(sc - solid) < mp.mpf("1e-50")
            else:
                assert gc - mp.log(p * bx / (bx + by)) >= 0
            rows.append(
                [
                    "equilibrium_condensed_tp",
                    p,
                    gc,
                    bx,
                    by,
                    nx,
                    solid,
                    mp.mpf("1e-10"),
                    mp.mpf("2e-6"),
                ]
            )
        dest = (
            pathlib.Path(__file__).resolve().parents[2]
            / "tests/data/equilibrium_condensed.tsv"
        )
        header = (
            f"# generator: tools/oracle/gen_equilibrium_condensed.py 1.0; date {args.date}\n"
            f"# Python {platform.python_version()}; mpmath {mp.__version__}; precision 60 digits\n"
            "# numpy/scipy not used; tolerance column times (bx+by); "
            "O closed form, S findroot\n"
        )
        # X,Y,Z gases, XY(s) and XY2(s): XY2 enters first, then must leave.
        x = mp.exp(-5) / (1 - 2 * mp.exp(-5))
        switch = dest.with_name("equilibrium_phase_switch.tsv")
        switch.write_text(
            header
            + "function\tnx\tny\tnz\tnxy\tnxy2\ttol\n"
            + "equilibrium_condensed_tp\t"
            + "\t".join(
                str(mp.nstr(v, 45))
                for v in (x, x, mp.mpf(1), 1 - x, mp.mpf(0), mp.mpf("1e-10"))
            )
            + "\n",
            encoding="utf-8",
        )
        dest.write_text(
            header
            + "function\tp\tgc\tbx\tby\tnx\tnc\ttol64\ttol32\n"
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
