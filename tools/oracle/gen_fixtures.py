"""Make the fixtures of ricemath-combustion.

Run from the repository root with the oracle environment:
    nice -n 10 /home/kevin/my_code/ricemath-oracles/bin/python -I \
        tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/species.tsv (the synthetic species), cases.tsv (f64), cases_f32.tsv (f32)
and MANIFEST. Each value row holds the oracle value (route O), its bound and, where an
independent library gives one, a route X value. The generator stops when routes O and S differ.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import math
import pathlib
import platform
import sys
from dataclasses import dataclass, field
from typing import TYPE_CHECKING, Any, NamedTuple, SupportsFloat, TypeVar, cast

mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
scipy = importlib.import_module("scipy")

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable, Sequence

mpf = mp.mpf
optimize = importlib.import_module("scipy.optimize")

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fm = importlib.import_module("formulas")

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
DPS = 40
DPS_ROCKET = 30
XY = ["X2", "Y2", "X2Y", "XY", "X", "Y"]
XYZ = ["X2", "Y2", "X2Y", "XY", "X", "Y", "Z2", "ZY"]
TOL = {"f64": ("1e-9", "1e-12"), "f32": ("2e-3", "1e-6")}
TOL_THROAT = {"f64": "1e-6", "f32": "1e-2"}
AGREE = mpf("1e-25")
F32_MAX = float(np.finfo(np.float32).max)
F32_TINY = float(np.finfo(np.float32).tiny)
COLUMNS = [
    "function",
    "case",
    "variant",
    "inputs",
    "index",
    "error",
    "o",
    "o_dec",
    "unit",
    "scale",
    "k",
    "x",
]


def rnd(v: str | SupportsFloat, typ: str) -> float:
    """Round a number to the type of the file and return it as a float."""
    x = float(v)
    return float(np.float32(x)) if typ == "f32" else x


def fmt(v: SupportsFloat) -> str:
    """Format a float as its shortest round-trip text."""
    if math.isnan(float(v)):
        return "nan"
    if math.isinf(float(v)):
        return "inf" if float(v) > 0 else "-inf"
    return repr(float(v))


def lst(vals: list[float]) -> str:
    """Format a list of floats."""
    return ",".join(fmt(v) for v in vals)


class Ident(NamedTuple):
    """The function, case, inputs and index columns that name a value row."""

    function: str
    case: str
    inputs: str
    index: str = "-"


class Opt(NamedTuple):
    """The route X value, the unit and the variant of a value row."""

    x: float | None = None
    unit: str = "eps"
    variant: str = "-"


@dataclass
class Out:
    """The rows of one fixture file and the largest O-S difference."""

    typ: str
    rows: list[list[str]] = field(default_factory=list)
    worst_os: mpf = field(default_factory=lambda: mpf(0))
    overflow: int = 0

    def value(self, key: Ident, o: mpf, scale: mpf, k: int, opt: Opt | None = None) -> None:
        """Add a value row; route X is dropped when it is farther than 1e-6 scale.

        A value outside the normal range of the type (f32 only: above its largest finite
        value, or not zero and below its smallest normal value) gives no row.
        """
        function, case, inputs, index = key
        x, unit, variant = opt or Opt()
        of = float(o)
        if not math.isfinite(of) or not scale > 0:
            msg = f"{function} {case} {index}: bad oracle {o} scale {scale}"
            raise ArithmeticError(msg)
        if self.typ == "f32" and (abs(of) > F32_MAX or 0 < abs(of) < F32_TINY):
            self.overflow += 1
            return
        xs = "-"
        if x is not None and math.isfinite(x) and abs(x - of) <= 1e-6 * (abs(of) + 1e-30):
            xs = fmt(x)
        self.rows.append(
            [
                function,
                case,
                variant,
                inputs,
                index,
                "-",
                fmt(of),
                mp.nstr(o, 30),
                unit,
                fmt(float(scale)),
                str(float(k)),
                xs,
            ]
        )

    def error(self, function: str, case: str, variant: str, inputs: str, err: str) -> None:
        """Add an error row."""
        self.rows.append(
            [function, case, variant, inputs, "-", err, "nan", "-", "-", "nan", "nan", "-"]
        )

    def agree(self, what: str, o: mpf, s: mpf, limit: mpf = AGREE, ref: mpf | None = None) -> None:
        """Stop when routes O and S differ by more than `limit` relative to |o| (or ref)."""
        d = abs(o - s) / max(abs(o), ref or mpf(0), mpf(10) ** -300)
        self.worst_os = max(self.worst_os, d) if limit == AGREE else self.worst_os
        if d > limit:
            msg = f"routes O and S differ: {what}: {o} {s}"
            raise ArithmeticError(msg)


def tol_scale(typ: str, o: mpf, ref: mpf | None = None) -> mpf:
    """Return rel |o| + abs ref with the tolerances of the type."""
    rel, ab = TOL[typ]
    return mpf(rel) * abs(o) + mpf(ab) * abs(ref or 0)


def species_of(typ: str) -> dict[str, dict]:
    """Return the species with the coefficients rounded to the type."""
    out = {}
    for sp in fm.all_species():
        c = dict(sp)
        c["coef"] = [[rnd(v, typ) for v in row] for row in sp["coef"]]
        c["t"] = [rnd(v, typ) for v in sp["t"]]
        c["molar_mass"] = rnd(sp["molar_mass"], typ)
        out[sp["name"]] = c
    return out


def names(sel: list[str]) -> str:
    """Format a species list for the inputs column."""
    return ",".join(sel)


# Set by main. Density 1 is the historical grid: helpers return those points unchanged.
_RUN = {"density": 1}


def _integral(point: object) -> bool:
    """Return true when every coordinate is an int (a count, not a float grid)."""
    if isinstance(point, bool):
        return False
    if isinstance(point, int):
        return True
    if isinstance(point, tuple) and point:
        return all(isinstance(x, int) and not isinstance(x, bool) for x in point)
    return False


def _lerp(left: object, right: object, step: float) -> object:
    """Return the point that is `step` of the way from left to right."""
    if isinstance(left, tuple) and isinstance(right, tuple):
        return tuple(_lerp(a, b, step) for a, b in zip(left, right, strict=True))
    if isinstance(left, bool) or isinstance(right, bool):
        msg = "a sample grid coordinate is not a number"
        raise TypeError(msg)
    if isinstance(left, int) and isinstance(right, int):
        return round(left + (right - left) * step)
    if isinstance(left, int | float) and isinstance(right, int | float):
        return left + (right - left) * step
    msg = "a sample grid coordinate is not a number"
    raise TypeError(msg)


def _remember(out: list[object], seen: set[object] | None, point: object) -> None:
    """Append point, skipping an integer point that was already emitted."""
    if seen is not None and point in seen:
        return
    if seen is not None:
        seen.add(point)
    out.append(point)


def densify(points: list | tuple, count: int) -> list:
    """Return `count` times the points, originals kept and new points between them."""
    pts = list(points)
    if count <= 1 or len(pts) < 2:
        return pts
    gaps = len(pts) - 1
    extra = count - 1
    share, rest = divmod(extra, gaps)
    # (count - 1) new points in each gap, plus (count - 1) more, so the total is count * n.
    per_gap = [extra + share + (1 if i < rest else 0) for i in range(gaps)]
    seen = set() if _integral(pts[0]) else None
    out: list[object] = []
    for i, samples in enumerate(per_gap):
        _remember(out, seen, pts[i])
        left, right = pts[i], pts[i + 1]
        for j in range(1, samples + 1):
            point = _lerp(left, right, j / (samples + 1))
            if point not in (left, right):
                _remember(out, seen, point)
    _remember(out, seen, pts[-1])
    return out


def grid(points: list | tuple) -> list:
    """Return the sample list: today's points, or `--density` times that many."""
    return densify(points, _RUN["density"])


Run = TypeVar("Run", bound=tuple[Any, ...])


