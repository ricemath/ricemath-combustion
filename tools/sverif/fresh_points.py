"""Write fresh oracle points that are not in tests/fixtures/ or tests/data/ (SVERIF 2, D2 and D3).

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH] [--date YYYY-MM-DD]
The oracle comes from tools/oracle/ (mpmath, 40 digits); no reference value is typed here.
The upstream column holds the independent route X of tools/oracle/gen_normalshock.py (needs
numpy and scipy) for normal_shock, or `-`. With --upstream-src the path is put on sys.path
so that the upstream code of PROVENANCE.md can be imported by the oracle modules.
"""

from __future__ import annotations

import argparse
import importlib
import pathlib
import re
import struct
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]


def round_to(value: float, typ: str) -> float:
    """Round a float to f32 (struct) or keep f64."""
    if typ != "f32":
        return value
    try:
        return struct.unpack("<f", struct.pack("<f", value))[0]
    except OverflowError:
        return float("inf")


NUMBER = re.compile(r"[-+]?\d+\.?\d*(?:[eE][-+]?\d+)?")


def fixture_lines(function: str) -> list[set[float]]:
    """Return the set of floats of every fixture line that names the function."""
    out: list[set[float]] = []
    folders = [ROOT / "tests" / "fixtures", ROOT / "tests" / "data"]
    for path in [p for folder in folders for p in folder.glob("*.tsv")]:
        for line in path.read_text().splitlines():
            wanted = not line.startswith("#") and function in line
            out.extend([{float(n) for n in NUMBER.findall(line)}] if wanted else [])
    return out


def in_fixtures(held: list[set[float]], point: tuple[float, ...], typ: str) -> bool:
    """Tell whether one fixture line holds every input of the point (after rounding)."""
    return any(all(round_to(v, typ) in {round_to(h, typ) for h in line} for v in point)
               for line in held)


def inputs() -> dict[str, list[tuple[float, ...]]]:
    """Return the inputs: inside the range, near each end, each side of M = 1 and q = 0."""
    return {
        "cj_detonation": [(1.13, 0.5), (1.27, 3.7), (1.33, 55.0), (1.0001, 2.5),
                          (1.9, 1e-3), (1.27, 1e-12)],
        "normal_shock": [(1.13, 1.000123), (1.27, 1.37), (1.4, 3.3), (1.667, 7.7),
                         (1.27, 250.5)],
        "area_ratio_from_mach": [(1.17, 0.31), (1.17, 0.9987), (1.17, 1.0013),
                                 (1.31, 2.6), (1.31, 9.9)],
        "characteristic_velocity": [(1.17, 287.3, 3010.0), (1.23, 411.9, 2480.5),
                                    (1.61, 2077.1, 330.2)],
        "exhaust_velocity": [(1.17, 287.3, 3010.0, 0.0123), (1.23, 411.9, 2480.5, 0.5),
                             (1.31, 361.7, 3500.0, 0.99)],
        "mach_from_shock_pressure_ratio": [(1.13, 1.7), (1.27, 6.25), (1.4, 31.5),
                                           (1.667, 1.0003)],
        "arrhenius_rate": [(3.1e6, 0.7, 5200.0, 850.0), (1.9e-3, -1.3, 12000.0, 1900.0),
                           (7.7e12, 0.0, 0.0, 410.0), (4.4e9, 1.9, 2300.0, 2750.0)],
        "reverse_rate_constant": [(2.3e5, 1.7), (8.1e3, -4.2), (6.6e8, 11.5)],
        # kf, kr, c1, c2, nu1, nu2: two species, reactant first, product second
        "rate_of_progress": [(2.5e3, 1.1e-2, 0.37, 1.9, -1.0, 1.0),
                             (7.1e4, 3.3, 1.6, 0.21, -2.0, 1.0),
                             (9.7e2, 0.0, 0.45, 0.8, -1.5, 2.0)],
        # n_r1, n_r2, t_r, n_p1, n_p2, t_p
        "explosion_pressure_ratio": [(1.0, 3.76, 301.0, 1.0, 3.76, 2407.5),
                                     (2.0, 0.5, 455.5, 0.3, 2.9, 3010.0),
                                     (0.7, 1.9, 288.0, 1.3, 1.1, 1203.0)],
        # valence 2, fuel 2, oxidizer 2, ratio
        "equivalence_ratio": [(1.0, -2.0, 2.0, 0.0, 0.0, 2.0, 0.25),
                              (4.0, -2.0, 1.0, 3.0, 0.0, 1.0, 17.2),
                              (1.0, -2.0, 3.0, 0.5, 0.1, 1.9, 2.7),
                              (3.0, -1.0, 0.7, 2.2, 1.3, 0.4, 0.61)],
    }


