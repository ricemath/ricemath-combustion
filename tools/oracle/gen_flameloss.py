"""Generate synthetic heat-loss and preheat references; never calls the Rust crate."""

from __future__ import annotations

import argparse
import importlib
import pathlib
import sys
from functools import partial
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from gen_fixtures import Out
    from mpmath import mpf

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
g = importlib.import_module("gen_fixtures")
fm, mp = g.fm, g.mp


def float_h(species: list[dict], moles: list[float], temperature: float) -> float:
    """Independent float64 polynomial enthalpy for scipy brentq (route X)."""
    total = 0.0
    for sp, n in zip(species, moles, strict=True):
        a = sp["coef"][0 if temperature <= sp["t"][1] else 1]
        total += n * (sum(a[i] * temperature ** (i + 1) / (i + 1)
                         for i in range(5)) + a[5])
    return total


def residual(t: mpf, sps: list[dict], n: list[mpf], target: mpf) -> mpf:
    """High-precision enthalpy residual for roots."""
    return fm.mix_h(sps, n, t) - target


def rows(typ: str) -> Out:
    """Compute O roots, S bisections, X roots and the condition bounds."""
    out, species = g.Out(typ), g.species_of(typ)
    for case in ("xy_stoich", "xyz_air"):
        names, r0, p0 = g.FLAMES[case]
        sps = [species[name] for name in names]
        r, p = ([g.rnd(v, typ) for v in values] for values in (r0, p0))
        rm, pm = ([mp.mpf(v) for v in values] for values in (r, p))
        lo, hi = fm.common_range(sps)
        base = f"species={g.names(names)};reactants={g.lst(r)};products={g.lst(p)}"
        tref = mp.mpf(g.rnd(298.15, typ))
        release = fm.mix_h(sps, rm, tref) - fm.mix_h(sps, pm, tref)
        for preheat in (450.0, 900.0):
            initial = mp.mpf(preheat)
            flame = fm.secant_root(partial(residual, sps=sps, n=pm,
                                           target=fm.mix_h(sps, rm, initial)), lo, hi)
            for inverse, value in ([(False, g.rnd(release * fraction, typ))
                                   for fraction in ((0.1, 0.4) if preheat == 450.0 else ())]
                                   + [(True, g.rnd(flame, typ))]):
                fixed = mp.mpf(value) if inverse else tref
                source, dest = (pm, rm) if inverse else (rm, pm)
                target = fm.mix_h(sps, source, fixed) - (0 if inverse else mp.mpf(value))
                balance = partial(residual, sps=sps, n=dest, target=target)
                oracle = fm.secant_root(balance, lo, hi)
                out.agree(case, oracle, fm.bisect(balance, lo, hi, mp.mpf("1e-35")),
                          mp.mpf("1e-30"))
                scale = fixed * mp.fsum(n * fm.h_scale(sp, fixed)
                                       for sp, n in zip(sps, source, strict=True))
                scale += oracle * mp.fsum(n * fm.h_scale(sp, oracle)
                                         for sp, n in zip(sps, dest, strict=True))
                scale += 0 if inverse else abs(value)
                x_target = float_h(sps, p if inverse else r, float(fixed))
                x_target -= 0 if inverse else value
                x = g.optimize.brentq(lambda t, sps=sps, n=r if inverse else p, h=x_target:
                                      float_h(sps, n, t) - h, float(lo), float(hi))
                function = "preheat_temperature_hp" if inverse else "flame_temperature_hp_loss"
                args = f";t_flame={g.fmt(value)}" if inverse else (
                    f";t_reactants={g.fmt(tref)};heat_loss_r={g.fmt(value)}")
                out.value(function, f"{case}_{preheat}", base + args, "t", oracle,
                          oracle + scale / fm.mix_cp(sps, dest, oracle), 32, x=x)
    out.error("flame_temperature_hp_loss", "nan_loss", "-",
              base + ";t_reactants=298.15;heat_loss_r=nan", "InvalidInput:heat_loss_r")
    for t, error in ((7000, "OutOfRange:t_flame"), (1000, "NoSolution")):
        out.error("preheat_temperature_hp", f"flame_{t}", "-", base + f";t_flame={t}", error)
    return out


def main() -> None:
    """Write both files with version, precision and bound metadata."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    folder = g.ROOT / "tests" / "data"
    folder.mkdir(exist_ok=True)
    for typ, suffix in (("f64", ""), ("f32", "_f32")):
        with mp.workdps(g.DPS):
            out = rows(typ)
        header = [(f"# generator: tools/oracle/gen_flameloss.py 1.0; "
                   f"python {g.platform.python_version()}; mpmath {mp.__version__}; "
                   f"numpy {g.np.__version__}; scipy {g.scipy.__version__}; "
                   f"date {args.date}; precision 40 decimal digits; type {typ}"),
                  "# Synthetic species; inputs and coefficients rounded to the file type.",
                  "# Bound: |y-o| <= k * eps * scale; scale = t + enthalpy rounding scale / Cp.",
                  "# O: secant; S: bisection agrees to 1e-30 relative; X: float64 scipy brentq.",
                  "\t".join(g.COLUMNS)]
        (folder / f"flameloss{suffix}.tsv").write_text(
            "\n".join(header + ["\t".join(row) for row in out.rows]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