def _expand_run(block: list[Run], count: int) -> list[Run]:
    """Return one same-key run, with points inserted when the run has two rows."""
    if len(block) < 2:
        return block.copy()
    key = block[0][0]
    tails = [row[1:] for row in block]
    if len(tails[0]) == 1:
        return [cast("Run", (key, value)) for value in densify([tail[0] for tail in tails], count)]
    return [cast("Run", (key, *tail)) for tail in densify(tails, count)]


def grid_runs(pairs: list[Run]) -> list[Run]:
    """Densify the numeric tail of consecutive pairs that share a key.

    Density 1 returns the same pairs. A key that appears once cannot grow:
    there is no neighbour to put a point between.
    """
    count = _RUN["density"]
    if count <= 1 or len(pairs) < 2:
        return pairs.copy()
    out: list[Run] = []
    start = 0
    for end in range(1, len(pairs) + 1):
        if end < len(pairs) and pairs[end][0] == pairs[start][0]:
            continue
        out.extend(_expand_run(pairs[start:end], count))
        start = end
    return out


# ---- the seed functions: NASA 7-term species, the dense solve, mixtures ----

THERMO_T = [200.0, 298.15, 500.0, 999.9, 1000.0, 1000.1, 1500.0, 3000.0, 6000.0]


def species_thermo(out: Out, sp: dict, prefix: str, temps: list[float]) -> None:
    """Rows of cp_r, h_rt, s_r and g_rt for one species."""
    funcs = {
        "cp_r": (fm.cp_r, None, fm.cp_scale),
        "h_rt": (fm.h_rt, fm.h_rt_quad, fm.h_scale),
        "s_r": (fm.s_r, fm.s_r_quad, fm.s_scale),
    }
    for t0 in grid(temps):
        t = rnd(t0, out.typ)
        tm = mpf(t)
        inputs = f"species={sp['name']};t={fmt(t)}"
        for key, (fo, fs, fsc) in funcs.items():
            o = fo(sp, tm)
            if fs is not None:
                out.agree(f"{prefix}_{key} {inputs}", o, fs(sp, tm), ref=fsc(sp, tm))
            out.value(Ident(f"{prefix}_{key}", sp["name"], inputs, "value"), o, fsc(sp, tm), 32)
        g = fm.g_rt(sp, tm)
        out.agree(
            f"{prefix}_g_rt {inputs}",
            g,
            fm.h_rt_quad(sp, tm) - fm.s_r_quad(sp, tm),
            ref=fm.s_scale(sp, tm),
        )
        out.value(
            Ident(f"{prefix}_g_rt", sp["name"], inputs, "value"),
            g,
            fm.h_scale(sp, tm) + fm.s_scale(sp, tm),
            32,
        )


def thermo_errors(out: Out, prefix: str, name: str, lo: float, hi: float) -> None:
    """Error rows of the species functions: t outside the range, t NaN."""
    for key in ("cp_r", "h_rt", "s_r", "g_rt"):
        for t, err in (
            (lo * 0.995, "OutOfRange:t"),
            (hi * 1.0001, "OutOfRange:t"),
            (math.nan, "InvalidInput:t"),
            (-1.0, "InvalidInput:t"),
        ):
            out.error(f"{prefix}_{key}", name, "-", f"species={name};t={fmt(rnd(t, out.typ))}", err)


def seed_nasa7(out: Out, sps: dict[str, dict]) -> None:
    """Rows of the NASA 7-term functions and of Nasa7::new."""
    for name in [s.name for s in fm.SHAPES7]:
        species_thermo(out, sps[name], "nasa7", THERMO_T)
    thermo_errors(out, "nasa7", "X2Y", 200.0, 6000.0)
    for variant, err in (
        ("t_low_zero", "InvalidInput:t_low"),
        ("t_mid_not_above_t_low", "InvalidInput:t_mid"),
        ("t_high_not_above_t_mid", "InvalidInput:t_high"),
        ("t_high_infinite", "InvalidInput:t_high"),
        ("low_nan", "InvalidInput:low"),
        ("high_infinite", "InvalidInput:high"),
    ):
        out.error("nasa7_new", "X2", variant, "species=X2", err)


def seed_nasa9(out: Out, sps: dict[str, dict]) -> None:
    """Rows of the NASA 9-term functions (row NASA9-POLYNOMIALS) and of Nasa9::new."""
    temps = {
        "N9A": [200.0, 298.15, 700.0, 1000.0, 1000.5, 3000.0, 6000.0, 6000.5, 12000.0, 20000.0],
        "N9B": [200.0, 298.15, 999.5, 1000.0, 1000.5, 2500.0, 6000.0],
    }
    for name, ts in temps.items():
        species_thermo(out, sps[name], "nasa9", ts)
    thermo_errors(out, "nasa9", "N9A", 200.0, 20000.0)
    for variant, err in (
        ("no_interval", "InvalidInput:t"),
        ("four_intervals", "InvalidInput:t"),
        ("bounds_not_rising", "InvalidInput:t"),
        ("t_low_zero", "InvalidInput:t"),
        ("coefficient_nan", "InvalidInput:a"),
    ):
        out.error("nasa9_new", "N9A", variant, "species=N9A", err)


MATRICES = {
    "m3": (3, [4, -2, 1, -2, 4, -2, 1, -2, 4], [11, -16, 17]),
    "pivot": (3, [0, 2, 1, 1, 1, 1, 2, 1, 0], [3, 3, 3]),
    "one": (1, [0.5], [-3.25]),
    "hilbert5": (5, [1 / (i + j + 1) for i in range(5) for j in range(5)], [1, 0, 0, 0, 1]),
    "dd6": (
        6,
        [
            (6.0 if i == j else 1.0 / (1 + abs(i - j))) * (-1) ** (i + j)
            for i in range(6)
            for j in range(6)
        ],
        [1, 2, 3, 4, 5, 6],
    ),
    "scaled": (2, [1e-200, 1.0, 1.0, 1.0], [1.0, 2.0]),
}


def solve_scale(n: int, a: list[mpf], b: list[mpf], x: list[mpf]) -> list[mpf]:
    """Return (|A^-1| (|A| |x| + |b|))_i."""
    mat = mp.matrix(n, n)
    for i in range(n):
        for j in range(n):
            mat[i, j] = a[i * n + j]
    inv = mat**-1
    w = [mp.fsum(abs(a[i * n + j]) * abs(x[j]) for j in range(n)) + abs(b[i]) for i in range(n)]
    return [mp.fsum(abs(inv[i, j]) * w[j] for j in range(n)) for i in range(n)]


def seed_solve(out: Out) -> None:
    """Rows of solve_dense."""
    for name, (n, a0, b0) in MATRICES.items():
        if name == "scaled" and out.typ == "f32":
            continue
        a = [rnd(v, out.typ) for v in a0]
        b = [rnd(v, out.typ) for v in b0]
        am, bm = [mpf(v) for v in a], [mpf(v) for v in b]
        xo = fm.solve_lu(n, a, b)
        xs = fm.solve_cramer(n, a, b)
        sc = solve_scale(n, am, bm, xo)
        xnp = np.linalg.solve(np.array(a).reshape(n, n), np.array(b))
        inputs = f"size={n};a={lst(a)};b={lst(b)}"
        for i in range(n):
            out.agree(f"solve_dense {name} {i}", xo[i], xs[i], mpf("1e-30"))
            out.value(
                Ident("solve_dense", name, inputs, f"x:{i}"),
                xo[i],
                sc[i],
                16 * n,
                Opt(x=float(xnp[i])),
            )
    sing = "size=2;a=1.0,2.0,2.0,4.0;b=1.0,1.0"
    out.error("solve_dense", "singular", "-", sing, "Singular")
    out.error("solve_dense", "zero", "-", "size=2;a=0.0,0.0,0.0,0.0;b=1.0,1.0", "Singular")
    out.error("solve_dense", "short_a", "-", "size=2;a=1.0,2.0,3.0;b=1.0,1.0", "InvalidInput:a")
    out.error("solve_dense", "short_b", "-", "size=2;a=1.0,0.0,0.0,1.0;b=1.0", "InvalidInput:b")
    out.error("solve_dense", "nan_a", "-", "size=2;a=1.0,nan,0.0,1.0;b=1.0,1.0", "InvalidInput:a")
    out.error("solve_dense", "empty", "-", "size=0;a=;b=", "InvalidInput:a")