def oracle(function: str, m: list) -> list:
    """Call the oracle function of tools/oracle/ that belongs to the public function."""
    formulas = importlib.import_module("formulas")
    mp = importlib.import_module("mpmath")
    table = {
        "cj_detonation": importlib.import_module("gen_cjdetonation").oracle,
        "normal_shock": lambda *a: list(importlib.import_module("gen_normalshock").shock(*a)),
        "area_ratio_from_mach": lambda *a: [formulas.area_from_mach(*a)],
        "characteristic_velocity": lambda *a: [formulas.cstar_gamma(*a)],
        "exhaust_velocity": lambda *a: [formulas.exhaust_velocity(*a)],
        "mach_from_shock_pressure_ratio": lambda g, p: [
            mp.sqrt(1 + (p - 1) * (g + 1) / (2 * g))],
        "arrhenius_rate": lambda a, b, e, t: [mp.exp(mp.log(a) + b * mp.log(t) - e / t)],
        "reverse_rate_constant": lambda kf, lk: [kf / mp.exp(lk)],
        "rate_of_progress": lambda kf, kr, c1, c2, n1, n2: [
            kf * c1 ** (-n1) - kr * c2 ** n2],
        "explosion_pressure_ratio": lambda a, b, tr, c, d, tp: [(c + d) * tp / ((a + b) * tr)],
        "equivalence_ratio": lambda v1, v2, f1, f2, o1, o2, r: [
            -(v1 * f1 + v2 * f2) / (v1 * o1 + v2 * o2) / r],
    }
    return table[function](*m)


def upstream_version() -> str:
    """Return the numpy and scipy versions, or none."""
    try:
        np = importlib.import_module("numpy")
        sp = importlib.import_module("scipy")
    except ImportError:
        return "none"
    return f"numpy {np.__version__} scipy {sp.__version__}"


def main() -> None:
    """Draw inputs, drop any that a fixture holds, write the tsv."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", default=None)
    parser.add_argument("--date", default="2026-12-06")
    args = parser.parse_args()
    if args.upstream_src:
        sys.path.insert(0, args.upstream_src)
    sys.path.insert(0, str(ROOT / "tools" / "oracle"))
    mp = importlib.import_module("mpmath")
    mp.mp.dps = 40
    rows, dropped = [], 0
    for function, points in inputs().items():
        held = fixture_lines(function)
        for typ in ("f64", "f32"):
            for p in points:
                q = tuple(round_to(x, typ) for x in p)
                if in_fixtures(held, q, typ):
                    dropped += 1
                    continue
                o = oracle(function, [mp.mpf(x) for x in q])
                x = "-"
                if function == "normal_shock":
                    shock = importlib.import_module("gen_normalshock")
                    x = ",".join(repr(float(v)) for v in shock.independent(*q))
                rows.append((function, typ, ",".join(repr(v) for v in q),
                             ",".join(mp.nstr(v, 17) for v in o), x))
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    head = (f"# generator: tools/sverif/fresh_points.py {args.date} "
            f"mpmath {mp.__version__} upstream {upstream_version()}\n")
    with out.open("w") as f:
        f.write(head + "function\ttype\tinputs\toracle\tupstream\n")
        for r in rows:
            f.write("\t".join(r) + "\n")
    print(f"{len(rows)} rows, {dropped} dropped as fixture rows")


if __name__ == "__main__":
    main()
