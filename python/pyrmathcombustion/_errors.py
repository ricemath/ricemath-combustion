# Copyright (c) 2026 Kevin J. Rice
"""Per-call native error diagnostics."""

import ctypes as ct

from ._native import LIB


class CombustionError(Exception):
    """A native status with its caller-owned diagnostic fields."""

    def __init__(self, status: int, detail: ct.Structure) -> None:
        """Decode only numeric fields marked as present."""
        self.status = status
        self.kind = status & 255
        self.kind_name = LIB.rm_combustion_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        fields = "expected found index expected_value found_value"
        for bit, field in enumerate(fields.split()):
            if detail.set & (1 << bit):
                setattr(self, field, getattr(detail, field))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


ERROR_NAMES = (
    "InvalidInput OutOfRange NoSolution NoConvergence Singular NullPointer Panic UnknownError"
)
ERRORS = {}
for kind, name in enumerate(ERROR_NAMES.split(), 1):
    base = ValueError if kind in {1, 2, 6} else ArithmeticError
    ERRORS[kind] = type(name, (CombustionError, base), {"__doc__": f"Native {name} failure."})
    globals()[name] = ERRORS[kind]


# Error kinds of the calls with measured numbers (C status 9, 10 and 11).
UNCERTAIN_ERRORS = {}
for kind, name, base in (
    (9, "BadStdDev", ValueError),
    (10, "BadCorrelation", ValueError),
    (11, "Unavailable", ArithmeticError),
):
    UNCERTAIN_ERRORS[kind] = type(name, (CombustionError, base), {"__doc__": f"Native {name}."})


def check(code: int, detail: ct.Structure) -> None:
    """Raise the matching error class on a nonzero status."""
    if code:
        extra = UNCERTAIN_ERRORS.get(code & 255)
        raise (extra or ERRORS.get(code & 255, ERRORS[8]))(code, detail)