MIXES = {
    "xy_a": (XY, [0.2, 0.05, 1.6, 0.1, 0.3, 0.02]),
    "xy_b": (XY, [1.0, 0.0, 0.0, 0.0, 0.0, 0.5]),
    "xyz_a": (XYZ, [0.05, 0.01, 1.8, 0.02, 0.01, 0.001, 3.76, 0.03]),
}
MIX_T = [300.0, 1000.0, 2500.0, 5000.0]


def mix_inputs(sel: list[str], n: list[float], t: float, extra: str = "") -> str:
    """Format the inputs of a mixture row."""
    return f"species={names(sel)};n={lst(n)};t={fmt(t)}{extra}"


def seed_mixture(out: Out, sps: dict[str, dict]) -> None:
    """Rows of mixture_cp_r, mixture_h_r and mixture_s_r."""
    for case, (sel, n0) in MIXES.items():
        lst_sp = [sps[s] for s in sel]
        n = [rnd(v, out.typ) for v in n0]
        nm = [mpf(v) for v in n]
        for t0 in grid(MIX_T):
            t = rnd(t0, out.typ)
            tm = mpf(t)
            inputs = mix_inputs(sel, n, t)
            sc_cp = mp.fsum(v * fm.cp_scale(sp, tm) for sp, v in zip(lst_sp, nm, strict=True))
            out.value(
                Ident("mixture_cp_r", case, inputs, "value"), fm.mix_cp(lst_sp, nm, tm), sc_cp, 32
            )
            sc_h = tm * mp.fsum(v * fm.h_scale(sp, tm) for sp, v in zip(lst_sp, nm, strict=True))
            out.value(
                Ident("mixture_h_r", case, inputs, "value"), fm.mix_h(lst_sp, nm, tm), sc_h, 32
            )
            for p0 in grid((1e-3, 1.0, 50.0)):
                p = rnd(p0, out.typ)
                pm = mpf(p)
                tot = mp.fsum(nm)
                sc_s = mp.fsum(
                    v * (fm.s_scale(sp, tm) + abs(mp.log(v / tot)) + abs(mp.log(pm)))
                    for sp, v in zip(lst_sp, nm, strict=True)
                    if float(v) > 0
                )
                out.value(
                    Ident(
                        "mixture_s_r", case, mix_inputs(sel, n, t, f";p_ratio={fmt(p)}"), "value"
                    ),
                    fm.mix_s(lst_sp, nm, tm, pm),
                    sc_s,
                    32,
                )
    sel, n = XY, [1.0, 0.0, 0.0, 0.0, 0.0, 0.5]
    for func in ("mixture_cp_r", "mixture_h_r", "mixture_s_r"):
        pr = ";p_ratio=1.0" if func == "mixture_s_r" else ""
        out.error(
            func,
            "neg_n",
            "-",
            mix_inputs(sel, [1.0, -0.1, 0, 0, 0, 0], 1000.0, pr),
            "InvalidInput:n",
        )
        out.error(func, "zero_n", "-", mix_inputs(sel, [0.0] * 6, 1000.0, pr), "InvalidInput:n")
        out.error(func, "short_n", "-", mix_inputs(sel, n[:5], 1000.0, pr), "InvalidInput:n")
        out.error(func, "t_high", "-", mix_inputs(sel, n, 6500.0, pr), "OutOfRange:t")
        out.error(func, "t_nan", "-", mix_inputs(sel, n, math.nan, pr), "InvalidInput:t")
    out.error(
        "mixture_s_r",
        "p_zero",
        "-",
        mix_inputs(sel, n, 1000.0, ";p_ratio=0.0"),
        "InvalidInput:p_ratio",
    )


def seed_temperature(out: Out, sps: dict[str, dict]) -> None:
    """Rows of temperature_from_enthalpy and temperature_from_entropy."""
    for case, (sel, n0) in MIXES.items():
        lst_sp = [sps[s] for s in sel]
        n = [rnd(v, out.typ) for v in n0]
        nm = [mpf(v) for v in n]
        lo, hi = fm.common_range(lst_sp)
        for t0 in grid((250.0, 800.0, 1500.0, 2000.0, 4000.0, 5900.0)):
            h = rnd(fm.mix_h(lst_sp, nm, mpf(t0)), out.typ)
            hm = mpf(h)
            to = fm.secant_root(
                lambda t, nm=nm, lst_sp=lst_sp, hm=hm: fm.mix_h(lst_sp, nm, t) - hm, lo, hi
            )
            ts = fm.bisect(
                lambda t, nm=nm, lst_sp=lst_sp, hm=hm: fm.mix_h(lst_sp, nm, t) - hm,
                lo,
                hi,
                mpf("1e-35"),
            )
            out.agree(f"temperature_from_enthalpy {case} {t0}", to, ts, mpf("1e-30"))
            cp = fm.mix_cp(lst_sp, nm, to)
            hs = to * mp.fsum(v * fm.h_scale(sp, to) for sp, v in zip(lst_sp, nm, strict=True))
            out.value(
                Ident(
                    "temperature_from_enthalpy",
                    case,
                    f"species={names(sel)};n={lst(n)};h_r={fmt(h)}",
                    "t",
                ),
                to,
                to + hs / cp,
                32,
            )
            p = rnd(2.0, out.typ)
            pm = mpf(p)
            s = rnd(fm.mix_s(lst_sp, nm, mpf(t0), pm), out.typ)
            sm = mpf(s)

            def fs(t: mpf, nm: list = nm, lst_sp: list = lst_sp, sm: mpf = sm, pm: mpf = pm) -> mpf:
                return fm.mix_s(lst_sp, nm, t, pm) - sm

            to = fm.secant_root(fs, lo, hi)
            out.agree(
                f"temperature_from_entropy {case} {t0}",
                to,
                fm.bisect(fs, lo, hi, mpf("1e-35")),
                mpf("1e-30"),
            )
            tot = mp.fsum(nm)
            ss = mp.fsum(
                v * (fm.s_scale(sp, to) + abs(mp.log(v / tot)) + abs(mp.log(pm)))
                for sp, v in zip(lst_sp, nm, strict=True)
                if float(v) > 0
            )
            cp = fm.mix_cp(lst_sp, nm, to)
            out.value(
                Ident(
                    "temperature_from_entropy",
                    case,
                    f"species={names(sel)};n={lst(n)};s_r={fmt(s)};p_ratio={fmt(p)}",
                    "t",
                ),
                to,
                to + to * ss / cp,
                32,
            )
    sel, n = XY, [1.0, 0.0, 0.0, 0.0, 0.0, 0.5]
    base = f"species={names(sel)};n={lst(n)}"
    out.error("temperature_from_enthalpy", "h_high", "-", f"{base};h_r=1e9", "NoSolution")
    out.error("temperature_from_enthalpy", "h_low", "-", f"{base};h_r=-1e9", "NoSolution")
    out.error("temperature_from_enthalpy", "h_nan", "-", f"{base};h_r=nan", "InvalidInput:h_r")
    out.error(
        "temperature_from_enthalpy",
        "neg_n",
        "-",
        f"species={names(sel)};n=1.0,-1.0,0,0,0,0;h_r=1000.0",
        "InvalidInput:n",
    )
    out.error(
        "temperature_from_entropy", "s_high", "-", f"{base};s_r=1e6;p_ratio=1.0", "NoSolution"
    )
    out.error(
        "temperature_from_entropy", "s_nan", "-", f"{base};s_r=nan;p_ratio=1.0", "InvalidInput:s_r"
    )
    out.error(
        "temperature_from_entropy",
        "p_neg",
        "-",
        f"{base};s_r=40.0;p_ratio=-1.0",
        "InvalidInput:p_ratio",
    )


