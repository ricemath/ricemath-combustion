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
    }


def oracle(function: str, m: list) -> list:
    """Call the oracle function of tools/oracle/ that belongs to the public function."""
    formulas = importlib.import_module("formulas")
    table = {
        "cj_detonation": importlib.import_module("gen_cjdetonation").oracle,
        "normal_shock": lambda *a: list(importlib.import_module("gen_normalshock").shock(*a)),
        "area_ratio_from_mach": lambda *a: [formulas.area_from_mach(*a)],
        "characteristic_velocity": lambda *a: [formulas.cstar_gamma(*a)],
        "exhaust_velocity": lambda *a: [formulas.exhaust_velocity(*a)],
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
    setattr(mp.mp, "dps", 40)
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
