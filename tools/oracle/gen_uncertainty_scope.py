"""Writes docs/uncertainty-scope.md: the public functions, the input limits and the seams.

Run from the repository root:  python3 -I tools/oracle/gen_uncertainty_scope.py
It needs mpmath (50 digits). The function list is read from src/*.rs; the limits and the seams
were read from the checks and the branches in src/. The steps and the slopes are computed here
with mpmath, from formulas written in this file (they do not call the crate).
Never edit the output by hand: run this script again.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path
from typing import TYPE_CHECKING, NamedTuple

if TYPE_CHECKING:
    from collections.abc import Callable

    from mpmath.ctx_mp_python import _mpf as MPFloat

import mpmath
from mpmath import exp, log, log10, mp, mpf, sqrt

mp.dps = 50
TROE_A = mpf("0.6")
TROE_T3 = mpf(100)
TROE_T1 = mpf(2000)
SRI_A = mpf("0.5")
SRI_B = mpf(300)
SRI_C = mpf(1200)
SRI_D = mpf(1)
SRI_E = mpf("0.1")
SD_FRACTION = mpf("0.05")  # typical std_dev: 5 % of the result at the typical point
RULE = mpf("0.01")  # corner when the step is at most 1 % of the typical std_dev

# ---------------------------------------------------------------- scope of each public function

LIMITS = {
    "falloff_rate_lindemann": "k0 > 0, kinf > 0 (finite); m finite and >= 0; result finite",
    "falloff_rate_troe": (
        "as lindemann; t > 0; a finite; t3 > 0; t1 > 0; optional t2 finite; Fcent finite and > 0"
    ),
    "falloff_rate_sri": "as lindemann; t > 0; a, b, e finite; c > 0; d > 0; base finite and > 0",
    "arrhenius_rate": "a > 0; b, ea_r finite; t > 0; result finite",
    "reverse_rate_constant": "kf finite and >= 0; ln_kc finite; result finite",
    "cj_detonation": "gamma finite and > 1; q_rt finite and >= 0",
    "reflected_shock": "gamma finite and > 1; mach finite and >= 1",
    "characteristic_velocity": "gamma finite and > 1; r_specific > 0; t_c > 0",
    "thrust_coefficient": (
        "gamma finite and > 1; 0 < pe_pc <= 1; pa_pc finite and >= 0; area_ratio finite and >= 1"
    ),
    "exhaust_velocity": "gamma finite and > 1; r_specific > 0; t_c > 0; 0 < pe_pc <= 1",
    "area_ratio_from_mach": "gamma finite and > 1; mach > 0",
    "pressure_ratio_from_mach": "gamma finite and > 1; mach > 0",
    "mach_from_area_ratio": (
        "gamma finite and > 1; area_ratio finite and >= 1; supersonic is a flag (not a real number)"
    ),
    "normal_shock": "gamma finite and > 1; mach finite and >= 1",
    "mach_from_shock_pressure_ratio": "gamma finite and > 1; p2_p1 finite and >= 1",
}

ARRAYS = "takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers"
REASONS = {
    r".*_work_len": "exact integer function: sizes in, size out",
    r"batch_kernel|force_scalar_kernel": "helper: kernel name or kernel switch, no real input",
    r"nasa7_.*_batch": "batch function (arrays, SIMD kernel)",
    r"solve_dense": "takes arrays (matrix and right side), works in place",
    r"temperature_from_(enthalpy|entropy)|mixture_.*|reaction_.*|equilibrium_.*|flame_temperature_.*"
    r"|preheat_temperature_hp|explosion_pressure_ratio|rocket_(frozen|finite_area.*|shifting)"
    r"|frozen_.*|element_totals|stoichiometric_ratio|equivalence_ratio|rate_of_progress": ARRAYS,
}


def public_functions() -> list[tuple[str, str]]:
    """Name and module of each `pub fn` at column 0 of src/*.rs."""
    out = []
    for path in sorted(Path("src").glob("*.rs")):
        for line in path.read_text(encoding="utf-8").splitlines():
            m = re.match(r"pub (?:const )?fn (\w+)", line)
            if m:
                out.append((m.group(1), path.stem))
    return out


# Independent formulas evaluated with mpmath.
# Use the scalar base class for annotations; the public mpf constructor is context-dependent.


def lind_pr(k0: MPFloat, kinf: MPFloat, m: MPFloat) -> MPFloat:
    """Return the reduced pressure."""
    return k0 * m / kinf


def lindemann(k0: MPFloat, kinf: MPFloat, m: MPFloat) -> MPFloat:
    """Evaluate the Lindemann rate."""
    pr = lind_pr(k0, kinf, m)
    return kinf * pr / (1 + pr)


def troe(
    k0: MPFloat, kinf: MPFloat, m: MPFloat, t: MPFloat, *, t2: MPFloat | None = None
) -> MPFloat:
    """Evaluate the Troe rate with the typical coefficients."""
    a, t3, t1 = TROE_A, TROE_T3, TROE_T1
    pr = lind_pr(k0, kinf, m)
    fc = (1 - a) * exp(-t / t3) + a * exp(-t / t1)
    if t2 is not None:
        fc += exp(-t2 / t)
    lg_fc = log10(fc)
    x = log10(pr) - mpf("0.4") - mpf("0.67") * lg_fc
    n = mpf("0.75") - mpf("1.27") * lg_fc
    f1 = x / (n - mpf("0.14") * x)
    return lindemann(k0, kinf, m) * exp(log(fc) / (1 + f1 * f1))


def sri(k0: MPFloat, kinf: MPFloat, m: MPFloat, t: MPFloat) -> MPFloat:
    """Evaluate the SRI rate with the typical coefficients."""
    a, b, c, d, e = SRI_A, SRI_B, SRI_C, SRI_D, SRI_E
    lg = log10(lind_pr(k0, kinf, m))
    base = a * exp(-b / t) + exp(-t / c)
    return lindemann(k0, kinf, m) * d * base ** (1 / (1 + lg * lg)) * t**e


def area_ratio(g: MPFloat, mach: MPFloat) -> MPFloat:
    """Return the nozzle area ratio."""
    gm, gp = g - 1, g + 1
    return ((2 / gp) * (1 + gm / 2 * mach**2)) ** (gp / (2 * gm)) / mach


def mach_from_area(g: MPFloat, ar: MPFloat) -> MPFloat:
    """Supersonic root of A(M) = ar by Newton steps from a series start (mach >= 1)."""
    x = 1 + sqrt(4 * (ar - 1) / (g + 1)) + mpf("1e-30")
    for _ in range(80):
        step = (area_ratio(g, x) - ar) / mpmath.diff(lambda y: area_ratio(g, y), x)
        x -= step
        if abs(step) < mpf("1e-45"):
            break
    return x


def shock(g: MPFloat, m: MPFloat) -> list[MPFloat]:
    """Return downstream normal shock quantities."""
    gm, gp = g - 1, g + 1
    p = 1 + 2 * g / gp * (m * m - 1)
    dens = gp * m * m / (gm * m * m + 2)
    m2 = sqrt((1 + gm / 2 * m * m) / (g * m * m - gm / 2))
    return [m2, p, dens]


def shock_mach_from_p(g: MPFloat, p: MPFloat) -> MPFloat:
    """Invert the shock pressure ratio."""
    return sqrt(1 + (p - 1) * (g + 1) / (2 * g))


def reflected(g: MPFloat, m: MPFloat) -> list[MPFloat]:
    """Return reflected shock quantities."""
    q, b, h = 1 / m, 1 / g, (g - 1) / g
    d = ((m - 1) / m) * (1 + q)
    a = (1 + b) * d / sqrt((2 - h * q * q) * (h + 2 * b * q * q))
    mr = (a + sqrt(a * a + 4)) / 2
    jump = (mr - 1) * (mr + 1)
    return [mr, 1 + (2 / (1 + b)) * jump]


def cj(g: MPFloat, q: MPFloat) -> list[MPFloat]:
    """Return the detonation Mach number."""
    h = (g * g - 1) * q / (2 * g)
    return [sqrt(1 + h) + sqrt(h)]


def exhaust(g: MPFloat, r: MPFloat, tc: MPFloat, pe: MPFloat) -> MPFloat:
    """Return the exhaust velocity."""
    return sqrt(2 * g / (g - 1) * r * tc * (1 - pe ** ((g - 1) / g)))


def thrust(g: MPFloat, pe: MPFloat, pa: MPFloat, ar: MPFloat) -> MPFloat:
    """Return the thrust coefficient."""
    gm, gp = g - 1, g + 1
    return (
        sqrt(2 * g * g / gm * (2 / gp) ** (gp / gm) * (1 - pe ** (gm / g)))
        + (pe - pa) * ar
    )


# ---------------------------------------------------------------- seams

H1, H2, EPS = mpf("1e-12"), mpf("1e-20"), mpf("1e-40")


def slope(
    f: Callable[[MPFloat], MPFloat],
    x0: MPFloat,
    h: MPFloat,
    side: int,
    v0: MPFloat | None = None,
) -> MPFloat:
    """Estimate a one-sided slope."""
    v0 = f(x0) if v0 is None else v0
    return (f(x0 + side * h) - v0) / h * side


def fmt(x: MPFloat) -> str:
    """Format the value with eight significant digits."""
    return str(mpmath.nstr(x, 8))


class SeamPoint(NamedTuple):
    """Endpoint values and context for a one-sided seam calculation."""

    x0: MPFloat
    value_at_x0: MPFloat
    typical_value: MPFloat
    left: str
    note: str


def seam_row(
    name: str, where: str, f: Callable[[MPFloat], MPFloat], point: SeamPoint
) -> tuple[str, ...]:
    """Calculate a seam at the lower input limit."""
    x0, value_at_x0, typical_value, left, note = point
    step = abs(f(x0 + EPS) - value_at_x0)
    s1, s2 = slope(f, x0, H1, 1, value_at_x0), slope(f, x0, H2, 1, value_at_x0)
    unbounded = abs(s2) > 10 * abs(s1) and abs(s2) > 1e6
    right = "unbounded (grows as 1/sqrt(distance))" if unbounded else fmt(s2)
    sd = SD_FRACTION * abs(typical_value)
    verdict = "corner" if step <= RULE * sd else "jump"
    if unbounded and verdict == "corner":
        verdict = "corner (slope unbounded on the right)"
    return (name, where, fmt(step), left, right, fmt(sd), verdict, note)


def seams() -> list[tuple[str, ...]]:
    """Calculate the seam rows."""
    g = mpf("1.4")
    k0, kinf, m, t = mpf(1500), mpf(2000000), mpf(40), mpf(1000)
    rows = [
        seam_row(
            name,
            "m = 0 (the code returns 0)",
            f,
            point=SeamPoint(
                mpf(0),
                mpf(0),
                f(m),
                "outside the limits (m < 0 is an error)",
                "typical point m = 40",
            ),
        )
        for name, f in (
            ("falloff_rate_lindemann", lambda x: lindemann(k0, kinf, x)),
            ("falloff_rate_troe", lambda x: troe(k0, kinf, x, t)),
            ("falloff_rate_sri", lambda x: sri(k0, kinf, x, t)),
        )
    ]
    # Troe: with and without the optional t2 term.
    base = troe(k0, kinf, m, t)
    far = troe(k0, kinf, m, t, t2=mpf(10) ** 6)
    near = troe(k0, kinf, m, t, t2=mpf(5000))
    sd = SD_FRACTION * base
    rows.extend(
        (
            (
                "falloff_rate_troe",
                "t2 absent against t2 = 1e6 K",
                fmt(abs(far - base)),
                "same formula",
                "same formula",
                fmt(sd),
                "corner" if abs(far - base) <= RULE * sd else "jump",
                "t2 -> infinity removes the term",
            ),
            (
                "falloff_rate_troe",
                "t2 absent against t2 = 5000 K",
                fmt(abs(near - base)),
                "same formula",
                "same formula",
                fmt(sd),
                "corner" if abs(near - base) <= RULE * sd else "jump",
                "a caller choice, not a point on a real axis",
            ),
        )
    )
    # Rocket relations.
    rows.extend(
        (
            seam_row(
                "mach_from_area_ratio",
                "area_ratio = 1 (code returns 1)",
                lambda x: mach_from_area(g, x),
                point=SeamPoint(
                    mpf(1),
                    mpf(1),
                    mach_from_area(g, mpf(5)),
                    "outside the limits (area_ratio < 1 is an error)",
                    (
                        "typical point area_ratio = 5; supersonic branch (the "
                        "subsonic branch has the same value and a slope of the other "
                        "sign)"
                    ),
                ),
            ),
            seam_row(
                "normal_shock",
                "mach = 1, M2 (code returns 1)",
                lambda x: shock(g, x)[0],
                point=SeamPoint(
                    mpf(1),
                    mpf(1),
                    shock(g, mpf(2))[0],
                    "outside the limits (mach < 1 is an error)",
                    "typical point mach = 2",
                ),
            ),
            seam_row(
                "normal_shock",
                "mach = 1, p2/p1 (code returns 1)",
                lambda x: shock(g, x)[1],
                point=SeamPoint(
                    mpf(1),
                    mpf(1),
                    shock(g, mpf(2))[1],
                    "outside the limits (mach < 1 is an error)",
                    "typical point mach = 2",
                ),
            ),
            seam_row(
                "mach_from_shock_pressure_ratio",
                "p2_p1 = 1",
                lambda x: shock_mach_from_p(g, x),
                point=SeamPoint(
                    mpf(1),
                    mpf(1),
                    shock_mach_from_p(g, mpf(5)),
                    "outside the limits (p2_p1 < 1 is an error)",
                    "typical point p2_p1 = 5",
                ),
            ),
            seam_row(
                "reflected_shock",
                "mach = 1, Mr",
                lambda x: reflected(g, x)[0],
                point=SeamPoint(
                    mpf(1),
                    mpf(1),
                    reflected(g, mpf(2))[0],
                    "outside the limits (mach < 1 is an error)",
                    "typical point mach = 2",
                ),
            ),
            seam_row(
                "reflected_shock",
                "mach = 1, p5/p2",
                lambda x: reflected(g, x)[1],
                point=SeamPoint(
                    mpf(1),
                    mpf(1),
                    reflected(g, mpf(2))[1],
                    "outside the limits (mach < 1 is an error)",
                    "typical point mach = 2",
                ),
            ),
            seam_row(
                "cj_detonation",
                "q_rt = 0 (Mach 1)",
                lambda x: cj(g, x)[0],
                point=SeamPoint(
                    mpf(0),
                    mpf(1),
                    cj(g, mpf(10))[0],
                    "outside the limits (q_rt < 0 is an error)",
                    "typical point q_rt = 10",
                ),
            ),
        )
    )
    # Upper limit pe_pc = 1: the slope is on the left side.
    for name, f, typ in (
        (
            "exhaust_velocity",
            lambda x: exhaust(g, mpf(287), mpf(3200), x),
            exhaust(g, mpf(287), mpf(3200), mpf("0.01")),
        ),
        (
            "thrust_coefficient",
            lambda x: thrust(g, x, mpf("0.005"), mpf(10)),
            thrust(g, mpf("0.01"), mpf("0.005"), mpf(10)),
        ),
    ):
        v1 = f(mpf(1))
        step = abs(f(1 - EPS) - v1)
        s1 = slope(f, mpf(1), H1, -1)
        s2 = slope(f, mpf(1), H2, -1)
        unbounded = abs(s2) > 10 * abs(s1)
        sd = SD_FRACTION * abs(typ)
        verdict = "corner" if step <= RULE * sd else "jump"
        if unbounded and verdict == "corner":
            verdict = "corner (slope unbounded on the left)"
        rows.append(
            (
                name,
                "pe_pc = 1 (upper limit)",
                fmt(step),
                "unbounded (grows as 1/sqrt(distance))" if unbounded else fmt(s2),
                "outside the limits (pe_pc > 1 is an error)",
                fmt(sd),
                verdict,
                "typical point pe_pc = 0.01",
            )
        )

    # reverse_rate_constant at kf = 0
    def reverse_rate(x: MPFloat) -> MPFloat:
        return x * exp(mpf(-2))

    rows.append(
        seam_row(
            "reverse_rate_constant",
            "kf = 0",
            reverse_rate,
            point=SeamPoint(
                mpf(0),
                mpf(0),
                reverse_rate(mpf(1500)),
                "outside the limits (kf < 0 is an error)",
                "typical point kf = 1500, ln_kc = 2",
            ),
        )
    )
    return rows


NO_SEAM = (
    "arrhenius_rate",
    "characteristic_velocity",
    "area_ratio_from_mach",
    "pressure_ratio_from_mach",
)


def main() -> None:
    """Write the public function and seam tables."""
    fns = public_functions()
    lines = [
        "# Uncertain numbers: scope, limits and seams",
        "",
        (
            "<!-- Written by tools/oracle/gen_uncertainty_scope.py. Do "
            "not edit by hand: run the script again. -->"
        ),
        "",
        (
            "This page lists each public function of the library. A "
            "function is **in scope** for numbers"
        ),
        (
            "with an uncertainty when it takes real numbers (`f64` or "
            "`f32`) and returns a number or a small"
        ),
        (
            "record of numbers. It is **not in scope** when it is exact "
            "or integer, when it takes arrays or"
        ),
        "callbacks, when it is a batch or SIMD function, or when it is a helper.",
        "",
        (
            "A plain call must not change. "
            "`tests/plain_api_unchanged.rs` pins the signatures and the "
            "result"
        ),
        (
            "bits. `tests/uncertainty_scope.rs` checks that this table "
            "has each public function of `src/`."
        ),
        "",
        "## Public functions",
        "",
        "| Function | Module | Scope | Reason or limits |",
        "|---|---|---|---|",
    ]
    for name, module in fns:
        if name in LIMITS:
            lines.append(f"| `{name}` | {module} | in scope | {LIMITS[name]} |")
            continue
        for pattern, reason in REASONS.items():
            if re.fullmatch(pattern, name):
                lines.append(f"| `{name}` | {module} | not in scope | {reason} |")
                break
        else:
            sys.exit(f"gen_uncertainty_scope: no scope decision for {name}")
    lines += [
        "",
        "## Seams of the functions in scope",
        "",
        "A seam is a place where a formula, a table row, a clamp or a regime changes, or where the",
        (
            "limits end. The step is the difference between the value "
            "that the code gives at the seam and"
        ),
        (
            "the limit of the formula next to it. The slopes are "
            "one-sided, taken at a distance of 1e-20."
        ),
        (
            "All values are calculated with mpmath at 50 digits, from "
            "formulas in the script, with gamma"
        ),
        (
            "= 1.4 where a gas is needed. The typical std_dev is 5 % of "
            "the result at the typical point"
        ),
        (
            "named in the last column. By rule, the result is a corner "
            "when the step is at most 1 % of the"
        ),
        "typical std_dev, else a jump. The only rows marked jump are the choices of the caller (an",
        "optional argument given or not), not points on a real input axis.",
        "",
        (
            "| Function | Seam | Step | Slope on the lower side | Slope "
            "on the upper side | Typical std_dev | Result | Note |"
        ),
        "|---|---|---|---|---|---|---|---|",
    ]
    for name, where, step, left, right, sd, verdict, note in seams():
        lines.append(
            f"| `{name}` | {where} | {step} | {left} | {right} | {sd} | {verdict} | {note} |"
        )
    lines += [
        "",
        (
            "Functions in scope with no seam inside their limits (a "
            "smooth formula, no table, no clamp):"
        ),
        ", ".join(f"`{n}`" for n in NO_SEAM) + ".",
        "",
        (
            "The functions `falloff_rate_lindemann`, `falloff_rate_troe` "
            "and `falloff_rate_sri` return 0 at"
        ),
        "`m = 0` by a separate branch; the step above shows that this branch joins the formula.",
        (
            "`mach_from_area_ratio` returns 1 at `area_ratio = 1` by a "
            "separate branch, and finds the root by"
        ),
        "a search for the other values; the root is the same function on both sides of the branch.",
        "",
    ]
    Path("docs/uncertainty-scope.md").write_text("\n".join(lines), encoding="utf-8")


if __name__ == "__main__":
    main()