# ---- reaction row: element totals, stoichiometry, reaction enthalpy and Kp ----


def row_reaction(out: Out, sps: dict[str, dict]) -> None:
    """Rows of element_totals, stoichiometric_ratio, equivalence_ratio, reaction_*."""
    for case, (sel, n0) in MIXES.items():
        n = [rnd(v, out.typ) for v in n0]
        els = ["X", "Y", "Z"] if "Z2" in sel else ["X", "Y"]
        a = fm.formula_matrix([sps[s] for s in sel], els)
        for i, e in enumerate(els):
            o = mp.fsum(a[i][j] * mpf(n[j]) for j in range(len(sel)))
            sc = mp.fsum(abs(a[i][j] * mpf(n[j])) for j in range(len(sel)))
            out.value(
                Ident(
                    "element_totals",
                    case,
                    f"species={names(sel)};elements={','.join(els)};n={lst(n)}",
                    f"b:{e}",
                ),
                o,
                sc,
                16,
            )
    out.error(
        "element_totals",
        "neg",
        "-",
        f"species={names(XY)};elements=X,Y;n=1.0,-1.0,0,0,0,0",
        "InvalidInput:n",
    )
    out.error(
        "element_totals",
        "short",
        "-",
        f"species={names(XY)};elements=X,Y;n=1.0,1.0",
        "InvalidInput:n",
    )
    valence = [1.0, -2.0, 0.0]
    fuels = {"x2": [2.0, 0.0, 0.0], "x2y_mix": [2.5, 0.25, 0.0], "fuel_z": [2.0, 0.0, 0.1]}
    oxes = {"y2": [0.0, 2.0, 0.0], "air": [0.0, 2.0, 7.52], "y_x": [0.1, 2.0, 0.0]}
    for fname, f0 in fuels.items():
        for oname, o0 in oxes.items():
            f = [rnd(v, out.typ) for v in f0]
            ox = [rnd(v, out.typ) for v in o0]
            v = [rnd(x, out.typ) for x in valence]
            vf = mp.fsum(mpf(a) * mpf(b) for a, b in zip(v, f, strict=True))
            vo = mp.fsum(mpf(a) * mpf(b) for a, b in zip(v, ox, strict=True))
            rst = -vf / vo
            sc = rst * 2
            base = f"valence={lst(v)};fuel={lst(f)};oxidizer={lst(ox)}"
            out.value(Ident("stoichiometric_ratio", f"{fname}/{oname}", base, "value"), rst, sc, 16)
            for r0 in grid((0.25, 0.5, 2.0)):
                r = rnd(r0, out.typ)
                phi = rst / mpf(r)
                out.value(
                    Ident(
                        "equivalence_ratio", f"{fname}/{oname}", f"{base};ratio={fmt(r)}", "value"
                    ),
                    phi,
                    3 * phi,
                    16,
                )
    out.error(
        "stoichiometric_ratio",
        "no_oxidizer",
        "-",
        "valence=1.0,-2.0,0.0;fuel=2.0,0.0,0.0;oxidizer=0.0,0.0,7.52",
        "NoSolution",
    )
    out.error(
        "stoichiometric_ratio",
        "no_fuel",
        "-",
        "valence=1.0,-2.0,0.0;fuel=0.0,2.0,0.0;oxidizer=0.0,2.0,0.0",
        "NoSolution",
    )
    out.error(
        "stoichiometric_ratio",
        "short",
        "-",
        "valence=1.0,-2.0;fuel=2.0,0.0,0.0;oxidizer=0.0,2.0,0.0",
        "InvalidInput:fuel",
    )
    out.error(
        "equivalence_ratio",
        "ratio_zero",
        "-",
        "valence=1.0,-2.0,0.0;fuel=2.0,0.0,0.0;oxidizer=0.0,2.0,0.0;ratio=0.0",
        "InvalidInput:ratio",
    )
    reactions = {
        "form_x2y": (XY, [-1.0, -0.5, 1.0, 0, 0, 0]),
        "dissoc_x2": (XY, [-1.0, 0, 0, 0, 2.0, 0]),
        "xy_shift": (XY, [0.5, 0, -1.0, 1.0, 0, 0]),
        "zy_form": (XYZ, [0, -0.5, 0, 0, 0, 0, -0.5, 1.0]),
    }
    for case, (sel, nu0) in reactions.items():
        lst_sp = [sps[s] for s in sel]
        nu = [rnd(v, out.typ) for v in nu0]
        for t0 in grid((298.15, 1000.0, 2500.0, 4000.0)):
            t = rnd(t0, out.typ)
            tm = mpf(t)
            inputs = f"species={names(sel)};nu={lst(nu)};t={fmt(t)}"
            pairs = list(zip(lst_sp, [mpf(v) for v in nu], strict=True))
            dh = tm * mp.fsum(v * fm.h_rt(sp, tm) for sp, v in pairs)
            sch = tm * mp.fsum(abs(v) * fm.h_scale(sp, tm) for sp, v in pairs)
            out.value(Ident("reaction_h_r", case, inputs, "value"), dh, sch, 32)
            lnk = -mp.fsum(v * fm.g_rt(sp, tm) for sp, v in pairs)
            lnk_s = -(dh / tm - mp.fsum(v * fm.s_r(sp, tm) for sp, v in pairs))
            out.agree(f"reaction_ln_kp {case} {t}", lnk, lnk_s)
            sck = mp.fsum(abs(v) * (fm.h_scale(sp, tm) + fm.s_scale(sp, tm)) for sp, v in pairs)
            out.value(Ident("reaction_ln_kp", case, inputs, "value"), lnk, sck, 32)
    out.error(
        "reaction_h_r", "short", "-", f"species={names(XY)};nu=1.0,-1.0;t=1000.0", "InvalidInput:nu"
    )
    out.error(
        "reaction_ln_kp",
        "t_out",
        "-",
        f"species={names(XY)};nu=-1.0,-0.5,1.0,0,0,0;t=7000.0",
        "OutOfRange:t",
    )


# ---- equilibrium rows ----

MIXTURES_B = {
    "xy_stoich": (XY, ["X", "Y"], [2.0, 1.0]),
    "xy_lean": (XY, ["X", "Y"], [2.0, 2.0]),
    "xy_rich": (XY, ["X", "Y"], [2.0, 0.5]),
    "xyz_air": (XYZ, ["X", "Y", "Z"], [2.0, 1.0, 7.52]),
    "xyz_trace": (XYZ, ["X", "Y", "Z"], [2.0, 1.0, 1e-6]),
}
TP_POINTS = [
    (1500.0, 1.0),
    (2500.0, 0.01),
    (2500.0, 1.0),
    (2500.0, 100.0),
    (3500.0, 1.0),
    (5000.0, 0.1),
]


def eq_rows(
    out: Out, key: Ident, sel: list[str], n_os: tuple[list[mpf], list[mpf]], x: list[float] | None
) -> None:
    """Value rows of the moles of an equilibrium result (key: function, case, inputs)."""
    function, case, inputs = key[:3]
    n_o, n_s = n_os
    tot = mp.fsum(n_o)
    for j, name in enumerate(sel):
        out.agree(f"{function} {case} {name}", n_o[j], n_s[j], mpf("1e-20"))
        out.value(
            Ident(function, case, inputs, f"n:{name}"),
            n_o[j],
            tol_scale(out.typ, n_o[j], tot),
            1,
            Opt(x=None if x is None else x[j], unit="tol"),
        )
    out.value(
        Ident(function, case, inputs, "n_total"), tot, tol_scale(out.typ, tot), 1, Opt(unit="tol")
    )


