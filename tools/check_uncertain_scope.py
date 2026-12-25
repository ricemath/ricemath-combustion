"""Check that each in-scope function of the scope page has its C uncertain forms.

Each function that the page names "in scope" needs `_u` and `_propagate` in the C header.

Run: python3 -I tools/check_uncertain_scope.py
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAGE = ROOT / "docs/uncertainty-scope.md"
HEADER = ROOT / "capi/include/ricemath_combustion_uncertain.h"


def main() -> None:
    """Compare the page with the header; exit 1 on a missing form."""
    page = PAGE.read_text(encoding="utf-8")
    header = HEADER.read_text(encoding="utf-8")
    pattern = r"^\| `([a-z0-9_]+)` \| [a-z_0-9]+ \| in scope \|"
    row = re.compile(pattern, re.MULTILINE)
    names = sorted(set(row.findall(page)))
    if not names:
        sys.exit("no in-scope function found in the scope page")
    missing = [
        f"rm_combustion_{name}{form}"
        for name in names
        for form in ("_u", "_propagate")
        if f"rm_combustion_{name}{form}(" not in header
    ]
    if missing:
        names_text = ", ".join(missing)
        sys.exit(f"in scope on the page, no form in the C header: {names_text}")


main()
