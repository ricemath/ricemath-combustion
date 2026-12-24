"""Add the line "With uncertainty" to each function section of docs/pages/functions.md.

The scope table is docs/uncertainty-scope.md. Standard library only. A section that has the line
is not changed, so a second run changes nothing.
"""

import re
from pathlib import Path

PAGE = Path("docs/pages/functions.md")
SCOPE = Path("docs/uncertainty-scope.md")
LINE = "**With uncertainty:**"

# Functions whose slope is unbounded at one end of a limit: the input and the end.
UNBOUNDED = {
    "mach_from_area_ratio": "area_ratio = 1",
    "cj_detonation": "q_rt = 0",
    "exhaust_velocity": "pe_pc = 1",
    "thrust_coefficient": "pe_pc = 1",
}


def scope_rows() -> dict[str, tuple[bool, str]]:
    """Map each function name to (in scope, limits text)."""
    rows = {}
    for line in SCOPE.read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.split("|")]
        if len(cells) > 5 and cells[1].startswith("`") and cells[3] in ("in scope", "not in scope"):
            rows[cells[1].strip("`")] = (cells[3] == "in scope", cells[4])
    return rows


def text_for(name: str, row: tuple[bool, str]) -> str:
    """Return the line for one function."""
    in_scope, limits = row
    if not in_scope:
        return f"{LINE} none. This function takes plain numbers only."
    if name in UNBOUNDED:
        jump = (
            f"at {UNBOUNDED[name]} the slope is unbounded, so an input with a standard "
            "deviation above 0 there gives an unavailable output with the reason; elsewhere "
            "every seam is a corner and the result carries the larger std_dev"
        )
    elif name == "falloff_rate_troe":
        jump = (
            "giving `t2` or leaving it out changes the result by more than a std_dev can "
            "cover, so no std_dev joins the two forms; the other seams are corners"
        )
    else:
        jump = (
            "none inside the limits; a seam is a corner and the result "
            "carries the larger std_dev"
        )
    return (
        f"{LINE} `{name}_u` takes one measured number (value, std_dev) for each input, in the "
        f"order of the plain function; `{name}_propagate` takes arrays and a correlation "
        f"matrix. Warning: near_limit, with the input named, when an input plus or minus 2 "
        f"standard deviations leaves its limits ({limits}). Unavailable: {jump}. "
        "See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md)."
    )


def main() -> None:
    """Rewrite the page."""
    rows = scope_rows()
    parts = re.split(r"(?m)^(?=### )", PAGE.read_text(encoding="utf-8"))
    out = [parts[0]]
    for part in parts[1:]:
        name = part.split("\n", 1)[0][4:].strip("` ")
        if name in rows and LINE not in part:
            out.append(part.rstrip("\n") + "\n\n" + text_for(name, rows[name]) + "\n\n")
        else:
            out.append(part)
    PAGE.write_text("".join(out).rstrip("\n") + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