def route_x_tp(
    sps: list[dict], a: list[list[mpf]], b: list[float], t: float, p: float
) -> list[float] | None:
    """Route X: scipy.optimize.root of the element-potential equations in float64."""
    ne = len(b)
    g = np.array([float(fm.g_rt(sp, mpf(t))) for sp in sps])
    am = np.array([[float(v) for v in row] for row in a])
    bv = np.array(b)

    def eqs(v: Sequence[float]) -> Iterable[float]:
        n = np.exp(v[ne] - g - math.log(p) + am.T @ v[:ne])
        return np.append(np.log(am @ n) - np.log(bv), math.log(n.sum()) - v[ne])

    for start in (0.0, -5.0, 5.0, -10.0):
        v0 = np.append(np.full(ne, start), 0.0)
        sol = optimize.root(eqs, v0, method="lm")
        if sol.success:
            v = sol.x
            return list(np.exp(v[ne] - g - math.log(p) + am.T @ v[:ne]))
    return None


def row_equilibrium_tp(out: Out, sps: dict[str, dict]) -> None:
    """Rows of equilibrium_tp and equilibrium_work_len."""
    for case, (sel, els, b0) in MIXTURES_B.items():
        lst_sp = [sps[s] for s in sel]
        b = [rnd(v, out.typ) for v in b0]
        a = fm.formula_matrix(lst_sp, els)
        points = TP_POINTS if case != "xyz_trace" else [(2500.0, 1.0), (3500.0, 10.0)]
        if case == "xy_stoich":
            points = [*points, (1000.0, 1.0)]
        for t0, p0 in grid(points):
            t, p = rnd(t0, out.typ), rnd(p0, out.typ)
            n_os = fm.eq_tp(fm.Problem(lst_sp, a, [mpf(v) for v in b]), mpf(t), mpf(p))
            inputs = (
                f"species={names(sel)};elements={','.join(els)};b={lst(b)};t={fmt(t)};"
                f"p_ratio={fmt(p)}"
            )
            eq_rows(
                out,
                Ident("equilibrium_tp", case, inputs),
                sel,
                n_os,
                route_x_tp(lst_sp, a, b, t, p),
            )
    base = f"species={names(XY)};elements=X,Y;b=2.0,1.0"
    for variant, inputs, err in (
        ("-", f"{base};t=2500.0;p_ratio=0.0", "InvalidInput:p_ratio"),
        ("-", f"{base};t=7000.0;p_ratio=1.0", "OutOfRange:t"),
        ("-", f"{base};t=nan;p_ratio=1.0", "InvalidInput:t"),
        (
            "-",
            f"species={names(XY)};elements=X,Y;b=2.0,-1.0;t=2500.0;p_ratio=1.0",
            "InvalidInput:b",
        ),
        ("-", f"species={names(XY)};elements=X,Y;b=0.0,0.0;t=2500.0;p_ratio=1.0", "InvalidInput:b"),
        ("-", f"species={names(XY)};elements=X,Y,Z;b=2.0,1.0,1.0;t=2500.0;p_ratio=1.0", "Singular"),
        ("short_work", f"{base};t=2500.0;p_ratio=1.0", "InvalidInput:work"),
        ("short_n", f"{base};t=2500.0;p_ratio=1.0", "InvalidInput:n"),
        ("max_iter_1", f"{base};t=2500.0;p_ratio=1.0", "NoConvergence"),
        ("short_formula", f"{base};t=2500.0;p_ratio=1.0", "InvalidInput:formula"),
    ):
        out.error("equilibrium_tp", "errors", variant, inputs, err)
    for e, s in grid(((1, 1), (2, 6), (3, 8), (5, 40))):
        v = mpf((e + 1) * (e + 2) + 2 * s)
        out.value(
            Ident("equilibrium_work_len", f"e{e}s{s}", f"n_elements={e};n_species={s}", "value"),
            v,
            v,
            16,
        )


def reactant_h(sps: dict[str, dict], b: list[float], els: list[str], t: mpf) -> mpf:
    """Return H/R of the reactants X2, Y2, Z2 that give the element totals b at t."""
    out = mpf(0)
    for e, v in zip(els, b, strict=True):
        out += mpf(v) / 2 * t * fm.h_rt(sps[e + "2"], t)
    return out


def row_equilibrium_xp(out: Out, sps: dict[str, dict]) -> None:
    """Rows of equilibrium_hp and equilibrium_sp."""
    cases = [
        ("xy_stoich", 1.0),
        ("xy_stoich", 20.0),
        ("xy_lean", 1.0),
        ("xy_rich", 5.0),
        ("xyz_air", 1.0),
    ]
    for case, p0 in grid_runs(cases):
        sel, els, b0 = MIXTURES_B[case]
        lst_sp = [sps[s] for s in sel]
        b = [rnd(v, out.typ) for v in b0]
        bm = [mpf(v) for v in b]
        a = fm.formula_matrix(lst_sp, els)
        p = rnd(p0, out.typ)
        h = rnd(reactant_h(sps, b, els, fm.T_REF), out.typ)
        t_o, n_o, t_s, n_s = fm.eq_xp(fm.Problem(lst_sp, a, bm), mpf(h), mpf(p), "h")
        out.agree(f"equilibrium_hp {case} t", t_o, t_s, mpf("1e-20"))
        inputs = (
            f"species={names(sel)};elements={','.join(els)};b={lst(b)};h_r={fmt(h)};"
            f"p_ratio={fmt(p)}"
        )
        out.value(
            Ident("equilibrium_hp", f"{case}@{p0}", inputs, "t"),
            t_o,
            tol_scale(out.typ, t_o),
            1,
            Opt(unit="tol"),
        )
        eq_rows(out, Ident("equilibrium_hp", f"{case}@{p0}", inputs), sel, (n_o, n_s), None)
        if case in ("xy_stoich", "xyz_air") and p0 == 1.0:
            s = rnd(fm.mix_s(lst_sp, n_o, t_o, mpf(p)), out.typ)
            p2 = rnd(p0 / 10, out.typ)
            t_o, n_o, t_s, n_s = fm.eq_xp(fm.Problem(lst_sp, a, bm), mpf(s), mpf(p2), "s")
            out.agree(f"equilibrium_sp {case} t", t_o, t_s, mpf("1e-20"))
            inputs = (
                f"species={names(sel)};elements={','.join(els)};b={lst(b)};"
                f"s_r={fmt(s)};p_ratio={fmt(p2)}"
            )
            out.value(
                Ident("equilibrium_sp", case, inputs, "t"),
                t_o,
                tol_scale(out.typ, t_o),
                1,
                Opt(unit="tol"),
            )
            eq_rows(out, Ident("equilibrium_sp", case, inputs), sel, (n_o, n_s), None)
    base = f"species={names(XY)};elements=X,Y;b=2.0,1.0"
    out.error("equilibrium_hp", "h_high", "-", f"{base};h_r=1e9;p_ratio=1.0", "NoSolution")
    out.error("equilibrium_hp", "h_nan", "-", f"{base};h_r=nan;p_ratio=1.0", "InvalidInput:h_r")
    out.error("equilibrium_sp", "s_high", "-", f"{base};s_r=1e6;p_ratio=1.0", "NoSolution")
    out.error(
        "equilibrium_sp", "p_zero", "-", f"{base};s_r=40.0;p_ratio=0.0", "InvalidInput:p_ratio"
    )


# ---- flame row: constant-pressure and constant-volume flame temperature ----

FLAMES = {
    "xy_stoich": (XY, [2.0, 1.0, 0, 0, 0, 0], [0, 0, 2.0, 0, 0, 0]),
    "xy_lean": (XY, [2.0, 2.0, 0, 0, 0, 0], [0, 1.0, 2.0, 0, 0, 0]),
    "xy_rich": (XY, [2.0, 0.5, 0, 0, 0, 0], [1.0, 0, 1.0, 0, 0, 0]),
    "xyz_air": (XYZ, [2.0, 1.0, 0, 0, 0, 0, 3.76, 0], [0, 0, 2.0, 0, 0, 0, 3.76, 0]),
}


