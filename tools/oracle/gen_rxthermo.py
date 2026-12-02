"""Generate independent reaction thermodynamics data; never writes protected fixtures."""
from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
gen = importlib.import_module("gen_fixtures")
quad = importlib.import_module("scipy.integrate").quad
mp, fm = gen.mp, gen.fm
REACTIONS = {"form_x2y": (gen.XY, [-1, -0.5, 1, 0, 0, 0]),
             "dissoc_x2": (gen.XY, [-1, 0, 0, 0, 2, 0]),
             "xy_shift": (gen.XY, [0.5, 0, -1, 1, 0, 0]),
             "zy_form": (gen.XYZ, [0, -0.5, 0, 0, 0, 0, -0.5, 1])}
def main() -> None:
    """Write reproducible TSV data with version, precision, and tolerance metadata."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    folder = gen.ROOT / "tests" / "data"
    folder.mkdir(exist_ok=True)
    with mp.workdps(gen.DPS):
        for typ, suffix in (("f64", ""), ("f32", "_f32")):
            out, sps = gen.Out(typ), gen.species_of(typ)
            gas = mp.mpf(gen.rnd(8.31446261815324, typ))
            for case, (names, nu) in REACTIONS.items():
                pairs = [(sps[name], mp.mpf(v)) for name, v in zip(names, nu, strict=True)]
                dn = sum(nu)
                for temp in (1000.0, 2500.0):
                    t = mp.mpf(temp)
                    inputs = f"species={gen.names(names)};nu={gen.lst(nu)};t={temp}"
                    ds = mp.fsum(v * fm.s_r(sp, t) for sp, v in pairs)
                    cp = mp.fsum(v * fm.cp_r(sp, t) for sp, v in pairs)
                    scs = mp.fsum(abs(v) * fm.s_scale(sp, t) for sp, v in pairs)
                    scc = mp.fsum(abs(v) * fm.cp_scale(sp, t) for sp, v in pairs)
                    sch = mp.fsum(abs(v) * fm.h_scale(sp, t) for sp, v in pairs)
                    x_values = []
                    for sp, v in pairs:
                        i = fm.interval(sp, t)
                        a, start = sp["coef"][i], sp["t"][i]
                        def cp_x(x: float, coefficients: list[float] = a) -> float:
                            value, power = 0.0, 1.0
                            for coefficient in coefficients[:5]:
                                value += coefficient * power
                                power *= x
                            return value
                        h0 = a[5] + fm.poly_h7(a, start)
                        s0 = a[6] + a[0] * math.log(start) + sum(
                            a[k] * start**k / k for k in range(1, 5))
                        x_values.append((float(v) * cp_x(temp),
                            float(v) * (h0 + quad(cp_x, start, temp)[0]),
                            float(v) * (s0 + quad(lambda x: cp_x(x) / x, start, temp)[0])))
                    xcp, xh, xs = [sum(values[k] for values in x_values) for k in range(3)]
                    out.value("reaction_s_r", case, inputs, "value", ds, scs,
                              32, xs if typ == "f64" else None)
                    out.value("reaction_cp_r", case, inputs, "value", cp, scc,
                              32, xcp if typ == "f64" else None)
                    for p in (1e5, 101325.0):
                        factor = mp.log(gas * t / p)
                        value = -mp.fsum(v * fm.g_rt(sp, t) for sp, v in pairs) - dn * factor
                        scale = sch + scs + abs(dn) * (abs(factor) + 2)
                        x = -xh / temp + xs - dn * math.log(float(gas) * temp / p)
                        out.value("reaction_ln_kc", case, f"{inputs};p_ref={p}", "value", value,
                                  scale, 32, x if typ == "f64" else None)
            for function in ("reaction_s_r", "reaction_cp_r", "reaction_ln_kc"):
                base = "species=X2;nu=0.0;t=7000.0;p_ref=100000.0"
                out.error(function, "range", "-", base, "OutOfRange:t")
                out.error(function, "short", "-", base.replace("nu=0.0", "nu=0.0,2.0"),
                          "InvalidInput:nu")
            out.error("reaction_ln_kc", "pressure", "-",
                      "species=X2;nu=1.0;t=1000.0;p_ref=0.0", "InvalidInput:p_ref")
            header = (f"# generator: tools/oracle/gen_rxthermo.py 1.0; "
                      f"date {args.date}; type {typ}\n"
                      f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
                      f"numpy {gen.np.__version__}; scipy {gen.scipy.__version__}; "
                      f"precision {gen.DPS} digits; "
                      "# bound: |actual-o| <= k eps scale; k=32; scale=sum |nu| absolute terms; "
                      "ln Kc adds |dn| (|ln(R t/p_ref)|+2); X: float64 quadrature\n")
            (folder / f"rxthermo{suffix}.tsv").write_text(header + "\t".join(gen.COLUMNS) + "\n"
                + "\n".join("\t".join(row) for row in out.rows) + "\n", encoding="utf-8")
if __name__ == "__main__":
    main()
