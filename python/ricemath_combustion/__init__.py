# Copyright (c) 2026 Kevin J. Rice
"""Standard-library Python bindings to the combustion C library.

Use _native.TYPES for precision-specific ctypes Thermo, System and Options descriptors.
Thermo callbacks must return finite values and remain alive for the duration of a call.
"""

from . import _errors as errors
from ._functions import FUNCTIONS, RESULTS
from ._functions import ThermoKind as ThermoKind
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__all__ = list(FUNCTIONS)
__version__ = LIB.rm_combustion_version().decode()
globals().update(FUNCTIONS)
globals().update({cls.__name__: cls for cls in RESULTS.values()})
globals().update({cls.__name__: cls for cls in errors.ERRORS.values()})
CombustionError = errors.CombustionError