def row_flame(out: Out, sps: dict[str, dict]) -> None:
    """Rows of mixture_u_r, flame_temperature_hp, flame_temperature_uv, explosion ratio."""
    for case, (sel, r0, p0) in FLAMES.items():
        lst_sp = [sps[s] for s in sel]
        r = [rnd(v, out.typ) for v in r0]
        pr = [rnd(v, out.typ) for v in p0]
        rm, pm = [mpf(v) for v in r], [mpf(v) for v in pr]
        lo, hi = fm.common_range(lst_sp)
        for t0 in grid((298.15, 600.0)):
            t = rnd(t0, out.typ)
            tm = mpf(t)
            inputs = (
                f"species={names(sel)};reactants={lst(r)};t_reactants={fmt(t)};products={lst(pr)}"
            )
            h_r = fm.mix_h(lst_sp, rm, tm)

            def fh(x: mpf, pm: list = pm, lst_sp: list = lst_sp, h_r: mpf = h_r) -> mpf:
                return fm.mix_h(lst_sp, pm, x) - h_r

            to = fm.secant_root(fh, lo, hi)
            out.agree(f"flame hp {case}", to, fm.bisect(fh, lo, hi, mpf("1e-35")), mpf("1e-30"))
            cp = fm.mix_cp(lst_sp, pm, to)
            hs = tm * mp.fsum(v * fm.h_scale(sp, tm) for sp, v in zip(lst_sp, rm, strict=True))
            hs += to * mp.fsum(v * fm.h_scale(sp, to) for sp, v in zip(lst_sp, pm, strict=True))
            out.value(Ident("flame_temperature_hp", case, inputs, "t"), to, to + hs / cp, 32)
            u_r = h_r - mp.fsum(rm) * tm

            def fu(x: mpf, pm: list = pm, lst_sp: list = lst_sp, u_r: mpf = u_r) -> mpf:
                return fm.mix_h(lst_sp, pm, x) - mp.fsum(pm) * x - u_r

            to = fm.secant_root(fu, lo, hi)
            out.agree(f"flame uv {case}", to, fm.bisect(fu, lo, hi, mpf("1e-35")), mpf("1e-30"))
            cv = fm.mix_cp(lst_sp, pm, to) - mp.fsum(pm)
            hs2 = hs + mp.fsum(rm) * tm + mp.fsum(pm) * to
            out.value(Ident("flame_temperature_uv", case, inputs, "t"), to, to + hs2 / cv, 32)
            t_uv = rnd(to, out.typ)
            ratio = mp.fsum(pm) * mpf(t_uv) / (mp.fsum(rm) * tm)
            out.value(
                Ident(
                    "explosion_pressure_ratio",
                    case,
                    f"reactants={lst(r)};t_reactants={fmt(t)};products={lst(pr)};"
                    f"t_products={fmt(t_uv)}",
                    "value",
                ),
                ratio,
                4 * ratio,
                16,
            )
            uo = fm.mix_h(lst_sp, rm, tm) - mp.fsum(rm) * tm
            out.value(
                Ident("mixture_u_r", case, f"species={names(sel)};n={lst(r)};t={fmt(t)}", "value"),
                uo,
                hs + mp.fsum(rm) * tm,
                32,
            )
    sel, r, pr = FLAMES["xy_stoich"]
    base = f"species={names(sel)};reactants={lst(r)}"
    out.error(
        "flame_temperature_hp",
        "t_r_out",
        "-",
        f"{base};t_reactants=100.0;products={lst(pr)}",
        "OutOfRange:t_reactants",
    )
    out.error(
        "flame_temperature_hp",
        "short_products",
        "-",
        f"{base};t_reactants=298.15;products=0,0,2.0",
        "InvalidInput:products",
    )
    out.error(
        "flame_temperature_uv",
        "neg_products",
        "-",
        f"{base};t_reactants=298.15;products=0,0,-2.0,0,0,0",
        "InvalidInput:products",
    )
    out.error(
        "explosion_pressure_ratio",
        "t_zero",
        "-",
        f"reactants={lst(r)};t_reactants=0.0;products={lst(pr)};t_products=3000.0",
        "InvalidInput:t_reactants",
    )
    out.error(
        "mixture_u_r", "t_out", "-", f"species={names(sel)};n={lst(r)};t=7000.0", "OutOfRange:t"
    )


# ---- constant-gamma rocket relations ----


def cond(f: Callable[..., mpf], args: list[mpf]) -> mpf:
    """Return |f| + sum |a_i df/da_i| (the condition scale of a closed form)."""
    o = f(*args)
    total = abs(o)
    for i in range(len(args)):
        if args[i] == 0:
            continue

        def part(v: mpf, i: int = i) -> mpf:
            w = args.copy()
            w[i] = v
            return f(*w)

        total += abs(args[i] * mp.diff(part, args[i]))
    return total


def mach_rows(out: Out, g0: float, g: float) -> None:
    """Rows of mach_from_area_ratio for one ratio of heat capacities."""
    gm = mpf(g)
    for e0 in grid((1.0, 1.0001, 1.5, 4.0, 50.0, 400.0)):
        for sup in (True, False):
            if e0 == 1.0 and not sup:
                continue
            eps = rnd(e0, out.typ)
            o, s = fm.mach_from_area(gm, mpf(eps), supersonic=sup)
            out.agree(f"mach {g} {eps}", o, s, mpf("1e-20"))
            if e0 == 1.0:
                sc = 1 + 4 / mp.sqrt(out_eps(out.typ))
            else:
                dm = 1 / mp.diff(lambda x, gm=gm: fm.area_from_mach(gm, x), o)
                sc = abs(o) + abs(mpf(eps) * dm)
            out.value(
                Ident(
                    "mach_from_area_ratio",
                    f"g{g0}",
                    f"gamma={fmt(g)};area_ratio={fmt(eps)};supersonic={int(sup)}",
                    "value",
                ),
                o,
                sc,
                32,
            )


