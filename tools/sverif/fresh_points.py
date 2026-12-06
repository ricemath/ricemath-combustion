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
    return struct.unpack("<f", struct.pack("<f", value))[0] if typ == "f32" else value


def fixture_tuples(function: str) -> set[tuple[float, ...]]:
    """Return the sets of floats of every fixture line that names the function."""
    out: set[tuple[float, ...]] = set()
    paths = list((ROOT / "tests" / "fixtures").glob("*.tsv")) + list((ROOT / "tests" / "data").glob("*.tsv"))
    for path in paths:
        stem = path.stem
        for line in path.read_text().splitlines():
            if line.startswith("#") or (function not in line and stem.split("_f32")[0] not in function):
                continue
            nums = re.findall(r"[-+]?\d+\.?\d*(?:[eE][-+]?\d+)?", line.split("\t", 4)[3] if line.count("\t") > 3 else line)
            out.add(tuple(float(n) for n in nums[:8]))
            out.add(tuple(sorted(float(n) for n in nums)))
    return out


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
    formulas = importlib.import_module("formulas")
    cj = importlib.import_module("gen_cjdetonation")
    shock_mod = importlib.import_module("gen_normalshock")
    mpf = mp.mpf
    # inputs: inside the range, near each range end, each side of a regime change (M = 1, q = 0)
    cases: dict[str, list[tuple[float, ...]]] = {
        "cj_detonation": [(1.13, 0.5), (1.27, 3.7), (1.33, 55.0), (1.0001, 2.5), (1.9, 1e-3), (1.27, 1e-12)],
        "normal_shock": [(1.13, 1.000123), (1.27, 1.37), (1.4, 3.3), (1.667, 7.7), (1.27, 250.5)],
        "area_ratio_from_mach": [(1.17, 0.31), (1.17, 0.9987), (1.17, 1.0013), (1.31, 2.6), (1.31, 9.9)],
        "characteristic_velocity": [(1.17, 287.3, 3010.0), (1.23, 411.9, 2480.5), (1.61, 2077.1, 330.2)],
        "exhaust_velocity": [(1.17, 287.3, 3010.0, 0.0123), (1.23, 411.9, 2480.5, 0.5), (1.31, 361.7, 3500.0, 0.99)],
    }
    rows = []
    fixed_out = 0
    for function, points in cases.items():
        held = fixture_tuples(function)
        for typ in ("f64", "f32"):
            for p in points:
                q = tuple(round_to(x, typ) for x in p)
                if q in held or tuple(sorted(q)) in held:
                    fixed_out += 1
                    continue
                m = [mpf(x) for x in q]
                if function == "cj_detonation":
                    o = cj.oracle(*m)
                elif function == "normal_shock":
                    o = list(shock_mod.shock(*m))
                elif function == "area_ratio_from_mach":
                    o = [formulas.area_from_mach(*m)]
                elif function == "characteristic_velocity":
                    o = [formulas.cstar_gamma(*m)]
                else:
                    o = [formulas.exhaust_velocity(*m)]
                x = "-"
                if function == "normal_shock":
                    x = ",".join(repr(float(v)) for v in shock_mod.independent(*q))
                rows.append((function, typ, ",".join(repr(v) for v in q), ",".join(mp.nstr(v, 17) for v in o), x))
    try:
        np = importlib.import_module("numpy")
        sp = importlib.import_module("scipy")
        up = f"numpy {np.__version__} scipy {sp.__version__}"
    except ImportError:
        up = "none"
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    with out.open("w") as f:
        f.write(f"# generator: tools/sverif/fresh_points.py {args.date} mpmath {mp.__version__} upstream {up}\n")
        f.write("function\ttype\tinputs\toracle\tupstream\n")
        for r in rows:
            f.write("\t".join(r) + "\n")
    print(f"{len(rows)} rows, {fixed_out} dropped as fixture rows")


if __name__ == "__main__":
    main()
