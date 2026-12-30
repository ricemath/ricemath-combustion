# Copyright (c) 2026 Kevin J. Rice
"""Print whether the GIL is on before and after the import of the package, as JSON.

Run it in a fresh process: ``python gil_probe.py``. The package comes from PYTHONPATH.
"""

import json
import sys


def gil_state() -> bool:
    """Return True when the interpreter runs with a global lock."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def compare(*, before: bool, after: bool, free_threaded: bool) -> str:
    """Return an empty text when the pair is right, or the reason it is wrong."""
    if free_threaded:
        return "" if not before and not after else f"free-threaded Python: gil {before}, {after}"
    return "" if before == after else f"the import changed the lock: {before} to {after}"


def main() -> None:
    """Read the lock state, import the package, read it again."""
    before = gil_state()
    import pyrmathcombustion  # noqa: F401, PLC0415 - the import is the thing under test

    print(json.dumps({"before": before, "after": gil_state()}))


if __name__ == "__main__":
    main()
