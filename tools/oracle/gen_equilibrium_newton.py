"""Generate independent reference rows for the combined Newton equilibrium solver.

Route O: mpmath element-potential solution (tools/oracle/formulas.py) at 40 digits; for the
assigned enthalpy or entropy the root search of formulas.eq_xp. Writes tests/data only.
"""
from __future__ import annotations

import argparse
import importlib
import pathlib
import platform
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
gen = importlib.import_module("gen_fixtures")
mp, fm, mpf = gen.mp, gen.fm, gen.mpf
CASES = ("xy_stoich", "xy_lean", "xyz_air")
POINTS = [(2500.0, 1.0), (3000.0, 10.0), (2000.0, 0.1)]


def main() -> None:
    """Write tests/data/equilibrium_newton.tsv (float64)."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    folder = gen.ROOT / "tests" / "data"
    folder.mkdir(exist_ok=True)
    with mp.workdps(gen.DPS):
        out, sps = gen.Out("f64"), gen.species_of("f64")
        for case in CASES:
            sel, els, b0 = gen.MIXTURES_B[case]
            lst = [sps[s] for s in sel]
            a = fm.formula_matrix(lst, els)
            prob = fm.Problem(lst, a, [mpf(v) for v in b0])
            for t0, p0 in POINTS:
                n_tp = fm.eq_tp(prob, mpf(t0), mpf(p0))[0]
                base = (f"species={gen.names(sel)};elements={','.join(els)};"
                        f"b={gen.lst(b0)};p_ratio={gen.fmt(p0)}")
                key = gen.Ident("equilibrium_newton_tp", case, f"{base};t={gen.fmt(t0)}")
                gen.eq_rows(out, key, sel, fm.eq_tp(prob, mpf(t0), mpf(p0)), None)
                for prop, fn in (("h", "equilibrium_newton_hp"), ("s", "equilibrium_newton_sp")):
                    target = (fm.mix_h(lst, n_tp, mpf(t0)) if prop == "h"
                              else fm.mix_s(lst, n_tp, mpf(t0), mpf(p0)))
                    target = mpf(gen.rnd(target, "f64"))
                    t_o, n_o, t_s, n_s = fm.eq_xp(prob, target, mpf(p0), prop)
                    inputs = (f"{base};{prop}_r={gen.fmt(float(target))};"
                              f"t_start={gen.fmt(0.7 * t0)}")
                    out.agree(f"{fn} {case} t", t_o, t_s, mpf("1e-20"))
                    gen.eq_rows(out, gen.Ident(fn, case, inputs), sel, (n_o, n_s), None)
                    out.value(gen.Ident(fn, case, inputs, "t"), t_o,
                              gen.tol_scale("f64", t_o), 1, gen.Opt(unit="tol"))
        header = (f"# generator: tools/oracle/gen_equilibrium_newton.py 1.0; date {args.date}; "
                  f"type f64\n# Python {platform.python_version()}; mpmath {mp.__version__}; "
                  f"precision {gen.DPS} digits; bound: 1e-9 |o| + 1e-12 n_total\n")
        (folder / "equilibrium_newton.tsv").write_text(
            header + "\t".join(gen.COLUMNS) + "\n"
            + "\n".join("\t".join(row) for row in out.rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
