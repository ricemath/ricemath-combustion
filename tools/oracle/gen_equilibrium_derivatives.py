"""Generate independent reference rows for the equilibrium derivatives.

Route O: central differences (relative step 1e-8) of the mpmath equilibrium of
tools/oracle/formulas.py at 40 digits: cp = dH/dT, the volume derivatives from ln V, and the
isentropic exponent from the entropy derivatives. No code of the crate is used.
"""
from __future__ import annotations

import argparse
import importlib
import pathlib
import platform
import sys
from typing import TYPE_CHECKING, Any, TypeAlias

if TYPE_CHECKING:
    from formulas import Problem

    OracleFloat: TypeAlias = Any

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
gen = importlib.import_module("gen_fixtures")
mp, fm, mpf = gen.mp, gen.fm, gen.mpf
CASES = ("xy_stoich", "xy_lean", "xyz_air")
POINTS = [(2500.0, 1.0), (3000.0, 10.0), (1500.0, 0.1)]
STEP = mpf("1e-8")


def state(
    prob: Problem, species: list, tt: OracleFloat, pp: OracleFloat,
) -> tuple[OracleFloat, OracleFloat, OracleFloat]:
    """Return enthalpy, entropy and total moles at an equilibrium state."""
    n = fm.eq_tp(prob, tt, pp)[0]
    return fm.mix_h(species, n, tt), fm.mix_s(species, n, tt, pp), mp.fsum(n)


def main() -> None:
    """Write tests/data/equilibrium_derivatives.tsv (float64)."""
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
            prob = fm.Problem(lst, fm.formula_matrix(lst, els), [mpf(v) for v in b0])
            mass = [mpf(sp["molar_mass"]) for sp in lst]
            for t0, p0 in POINTS:
                t, p = mpf(t0), mpf(p0)

                tu, td = t * (1 + STEP), t * (1 - STEP)
                pu, pd = p * (1 + STEP), p * (1 - STEP)
                (hu, su, nu), (hd, sd, nd) = state(prob, lst, tu, p), state(prob, lst, td, p)
                (_, spu, npu), (_, spd, npd) = state(prob, lst, t, pu), state(prob, lst, t, pd)
                n0 = fm.eq_tp(prob, t, p)[0]
                total = mp.fsum(n0)
                cp = (hu - hd) / (tu - td)
                dvt = 1 + (mp.log(nu) - mp.log(nd)) / (mp.log(tu) - mp.log(td))
                dvp = -1 + (mp.log(npu) - mp.log(npd)) / (mp.log(pu) - mp.log(pd))
                cv = cp + total * dvt**2 / dvp
                s_t = (su - sd) / (mp.log(tu) - mp.log(td))
                s_p = (spu - spd) / (mp.log(pu) - mp.log(pd))
                dlnp_dlnt = -s_t / s_p
                gamma_s = -dlnp_dlnt / (dvt + dvp * dlnp_dlnt)
                speed = mp.sqrt(gamma_s * total * gen.mpf(8.31446261815324) * t
                                / mp.fsum(m * x for m, x in zip(mass, n0, strict=True)))
                inputs = (f"species={gen.names(sel)};elements={','.join(els)};"
                          f"b={gen.lst(b0)};t={gen.fmt(t0)};p_ratio={gen.fmt(p0)}")
                for name, value in (("cp_r", cp), ("cv_r", cv), ("dlnv_dlnt", dvt),
                                    ("dlnv_dlnp", dvp), ("gamma_s", gamma_s),
                                    ("sound_speed", speed)):
                    out.value(gen.Ident("equilibrium_derivatives", case, inputs, name), value,
                              mpf("1e-6") * abs(value), 1, gen.Opt(unit="tol"))
        header = (f"# generator: tools/oracle/gen_equilibrium_derivatives.py 1.0; "
                  f"date {args.date}; type f64\n# Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; precision {gen.DPS} digits; bound: 1e-6 |o| "
                  "(central differences, step 1e-8)\n")
        (folder / "equilibrium_derivatives.tsv").write_text(
            header + "\t".join(gen.COLUMNS) + "\n"
            + "\n".join("\t".join(row) for row in out.rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