def row_rocket_gamma(out: Out) -> None:
    """Rows of the constant-gamma rocket functions."""
    gammas = [1.0001, 1.15, 1.2, 1.4, 1.67]
    for g0 in grid(gammas):
        g = rnd(g0, out.typ)
        gm = mpf(g)
        for r0, t0 in grid(((461.5, 3000.0), (287.0, 1500.0))):
            r, t = rnd(r0, out.typ), rnd(t0, out.typ)
            args = [gm, mpf(r), mpf(t)]
            o = fm.cstar_gamma(*args)
            out.agree(f"cstar {g}", o, fm.cstar_gamma_s(*args))
            out.value(
                Ident(
                    "characteristic_velocity",
                    f"g{g0}",
                    f"gamma={fmt(g)};r_specific={fmt(r)};t_c={fmt(t)}",
                    "value",
                ),
                o,
                cond(fm.cstar_gamma, args),
                32,
            )
        for m0 in grid((0.01, 0.5, 0.99, 1.0, 1.01, 2.0, 5.0, 20.0)):
            mach = rnd(m0, out.typ)
            args = [gm, mpf(mach)]
            o = fm.area_from_mach(*args)
            out.agree(f"area {g} {mach}", o, fm.area_from_mach_s(*args))
            inputs = f"gamma={fmt(g)};mach={fmt(mach)}"
            out.value(
                Ident("area_ratio_from_mach", f"g{g0}", inputs, "value"),
                o,
                cond(fm.area_from_mach, args),
                32,
            )
            o = fm.pressure_from_mach(*args)
            out.value(
                Ident("pressure_ratio_from_mach", f"g{g0}", inputs, "value"),
                o,
                cond(fm.pressure_from_mach, args),
                32,
            )
        mach_rows(out, g0, g)
        for pe0 in grid((0.5, 0.01, 1e-4)):
            pe = rnd(pe0, out.typ)
            args = [gm, mpf(rnd(461.5, out.typ)), mpf(rnd(3000.0, out.typ)), mpf(pe)]
            o = fm.exhaust_velocity(*args)
            out.agree(f"ue {g} {pe}", o, fm.exhaust_velocity_s(*args))
            out.value(
                Ident(
                    "exhaust_velocity",
                    f"g{g0}",
                    f"gamma={fmt(g)};r_specific={fmt(float(args[1]))};"
                    f"t_c={fmt(float(args[2]))};pe_pc={fmt(pe)}",
                    "value",
                ),
                o,
                cond(fm.exhaust_velocity, args),
                32,
            )
            for pa0, e0 in grid(((0.0, 10.0), (pe0, 20.0), (0.001, 60.0))):
                pa, eps = rnd(pa0, out.typ), rnd(e0, out.typ)
                args = [gm, mpf(pe), mpf(pa), mpf(eps)]
                o = fm.thrust_coefficient(*args)
                out.agree(f"cf {g} {pe}", o, fm.thrust_coefficient_s(*args))
                out.value(
                    Ident(
                        "thrust_coefficient",
                        f"g{g0}",
                        f"gamma={fmt(g)};pe_pc={fmt(pe)};pa_pc={fmt(pa)};area_ratio={fmt(eps)}",
                        "value",
                    ),
                    o,
                    cond(fm.thrust_coefficient, args),
                    32,
                )
    for func, inputs, err in (
        ("characteristic_velocity", "gamma=1.0;r_specific=287.0;t_c=3000.0", "InvalidInput:gamma"),
        (
            "characteristic_velocity",
            "gamma=1.4;r_specific=0.0;t_c=3000.0",
            "InvalidInput:r_specific",
        ),
        ("area_ratio_from_mach", "gamma=1.4;mach=0.0", "InvalidInput:mach"),
        ("pressure_ratio_from_mach", "gamma=0.9;mach=1.0", "InvalidInput:gamma"),
        (
            "mach_from_area_ratio",
            "gamma=1.4;area_ratio=0.5;supersonic=1",
            "InvalidInput:area_ratio",
        ),
        (
            "exhaust_velocity",
            "gamma=1.4;r_specific=287.0;t_c=3000.0;pe_pc=1.5",
            "InvalidInput:pe_pc",
        ),
        (
            "thrust_coefficient",
            "gamma=1.4;pe_pc=0.01;pa_pc=-0.1;area_ratio=10.0",
            "InvalidInput:pa_pc",
        ),
        (
            "thrust_coefficient",
            "gamma=1.4;pe_pc=0.01;pa_pc=0.0;area_ratio=0.5",
            "InvalidInput:area_ratio",
        ),
    ):
        out.error(func, "errors", "-", inputs, err)


def out_eps(typ: str) -> mpf:
    """Return the machine epsilon of the type."""
    return mpf(2) ** (-52 if typ == "f64" else -23)


# ---- rocket expansions ----


def rocket_rows(out: Out, ident: Ident, o: dict, s: dict) -> None:
    """Value rows of a rocket result (routes O and S compared first)."""
    function, case, inputs = ident[:3]
    for key, v in o.items():
        lim = mpf("1e-9") if key in ("t_throat", "pt_pc") else mpf("1e-18")
        out.agree(f"{function} {case} {key}", v, s[key], lim)
        if key in ("t_throat", "pt_pc"):
            sc = mpf(TOL_THROAT[out.typ]) * abs(v)
        else:
            sc = tol_scale(out.typ, v)
        out.value(Ident(function, case, inputs, key), v, sc, 1, Opt(unit="tol"))


def row_rocket_frozen(out: Out, sps: dict[str, dict]) -> None:
    """Rows of frozen_gamma, frozen_sound_speed and rocket_frozen."""
    chambers = {
        "xy_3500": (XY, [0.47, 0.15, 1.42, 0.38, 0.33, 0.1], 3500.0),
        "xyz_2400": (XYZ, [0.05, 0.01, 1.9, 0.08, 0.01, 0.005, 3.75, 0.02], 2400.0),
    }
    for case, (sel, n0, t0) in chambers.items():
        lst_sp = [sps[s] for s in sel]
        n = [rnd(v, out.typ) for v in n0]
        nm = [mpf(v) for v in n]
        mm = [rnd(sps[s]["molar_mass"], out.typ) for s in sel]
        for tt in grid((300.0, 1200.0, t0)):
            t = rnd(tt, out.typ)
            g = fm.frozen_gamma(lst_sp, nm, mpf(t))
            out.value(
                Ident("frozen_gamma", case, f"species={names(sel)};n={lst(n)};t={fmt(t)}", "value"),
                g,
                64 * g,
                32,
            )
            a = fm.frozen_sound(lst_sp, nm, mpf(t))
            out.value(
                Ident(
                    "frozen_sound_speed",
                    case,
                    f"species={names(sel)};n={lst(n)};molar_mass={lst(mm)};t={fmt(t)}",
                    "value",
                ),
                a,
                64 * a,
                32,
            )
        t = rnd(t0, out.typ)
        for pc0 in grid((10.0, 68.0, 1000.0)):
            pc_pe = rnd(pc0, out.typ)
            o, s = fm.rocket_frozen(lst_sp, nm, mpf(t), mpf(pc_pe))
            rocket_rows(
                out,
                Ident(
                    "rocket_frozen",
                    f"{case}/{pc0}",
                    f"species={names(sel)};n={lst(n)};molar_mass={lst(mm)};t_c={fmt(t)};"
                    f"pc_pe={fmt(pc_pe)}",
                ),
                o,
                s,
            )
    sel, n0, _ = chambers["xy_3500"]
    mm = [sps[s]["molar_mass"] for s in sel]
    base = f"species={names(sel)};n={lst(n0)};molar_mass={lst(mm)}"
    out.error(
        "rocket_frozen", "pc_pe_low", "-", f"{base};t_c=3500.0;pc_pe=1.5", "InvalidInput:pc_pe"
    )
    out.error("rocket_frozen", "t_c_out", "-", f"{base};t_c=7000.0;pc_pe=10.0", "OutOfRange:t_c")
    out.error(
        "frozen_sound_speed",
        "mass_zero",
        "-",
        f"species={names(sel)};n={lst(n0)};molar_mass=0,0,0,0,0,0;t=1000.0",
        "InvalidInput:molar_mass",
    )


def row_rocket_shifting(out: Out, sps: dict[str, dict]) -> None:
    """Rows of rocket_shifting."""
    cases = [("xy_stoich", 20.0, 68.0), ("xy_rich", 50.0, 200.0)]
    if out.typ == "f64":
        cases.append(("xyz_air", 10.0, 10.0))
    for case, pc0, pe0 in grid_runs(cases):
        sel, els, b0 = MIXTURES_B[case]
        lst_sp = [sps[s] for s in sel]
        b = [rnd(v, out.typ) for v in b0]
        a = fm.formula_matrix(lst_sp, els)
        h = rnd(reactant_h(sps, b, els, fm.T_REF), out.typ)
        pc, pc_pe = rnd(pc0, out.typ), rnd(pe0, out.typ)
        mm = [rnd(sps[s]["molar_mass"], out.typ) for s in sel]
        o, s = fm.rocket_shifting(
            fm.Problem(lst_sp, a, [mpf(v) for v in b]), mpf(h), mpf(pc), mpf(pc_pe)
        )
        rocket_rows(
            out,
            Ident(
                "rocket_shifting",
                f"{case}/{pc0}/{pe0}",
                f"species={names(sel)};elements={','.join(els)};b={lst(b)};"
                f"molar_mass={lst(mm)};h_r={fmt(h)};pc_ratio={fmt(pc)};pc_pe={fmt(pc_pe)}",
            ),
            o,
            s,
        )
    sel, els, b0 = MIXTURES_B["xy_stoich"]
    mm = [sps[s]["molar_mass"] for s in sel]
    base = f"species={names(sel)};elements=X,Y;b=2.0,1.0;molar_mass={lst(mm)}"
    out.error(
        "rocket_shifting",
        "pc_pe_low",
        "-",
        f"{base};h_r=-50.0;pc_ratio=20.0;pc_pe=1.0",
        "InvalidInput:pc_pe",
    )
    out.error(
        "rocket_shifting", "h_high", "-", f"{base};h_r=1e9;pc_ratio=20.0;pc_pe=10.0", "NoSolution"
    )


