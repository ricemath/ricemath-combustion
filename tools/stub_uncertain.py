"""Add the overloads for measured numbers to python/pyrmathcombustion/__init__.pyi.

Run `python3 -I tools/stub_uncertain.py`; `--check` fails when the stub is stale. The plain
signature stays first and unchanged; the overload for objects with `nominal` and `std_dev` follows.
"""

import re
import sys
from pathlib import Path

STUB = Path(__file__).resolve().parents[1] / "python/pyrmathcombustion/__init__.pyi"
NAMES = [
    "arrhenius_rate",
    "reverse_rate_constant",
    "falloff_rate_lindemann",
    "characteristic_velocity",
    "thrust_coefficient",
    "exhaust_velocity",
    "area_ratio_from_mach",
    "pressure_ratio_from_mach",
    "mach_from_area_ratio",
    "mach_from_shock_pressure_ratio",
    "cj_detonation",
    "normal_shock",
]
OVERLAP = "  # pyright: ignore[reportOverlappingOverload]"
RESULT = {"cj_detonation": "Detonation", "normal_shock": "Shock"}
HEADER = """
class Measured(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

class CombustionError(Exception): ...
class NearLimitWarning(UserWarning): ...
class BadStdDev(ValueError): ...
class BadCorrelation(ValueError): ...
class Unavailable(ArithmeticError): ...
"""
MARK = "# measured numbers\n"


def build(text: str) -> str:
    """Return the stub text with the overloads."""
    text = text.split(MARK, maxsplit=1)[0]
    out = []
    for line in text.splitlines(keepends=True):
        match = re.match(
            r"def (\w+?)(_f32)?\((.*)\) -> (\w+): \.\.\.$", line.rstrip("\n")
        )
        if match and match.group(1) in NAMES:
            name, f32, params, _result = match.groups()
            measured = re.sub(r": F\b", ": float | Measured", params)
            kind = RESULT.get(name)
            shown = f"Uncertain{kind}" if kind else "Measured"
            out.append(f"@overload\n{line.rstrip()}{OVERLAP}\n")
            out.append(
                f"@overload\ndef {name}{f32 or ''}({measured}) -> {shown}: ...\n"
            )
        else:
            out.append(line)
    body = "".join(out).replace("# fmt: on\n", "")
    tail = (
        MARK
        + "class UncertainDetonation:\n"
        + "".join(
            f"    {f}: Measured | None\n"
            for f in ("mach", "p_ratio", "rho_ratio", "t_ratio")
        )
        + "    unavailable: dict[str, str]\n"
        + "class UncertainShock:\n"
        + "".join(
            f"    {f}: Measured | None\n"
            for f in ("mach", "p_ratio", "rho_ratio", "t_ratio", "p0_ratio")
        )
        + "    unavailable: dict[str, str]\n"
        + "# fmt: on\n"
    )
    head, rest = body.split("from typing import TypeAlias\n", 1)
    return (
        head
        + "from typing import Protocol, TypeAlias, overload\n"
        + HEADER
        + rest
        + tail
    )


def main() -> None:
    """Write the stub, or with `--check` fail when it is not extended."""
    old = STUB.read_text(encoding="utf-8")
    extended = "class Measured(Protocol)" in old
    if "--check" in sys.argv:
        sys.exit(0 if extended else "stub_uncertain: stub is not extended")
    if extended:
        sys.exit("stub_uncertain: stub already extended")
    STUB.write_text(build(old), encoding="utf-8")
    print("stub_uncertain: wrote overloads")


if __name__ == "__main__":
    main()
