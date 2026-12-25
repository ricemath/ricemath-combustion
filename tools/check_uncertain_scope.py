"""Check that each function the scope page names "in scope" has _u and _propagate in the C header.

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
    names = sorted(set(re.findall(r"^\| `([a-z0-9_]+)` \| [a-z_0-9]+ \| in scope \|", page, re.M)))
    if not names:
        sys.exit("no in-scope function found in the scope page")
    missing = []
    for name in names:
        for form in ("_u(", "_propagate("):
            if f"rm_combustion_{name}{form}" not in header:
                missing.append(f"rm_combustion_{name}{form[:-1]}")
    if missing:
        sys.exit("scope page names these as in scope, the C header has no form: " + ", ".join(missing))


main()
