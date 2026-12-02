"""Generate independent Arrhenius and mass-action fixtures (mpmath O, numpy X)."""
from __future__ import annotations
import argparse
import math
import pathlib
import platform
import sys
import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
COLS = "function\tcase\tinputs\terror\to\tunit\tscale\tk\tx"
def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rows = []
    with mp.workdps(40):
        for i, t in enumerate((300., 500., 800., 1000., 1500., 2000., 3500., 5000., 6000., 7000.)):
            for b in (-2., -1., 0., 1., 2., 3.):
                a, ea = 2.5, 7000.
                o = mp.mpf(a) * mp.mpf(t) ** b * mp.exp(-mp.mpf(ea) / t)
                x = a * t ** b * math.exp(-ea / t)
                rows.append(("arrhenius_rate", f"a{i}{b}", f"a={a};b={b};ea_r={ea};t={t}", "-", float(o), "eps", abs(float(o)), 32, x))
        for i, ln in enumerate((-5., -1., 0., 2., 5.)):
            kf = 2.0
            o = mp.mpf(kf) * mp.exp(-mp.mpf(ln)); x = kf * math.exp(-ln)
            rows.append(("reverse_rate_constant", f"r{i}", f"kf={kf};ln_kc={ln}", "-", float(o), "eps", abs(float(o)), 32, x))
        for i, (nu, conc) in enumerate((([-1., 1.], [1., .5]), ([-2., 1.], [0., 1.]), ([1., -1.], [.4, .7]), ([-1., 2.], [2., .5]))):
            kf, kr = 2., .7
            fo = mp.mpf(kf); ro = mp.mpf(kr); fx = kf; rx = kr
            for c, v in zip(conc, nu):
                if v < 0: fo *= mp.mpf(c) ** (-v); fx *= c ** (-v)
                if v > 0: ro *= mp.mpf(c) ** v; rx *= c ** v
            o = fo-ro; x = fx-rx; scale = float(abs(fo)+abs(ro))
            rows.append(("rate_of_progress", f"q{i}", f"kf={kf};kr={kr};conc={','.join(map(str,conc))};nu={','.join(map(str,nu))}", "-", float(o), "eps", scale, 32, x))
        rows.extend([
            ("arrhenius_rate", "bad_a", "a=0;b=1;ea_r=1;t=300", "InvalidInput:a", math.nan, "-", math.nan, math.nan, "-"),
            ("reverse_rate_constant", "bad_ln", "kf=1;ln_kc=inf", "InvalidInput:ln_kc", math.nan, "-", math.nan, math.nan, "-"),
            ("rate_of_progress", "bad_c", "kf=1;kr=1;conc=-1;nu=-1", "InvalidInput:conc", math.nan, "-", math.nan, math.nan, "-"),
        ])
    for suffix, typ in (("", "f64"), ("_f32", "f32")):
        head = f"# generator: tools/oracle/gen_kinetics.py 1.0; date {date}; type {typ}\n# Python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}; precision 40 digits; bound 32 eps times condition scale\n" + COLS + "\n"
        lines=[]
        for fn, case, inputs, err, o, unit, scale, k, x in rows:
            if typ == "f32" and err == "-":
                o=float(np.float32(o)); scale=float(np.float32(scale)); x=float(np.float32(x))
            lines.append("\t".join(map(str,(fn,case,inputs,err,o,unit,scale,k,x))))
        (ROOT / "tests" / "data" / f"kinetics{suffix}.tsv").write_text(head+"\n".join(lines)+"\n", encoding="utf-8")
if __name__ == "__main__":
    main()
