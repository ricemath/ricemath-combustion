# Copyright (c) 2026 Kevin J. Rice
"""Combustion functions: the compiled pyo3 module when present, else the ctypes layer.

`BACKEND` names the module in use: `pyrmathcombustion._native_pyo3` (the compiled module of the
wheel) or `pyrmathcombustion._native` (the ctypes layer over the C library). A function that the
compiled module does not wrap yet comes from the ctypes layer; the public names are the same.
"""

from types import ModuleType
from typing import Any

from . import _errors as errors
from . import _uncertain
from ._functions import FUNCTIONS, RESULTS
from ._functions import ThermoKind as ThermoKind
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

_compiled: ModuleType | None
try:
    from . import _native_pyo3 as _compiled
except ImportError:
    _compiled = None

BACKEND = (
    "pyrmathcombustion._native"
    if _compiled is None
    else "pyrmathcombustion._native_pyo3"
)
# The source module of each public function, for tests and for the docs.
SOURCES = {
    name: BACKEND
    if _compiled is not None and hasattr(_compiled, name)
    else "pyrmathcombustion._native"
    for name in FUNCTIONS
}
if _compiled is not None:
    # The compiled module raises the classes of its `RAISES` table when it is set, else those
    # of its own `ERRORS` table (which stays unchanged). Each class of `RAISES` is a subclass
    # of the ctypes class and of the pyo3 class of the same name, so `except
    # pyrmathcombustion.CombustionError` (and each named class) catches the errors of both
    # layers. Message and fields stay those of pyo3.
    _compiled.RAISES = {
        kind: type(
            cls.__name__,
            (errors.ERRORS[kind], cls),
            {"__init__": cls.__init__, "__str__": cls.__str__, "__doc__": cls.__doc__},
        )
        for kind, cls in _compiled.ERRORS.items()
    }
_SELECTED: dict[str, Any] = {
    name: getattr(_compiled, name)
    if SOURCES[name] != "pyrmathcombustion._native"
    else function
    for name, function in FUNCTIONS.items()
}

# Measured arguments: the same names accept objects with `nominal` and `std_dev`.
for _name, _function in list(_SELECTED.items()):
    if _name.removesuffix("_f32") in _uncertain.SPECS:
        _SELECTED[_name] = _uncertain.wrap(_name, _function)

__version__ = LIB.rm_combustion_version().decode()
globals().update(_SELECTED, __all__=list(FUNCTIONS))
globals().update({cls.__name__: cls for cls in RESULTS.values()})
globals().update({cls.__name__: cls for cls in errors.ERRORS.values()})
CombustionError = errors.CombustionError
NearLimitWarning = _uncertain.NearLimitWarning
globals().update({cls.__name__: cls for cls in errors.UNCERTAIN_ERRORS.values()})
globals()["__all__"] += [
    "NearLimitWarning",
    *(c.__name__ for c in errors.UNCERTAIN_ERRORS.values()),
]
