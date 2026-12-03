# Copyright (c) 2026 Kevin J. Rice
"""Per-call native error diagnostics."""

from ._native import DETAIL, LIB


class CombustionError(Exception):
    """A native status with its caller-owned diagnostic fields."""

    def __init__(self, status: int, detail: DETAIL) -> None:
        """Decode only numeric fields marked as present."""
        self.status = status
        self.kind = status & 255
        self.kind_name = LIB.rm_combustion_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, field in enumerate(
            ["expected", "found", "index", "expected_value", "found_value"],
        ):
            if detail.set & (1 << bit):
                setattr(self, field, getattr(detail, field))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


ERRORS = {}
for kind, name in enumerate(
    [
        "InvalidInput",
        "OutOfRange",
        "NoSolution",
        "NoConvergence",
        "Singular",
        "NullPointer",
        "Panic",
        "UnknownError",
    ],
    1,
):
    base = ValueError if kind in {1, 2, 6} else ArithmeticError
    ERRORS[kind] = type(name, (CombustionError, base), {"__doc__": f"Native {name} failure."})
    globals()[name] = ERRORS[kind]


def check(code: int, detail: DETAIL) -> None:
    """Raise the matching error class on a nonzero status."""
    if code:
        raise ERRORS.get(code & 255, ERRORS[8])(code, detail)
