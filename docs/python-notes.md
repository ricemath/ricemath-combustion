# pyrmathcombustion: notes for Python users

## Number types

The functions without a suffix use binary64, which is the Python `float`.
They also accept Python `int` values for these numbers.
The binary32 forms have the suffix `_f32`.
They round the inputs to binary32 and return Python `float` values.

```python
import pyrmathcombustion as api

double = api.characteristic_velocity(1.4, 287, 3000)
single = api.characteristic_velocity_f32(1.4, 287, 3000)
assert type(single) is float
assert single != double
```

## Sequences and buffers

The functions copy input sequences, so a list or a tuple is a good input.
Some functions also write results into `a`, `b`, `n` or `work`.
Use a list for these results, because a tuple cannot change.

```python
import pyrmathcombustion as api

a = [2.0, 1.0, 1.0, 3.0]
b = [1.0, 2.0]
api.solve_dense(2, a, b)  # b now holds the solution
assert abs(b[0] - 0.2) < 1e-12
assert abs(b[1] - 0.6) < 1e-12
```

An `array.array` or a `memoryview` is good for an input that the function only reads.
Do not use them for results, because the function writes a list into the slice.
NumPy is not a dependency.
The tests give NumPy arrays to `solve_dense` when NumPy is installed.

## NaN and infinity

The calculations check their inputs.
For example, a NaN temperature raises `InvalidInput`.

```python
import math

import pyrmathcombustion as api

try:
    api.characteristic_velocity(1.4, 287.0, math.nan)
except api.InvalidInput as error:
    assert error.name == "t_c"
else:
    raise AssertionError("NaN was accepted")
```

## Errors

Each calculation error is a subclass of `CombustionError`.
The low byte of the C status selects the class.

| C status kind | Python class | Also a subclass of | Rust error |
|---|---|---|---|
| 1 | `InvalidInput` | `ValueError` | `Error::InvalidInput` |
| 2 | `OutOfRange` | `ValueError` | `Error::OutOfRange` |
| 3 | `NoSolution` | `ArithmeticError` | `Error::NoSolution` |
| 4 | `NoConvergence` | `ArithmeticError` | `Error::NoConvergence` |
| 5 | `Singular` | `ArithmeticError` | `Error::Singular` |
| 6 | `NullPointer` | `ValueError` | none (C library) |
| 7 | `Panic` | `ArithmeticError` | none (C library) |
| 8 | `UnknownError` | `ArithmeticError` | none |

Each error has `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
A missing C library raises `LibraryNotFoundError`, which is an `OSError`.

## Keyword arguments

You can give each argument by position or by name.
No argument has a default value.
Python uses the name `ambient_pc` where the C library uses `pa_pc`.

```python
import pyrmathcombustion as api

api.thrust_coefficient(gamma=1.2, pe_pc=0.01, ambient_pc=0.0, area_ratio=10.0)
```

## Threads and the GIL

The compiled module releases the GIL while it does the math.
The ctypes layer also releases the GIL during a C call.
A Python species callback must take the GIL again while it runs.
The C library keeps no state between calls.
Give each thread its own lists for the results.

## Compiled module and ctypes layer

The package imports the compiled pyo3 module when it is present.
The compiled module does not wrap all functions.
The other functions use the ctypes layer over the C library.
`BACKEND` names the module that the package found.
`SOURCES` names the module of each function.
`__version__` comes from the loaded C library.
The compiled module and the ctypes layer give the same bits as the Rust functions.

```python
import pyrmathcombustion as api

print(api.BACKEND)
print(api.SOURCES["normal_shock"])
print(api.SOURCES["mixture_cp_r"])
```

## Differences from the Rust API

- A Rust function returns a `Result`, but a Python function returns the value or raises.
- The binary32 form has its own name with the suffix `_f32`.
- `Equilibrium`, `Detonation`, `Rocket` and `Shock` results are frozen dataclasses.
- The `supersonic` argument takes the integer 1 or 0.
- `solve_dense` returns `None` and changes your lists, also when the calculation fails.

```python
from dataclasses import astuple

import pyrmathcombustion as api

shock = api.normal_shock(1.4, 2.0)
mach, p_ratio, rho_ratio, t_ratio, p0_ratio = astuple(shock)
assert p_ratio == shock.p_ratio
```

Read the field names of a result, and do not test its class with `isinstance`.
The compiled module has its own result classes.

## Species, options and systems

The package bundles no species data.
Species, options and systems are ctypes records from `pyrmathcombustion._native.TYPES`.
These records are internal, so they are not stable.
Keep each callback and buffer alive until the call returns.
A callback must not raise an exception.
The [Python guide](python.md) gives the record layout.

## Source package and free-threaded Python

The source package holds the Rust sources of the core crate, of `capi/` and of `python/pyo3/`, and no built library. The module `_native_pyo3` links the C functions of `capi/` and keeps them (`python/pyo3/src/keep.rs`, made by `tools/gen_keep.py`), so the ctypes layer loads the module file as its last choice. The free-threaded wheel is built with `--no-default-features --features free-threaded`, which marks the module as safe to use without the GIL (Python 3.14t only).
