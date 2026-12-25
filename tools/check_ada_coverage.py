"""Ada coverage check (standard library only).

Compares the equilibrium, flame and rocket functions of the Rust list
(tests/data/plain_api.txt) with the subprograms of ada/src/*.ads. A function that
Ada lacks must have a reason in MISSING below. A reason for a function that Ada
now has is stale and also fails. Run with --self-test to check the checker.
"""

import re
import sys
from collections.abc import Iterable
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MODULES = re.compile(r"^(equilibrium_|flame|rocket_)")
WAITING = "not yet in Ada: no Ada package and no reference replay"
MISSING = {
    "equilibrium_condensed_tp": WAITING,
    "equilibrium_condensed_work_len": WAITING,
    "equilibrium_derivatives": WAITING,
    "equilibrium_derivatives_work_len": WAITING,
    "equilibrium_sound_speed": WAITING,
    "equilibrium_ions_tp": WAITING,
    "equilibrium_ions_work_len": WAITING,
    "equilibrium_newton_tp": WAITING,
    "equilibrium_newton_hp": WAITING,
    "equilibrium_newton_sp": WAITING,
    "equilibrium_newton_work_len": WAITING,
    "flame_temperature_hp_loss": WAITING,
}


def rust_functions(text: str) -> set[str]:
    """Return the equilibrium, flame and rocket names of the Rust function list."""
    names = set()
    for line in text.splitlines():
        cols = line.split("\t")
        if len(cols) >= 3 and cols[0] == "sig" and MODULES.match(cols[2]):
            names.add(cols[2])
    return names


def ada_functions(texts: Iterable[str]) -> set[str]:
    """Return the lower-case subprogram names of the Ada specs."""
    names = set()
    for text in texts:
        names.update(
            m.group(1).lower()
            for m in re.finditer(
                r"^\s*(?:function|procedure)\s+([A-Za-z_0-9]+)", text, re.MULTILINE
            )
        )
    return names


def problems(rust: set[str], ada: set[str], missing: dict[str, str]) -> list[str]:
    """Return one line for each mismatch of Rust, Ada and the reasons."""
    out: list[str] = []
    for name in sorted(rust):
        if name not in ada and name not in missing:
            out.append(f"{name}: in Rust, not in Ada, and no reason in MISSING")
        if name in ada and name in missing:
            out.append(f"{name}: Ada has it, so remove its reason from MISSING")
    out.extend(
        f"{name}: reason given for a name not in the Rust list"
        for name in sorted(missing)
        if name not in rust
    )
    return out


def self_test() -> None:
    """Check the checker on small cases."""
    rust = {"equilibrium_a", "rocket_b"}
    assert not problems(rust, {"equilibrium_a", "rocket_b"}, {})
    assert len(problems(rust, {"equilibrium_a"}, {})) == 1
    assert not problems(rust, {"equilibrium_a"}, {"rocket_b": "x"})
    assert len(problems(rust, rust, {"rocket_b": "x"})) == 1
    assert len(problems(rust, rust, {"flame_c": "x"})) == 1
    assert "rocket_finite_area_with_options" in rust_functions(
        "sig\tr.rs\trocket_finite_area_with_options\tpub fn x()\n"
    )


def main() -> int:
    """Run the check; return the exit code."""
    self_test()
    if "--self-test" in sys.argv:
        print("ada coverage self-test PASS")
        return 0
    rust = rust_functions((ROOT / "tests/data/plain_api.txt").read_text(encoding="utf-8"))
    ada = ada_functions(p.read_text(encoding="utf-8") for p in (ROOT / "ada/src").glob("*.ads"))
    bad = problems(rust, ada, MISSING)
    for line in bad:
        print("ada coverage: " + line, file=sys.stderr)
    if bad:
        return 1
    print(f"ada coverage PASS: {len(rust)} Rust functions, {len(MISSING)} with a reason")
    return 0


if __name__ == "__main__":
    sys.exit(main())
