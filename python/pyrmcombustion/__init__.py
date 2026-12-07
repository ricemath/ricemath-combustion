# Copyright (c) 2026 Kevin J. Rice
"""Combustion functions: the compiled pyo3 module when present, else the ctypes layer.

`BACKEND` names the module in use: `pyrmcombustion._native_pyo3` (the compiled module of the
wheel) or `pyrmcombustion._native` (the ctypes layer over the C library). A function that the
compiled module does not wrap yet comes from the ctypes layer; the public names are the same.
"""

from types import ModuleType

from . import _errors as errors
from ._functions import FUNCTIONS, RESULTS
from ._functions import ThermoKind as ThermoKind
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

_compiled: ModuleType | None
try:
    from . import _native_pyo3 as _compiled
except ImportError:
    _compiled = None

BACKEND = "pyrmcombustion._native" if _compiled is None else "pyrmcombustion._native_pyo3"
# The source module of each public function, for tests and for the docs.
SOURCES = {
    name: BACKEND if _compiled is not None and hasattr(_compiled, name) else "pyrmcombustion._native"
    for name in FUNCTIONS
}
_SELECTED = {
    name: getattr(_compiled, name) if SOURCES[name] != "pyrmcombustion._native" else function
    for name, function in FUNCTIONS.items()
}

__version__ = LIB.rm_combustion_version().decode()
globals().update(_SELECTED, __all__=list(FUNCTIONS))
globals().update({cls.__name__: cls for cls in RESULTS.values()})
globals().update({cls.__name__: cls for cls in errors.ERRORS.values()})
CombustionError = errors.CombustionError
