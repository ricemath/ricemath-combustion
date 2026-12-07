# Copyright (c) 2026 Kevin J. Rice
"""Reaction and rocket ctypes bindings; retain Thermo callbacks throughout each call."""

from . import _errors as errors
from ._functions import FUNCTIONS, RESULTS
from ._functions import ThermoKind as ThermoKind
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__ = LIB.rm_combustion_version().decode()
globals().update(FUNCTIONS, __all__=list(FUNCTIONS))
globals().update({cls.__name__: cls for cls in RESULTS.values()})
globals().update({cls.__name__: cls for cls in errors.ERRORS.values()})
CombustionError = errors.CombustionError
