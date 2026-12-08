# pyrmathcombustion

`pyrmathcombustion` calculates combustion equilibrium, flame temperatures, reactions, detonations
and rocket performance. It is for engineers, students and researchers who use Python. It uses
NASA 7-term and 9-term polynomials, Gordon-McBride Gibbs-energy minimization and isentropic nozzle
relations. The package bundles no
species database: you give the thermodynamic coefficients or callbacks.

## Install

```sh
pip install pyrmathcombustion
```

The package supports CPython 3.11 and later (one `abi3` wheel for each platform). Wheels are
built for Linux x86_64, Linux aarch64, macOS x86_64, macOS arm64 and Windows AMD64. A wheel has
no runtime dependency: it uses the Python standard library only.

For more, read the [install guide](https://github.com/ricemath/ricemath-combustion/blob/main/docs/python-install.md), the
[wheel notes](https://github.com/ricemath/ricemath-combustion/blob/main/docs/python-wheels.md) and the
[notes for Python users](https://github.com/ricemath/ricemath-combustion/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathcombustion as api

velocity = api.characteristic_velocity(1.4, 287.0, 3000.0)
print(f"characteristic_velocity = {velocity:.15g}")
ratio = api.explosion_pressure_ratio([1.0, 2.0], 300.0, [2.0, 2.0], 1200.0)
print(f"explosion_pressure_ratio = {ratio:.15g}")
try:
    api.characteristic_velocity(1.0, 287.0, 3000.0)
except api.InvalidInput as error:
    print(f"error: {error.name} {error.reason}")
```

Output:

```text
characteristic_velocity = 1355.13104901334
explosion_pressure_ratio = 5.33333333333333
error: gamma must be finite and above the lower bound
```

## What you can calculate

Each function has a binary64 form and a binary32 form with the suffix `_f32`.

- Mixture properties: `mixture_cp_r`, `mixture_h_r`, `mixture_s_r`, `mixture_u_r`,
  `temperature_from_enthalpy`, `temperature_from_entropy`, `frozen_gamma`, `frozen_sound_speed`.
- Chemical equilibrium: `equilibrium_tp`, `equilibrium_hp`, `equilibrium_sp`,
  `equilibrium_work_len`, `element_totals`, `solve_dense`.
- Flames and explosions: `flame_temperature_hp`, `flame_temperature_uv`,
  `flame_temperature_hp_loss`, `preheat_temperature_hp`, `explosion_pressure_ratio`,
  `cj_detonation`.
- Mixture ratios: `stoichiometric_ratio`, `equivalence_ratio`.
- Reactions and rates: `reaction_h_r`, `reaction_s_r`, `reaction_cp_r`, `reaction_ln_kp`,
  `reaction_ln_kc`, `arrhenius_rate`, `reverse_rate_constant`, `rate_of_progress`.
- Rockets: `rocket_frozen`, `rocket_shifting`, `characteristic_velocity`, `thrust_coefficient`,
  `exhaust_velocity`.
- Nozzle flow and shocks: `area_ratio_from_mach`, `pressure_ratio_from_mach`,
  `mach_from_area_ratio`, `normal_shock`, `mach_from_shock_pressure_ratio`.

The results `Equilibrium`, `Detonation`, `Rocket` and `Shock` are immutable dataclasses. The
[Python guide](https://github.com/ricemath/ricemath-combustion/blob/main/docs/python.md) gives
the arguments, the units and the result fields of each function.

## Errors and number types

All errors of the calculation derive from `pyrmathcombustion.CombustionError`. The subclasses are
`InvalidInput`, `OutOfRange` and `NullPointer` (also `ValueError`), and `NoSolution`,
`NoConvergence`, `Singular`, `Panic` and `UnknownError` (also `ArithmeticError`). Each error has
the attributes `status`, `kind`, `kind_name`, `name`, `reason` and `position`. A missing C library
raises `LibraryNotFoundError` (an `OSError`) on import.

Functions without a suffix use binary64 (Python `float`). Functions with the suffix `_f32` round
their inputs to binary32 and return Python `float` values. Integer counts and the `supersonic`
flag take Python `int` values. Arguments are positional or named. Input sequences are copied;
writable arguments (for example `n` and `work`) must support slice assignment.

## Accuracy

The test fixtures come from independent routes: mpmath at 40 digits, numpy and scipy, and property
checks. The validation report records 1,258 rows for `f64` and 1,245 rows for `f32`. The largest
error is 1.736 (`f64`) and 2.562 (`f32`) times the unit `u * scale` of the row, both for Mach
inversion. The checks use synthetic species, not measured data for real substances. The Python
results have the same bits as the Rust results. See the
[validation report](https://github.com/ricemath/ricemath-combustion/blob/main/docs/validation-report.json).

## Rust core

The package calls the Rust crate
[ricemath-combustion](https://crates.io/crates/ricemath-combustion). The wheel holds a compiled
pyo3 module and the C library of the crate. Source code and issues are at
[github.com/ricemath/ricemath-combustion](https://github.com/ricemath/ricemath-combustion).

## Licence

`MIT OR Apache-2.0`