# ---- writing ----


def build(typ: str) -> Out:
    """Return all rows of one fixture file."""
    out = Out(typ)
    sps = species_of(typ)
    mp.mp.dps = DPS
    seed_nasa7(out, sps)
    seed_solve(out)
    seed_mixture(out, sps)
    seed_temperature(out, sps)
    seed_nasa9(out, sps)
    row_reaction(out, sps)
    row_equilibrium_tp(out, sps)
    row_equilibrium_xp(out, sps)
    row_flame(out, sps)
    row_rocket_gamma(out)
    row_rocket_frozen(out, sps)
    mp.mp.dps = DPS_ROCKET
    row_rocket_shifting(out, sps)
    mp.mp.dps = DPS
    return out


def header(typ: str, out: Out, date: str) -> list[str]:
    """Return the header lines of a fixture file."""
    rel, ab = TOL[typ]
    counts: dict[str, int] = {}
    for r in out.rows:
        counts[r[0]] = counts.get(r[0], 0) + 1
    gen = (
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python "
        f"{platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}; "
        f"scipy {scipy.__version__}; date {date}"
    )
    if _RUN["density"] > 1:
        gen += f"; density {_RUN['density']}"
    file_ = (
        f"# file: {typ} values of every function of the plan; {len(out.rows)} rows; the "
        f"inputs and the species coefficients of tests/fixtures/species.tsv rounded to "
        f"{typ}; the species are synthetic (elements X, Y, Z), not the data of a real "
        "substance"
    )
    cols = (
        "# columns: function case variant inputs index error o o_dec unit scale k x. "
        "inputs: key=value pairs separated by ';' (lists by ','). variant: '-' or the "
        "change that the test makes to the inputs before the call (an error row). index: "
        "the output that the row checks ('value', 't', 'n:<species>', 'n_total', 'x:<i>', "
        "'b:<element>', or a field of Rocket)"
    )
    err = (
        "# error: '-' or the error that the function must return (InvalidInput:<name>, "
        "OutOfRange:<name>, NoSolution, NoConvergence, Singular). o: route O as the "
        f"nearest float64; o_dec: 30 digits; mpmath {mp.__version__} at {DPS} digits "
        f"({DPS_ROCKET} for rocket_shifting)"
    )
    check = (
        "# check: |y - o| <= k * u * scale; unit eps: u = the machine epsilon of the "
        "type, scale = the rounding or condition scale of the formula; unit tol: u = 1, "
        f"scale = {rel} |o| + {ab} ref (ref = the total moles for n:<species>, else 0), "
        "k = 1; the throat outputs t_throat and pt_pc of the rocket functions: scale = "
        f"{TOL_THROAT[typ]} |o|"
    )
    xline = (
        "# x (route X): numpy.linalg.solve (solve_dense) and scipy.optimize.root (lm) of "
        "the element-potential equations in log form (equilibrium_tp), float64; check "
        "|y - x| <= k * u * scale + |x - o|; '-': none or dropped (farther than 1e-6 |o| "
        "from o)"
    )
    xline += f"; value rows outside the normal range of {typ} are not written ({out.overflow} here)"
    per = ", ".join(f"{k} {v}" for k, v in sorted(counts.items()))
    return [
        gen,
        file_,
        cols,
        err,
        check,
        xline,
        f"# largest relative difference of routes O and S: {mp.nstr(out.worst_os, 3)}",
        f"# rows per function: {per}",
    ]


def write_species(path: pathlib.Path, date: str) -> int:
    """Write the species table (f64 coefficients) and return its data rows."""
    sps = fm.all_species()
    about = (
        "# synthetic species of the test chemistry (elements X, Y, Z; molar masses "
        "X 0.001, Y 0.016, Z 0.014 kg/mol): heat-capacity shapes chosen in "
        "tools/oracle/formulas.py, h and s anchored at 298.15 K, continuous at the "
        "interval bounds before rounding; not the data of a real substance"
    )
    cols = (
        "# columns: name kind formula molar_mass t coef. kind nasa7: t = t_low,t_mid,"
        "t_high; coef = the 7 low coefficients | the 7 high coefficients. kind nasa9: "
        "t = the interval bounds; coef = 9 coefficients (a1..a7, b1, b2) per interval, "
        "intervals separated by '|'"
    )
    gen = f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}"
    if _RUN["density"] > 1:
        gen += f"; density {_RUN['density']}"
    lines = [gen, about, cols, "name\tkind\tformula\tmolar_mass\tt\tcoef"]
    for sp in sps:
        formula = ",".join(f"{e}:{k}" for e, k in sp["formula"].items())
        coef = "|".join(lst(row) for row in sp["coef"])
        lines.append(
            f"{sp['name']}\t{sp['kind']}\t{formula}\t{fmt(sp['molar_mass'])}\t"
            f"{lst(sp['t'])}\t{coef}"
        )
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return len(sps)


def sha(path: pathlib.Path) -> str:
    """Return the sha256 of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def _rel(path: pathlib.Path) -> str:
    """Return the MANIFEST path of a written file."""
    if path.parent.resolve() == FIX.resolve():
        return f"tests/fixtures/{path.name}"
    try:
        return path.resolve().relative_to(ROOT).as_posix()
    except ValueError:
        return path.as_posix()


def _output_dir(
    parser: argparse.ArgumentParser, density: int, out: pathlib.Path | None
) -> pathlib.Path:
    """Return the output folder. Density above 1 cannot write tests/fixtures."""
    if density < 1:
        parser.error("--density must be an integer >= 1")
    if density > 1 and out is None:
        parser.error("--out is required when --density is greater than 1")
    dest = FIX if out is None else out
    got = dest.resolve()
    fix = FIX.resolve()
    if got == ROOT:
        parser.error("--out must be a folder, not the repository root")
    if density > 1 and (got == fix or fix in got.parents):
        parser.error("--out must not be tests/fixtures when --density is greater than 1")
    if density == 1 and fix in got.parents:
        parser.error("--out must not be inside tests/fixtures")
    return dest


def main() -> None:
    """Make every fixture file and the MANIFEST."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    parser.add_argument(
        "--density", type=int, default=1, help="multiply each sample grid by K (default 1)"
    )
    parser.add_argument(
        "--out", type=pathlib.Path, help="output folder; required when --density is above 1"
    )
    args = parser.parse_args()
    dest = _output_dir(parser, args.density, args.out)
    _RUN["density"] = args.density
    dest.mkdir(parents=True, exist_ok=True)
    first = (
        "# sha256 of each fixture file and of the generator sources; rows = data rows "
        "(0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by "
        "tools/check_fixtures.py."
    )
    manifest = [first]
    species = dest / "species.tsv"
    n = write_species(species, args.date)
    manifest.append(f"{sha(species)}  {n}  {_rel(species)}")
    for typ, name in (("f64", "cases.tsv"), ("f32", "cases_f32.tsv")):
        out = build(typ)
        lines = [*header(typ, out, args.date), "\t".join(COLUMNS)]
        lines += ["\t".join(r) for r in out.rows]
        path = dest / name
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")
        manifest.append(f"{sha(path)}  {len(out.rows)}  {_rel(path)}")
        shown = f" density {args.density}" if args.density > 1 else ""
        print(f"{name}: {len(out.rows)} rows{shown}; O-S {mp.nstr(out.worst_os, 3)}")
    manifest += [
        f"{sha(ROOT / rel)}  0  {rel}"
        for rel in ("tools/oracle/formulas.py", "tools/oracle/gen_fixtures.py")
    ]
    (dest / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
