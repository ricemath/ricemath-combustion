# Python interface

## Install

```sh
pip install pyrmathcombustion
```

```python
import pyrmathcombustion
```

The package supports CPython 3.11 and later (`requires-python = ">=3.11"`, one `abi3` wheel for
each platform). The wheels are for Linux x86_64, Linux aarch64, macOS x86_64, macOS arm64 and
Windows AMD64. A wheel has no runtime dependency.

The wheel holds the compiled module and the C library. An installed package needs no
`PYTHONPATH` and no `RICEMATH_COMBUSTION_LIB`.

To build a wheel from source, copy the C library into `python/pyrmathcombustion/_lib/` (ignored
by git). Then run maturin. The wheel step of `tools/gate.sh` does the same:

```sh
cargo build --offline --locked --release -p ricemath-combustion-capi
mkdir -p python/pyrmathcombustion/_lib
cp target/release/libricemath_combustion_capi.so python/pyrmathcombustion/_lib/
(cd python && maturin build --release --offline --locked --compatibility linux -o ../target/wheels)
```

## Status

`python/pyrmathcombustion` is the source of the PyPI package `pyrmathcombustion`: a platform wheel
(`cp311-abi3-<platform>`, CPython 3.11 and later) that maturin builds. The wheel uses the compiled
pyo3 module `pyrmathcombustion._native_pyo3` (the Cargo package `python/pyo3`) and also holds the
ctypes layer with the C library of `capi/` in `pyrmathcombustion/_lib/`.
It uses the standard library only at runtime; the repository checks use pytest
and ruff when installed. No species database is bundled: callers supply their thermodynamic coefficients or callbacks.

## Why ctypes

ctypes calls the existing C ABI without a Python extension build or another
numerical implementation. Both precisions use the Rust core and its libm math.
Python owns the argument buffers and each call's error detail structure. See [the C interface](c-api.md) for units, input checks and the ABI contract.

## Compiled module and ctypes layer

`import pyrmathcombustion` imports `pyrmathcombustion._native_pyo3` when it is present; else it uses the
ctypes layer `pyrmathcombustion._native` alone. `pyrmathcombustion.BACKEND` names the module in use, and
`pyrmathcombustion.SOURCES` names the module of each public function: a function that the compiled
module does not wrap yet comes from the ctypes layer. The public names, the signatures and the
error classes are the same for both: each error class of the compiled module is a subclass of the
ctypes class of the same name, so `except pyrmathcombustion.CombustionError` catches both. A checkout
with no compiled module (`PYTHONPATH=python`) uses the ctypes layer.

Call overhead: a ctypes call converts each argument and the error detail structure in Python, and
a pyo3 call converts them in compiled code. For the short scalar functions (for example
`normal_shock` or `pressure_ratio_from_mach`) the pyo3 call is several times faster; for the long
equilibrium functions the time of the solver is much larger than the call overhead. Both give the
same bits (see Equal bits).

## Setup

From the repository root, build the shared C library offline:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-combustion-capi
PYTHONPATH=python python3 python/examples/example.py
```

Set `PYTHONPATH=python` to import the local package. The loader tries, in this order,
`RICEMATH_COMBUSTION_LIB`, then `_lib/` next to `_native.py` (an installed wheel), then
`target/release/libricemath_combustion_capi.so` on Linux (`.dylib` on macOS,
`ricemath_combustion_capi.dll` on Windows). To select a library elsewhere, also set
`RICEMATH_COMBUSTION_LIB` to its path. The library must match the package ABI.
A missing file raises `LibraryNotFoundError` (an `OSError`) on import.
`pyrmathcombustion.__version__` comes from the loaded C library.

## API

Every computation in `__all__` appears below. Unsuffixed functions use binary64;
`_f32` functions round inputs to binary32 and return Python floats. Argument names and order follow the C table, with pointer
lengths, `out` and `detail` omitted. The one renamed argument is `ambient_pc`
(C: `pa_pc`). Functions accept positional or named arguments. Integer counts and the `supersonic` flag take integers.

Input sequences are copied into native buffers. Writable arguments must support
slice assignment: `solve_dense` updates `a` and `b`, `element_totals` updates
`b`, and equilibrium functions and `rocket_shifting` update `n` and `work`.
These updates also occur when the native call returns an error. Allocate each workspace using `equilibrium_work_len(elements, species)`.

For species, options and systems, the current low-level interface accepts ctypes
records from `pyrmathcombustion._native.TYPES`: use key `""` for binary64 or
`"_f32"` for binary32. Within that mapping, `"t"` is a pointer to `Thermo`,
`"o"` is `Options(tol, max_iter)`, `"y"` is `System`, `"s"` is the scalar and
`"f"` is the callback type. These are internal ABI mirrors, not stable public
constructors. `Thermo(ctx, t_low, t_high, eval)` calls
`eval(ctx, kind, t)`; `ThermoKind` supplies `CP_R`, `H_RT`, `S_R`, `G_RT`.
The callback returns the corresponding dimensionless species property. A System holds thermo, formula and element-total pointers with their lengths.
Keep callbacks, records and their backing buffers alive until the call returns; callbacks must return valid values without raising Python exceptions.

| Python function | C function | Result and mutations |
|---|---|---|
| `equilibrium_work_len` | `rm_combustion_equilibrium_work_len` | `int` |
| `equilibrium_work_len_f32` | `rm_combustion_equilibrium_work_len_f32` | `int` |
| `mixture_cp_r` | `rm_combustion_mixture_cp_r` | `float` |
| `mixture_cp_r_f32` | `rm_combustion_mixture_cp_r_f32` | `float` |
| `mixture_h_r` | `rm_combustion_mixture_h_r` | `float` |
| `mixture_h_r_f32` | `rm_combustion_mixture_h_r_f32` | `float` |
| `mixture_s_r` | `rm_combustion_mixture_s_r` | `float` |
| `mixture_s_r_f32` | `rm_combustion_mixture_s_r_f32` | `float` |
| `temperature_from_enthalpy` | `rm_combustion_temperature_from_enthalpy` | `float` |
| `temperature_from_enthalpy_f32` | `rm_combustion_temperature_from_enthalpy_f32` | `float` |
| `temperature_from_entropy` | `rm_combustion_temperature_from_entropy` | `float` |
| `temperature_from_entropy_f32` | `rm_combustion_temperature_from_entropy_f32` | `float` |
| `equilibrium_tp` | `rm_combustion_equilibrium_tp` | `Equilibrium`; updates `n`, `work` |
| `equilibrium_tp_f32` | `rm_combustion_equilibrium_tp_f32` | `Equilibrium`; updates `n`, `work` |
| `equilibrium_hp` | `rm_combustion_equilibrium_hp` | `Equilibrium`; updates `n`, `work` |
| `equilibrium_hp_f32` | `rm_combustion_equilibrium_hp_f32` | `Equilibrium`; updates `n`, `work` |
| `equilibrium_sp` | `rm_combustion_equilibrium_sp` | `Equilibrium`; updates `n`, `work` |
| `equilibrium_sp_f32` | `rm_combustion_equilibrium_sp_f32` | `Equilibrium`; updates `n`, `work` |
| `solve_dense` | `rm_combustion_solve_dense` | `None`; updates `a`, `b` |
| `solve_dense_f32` | `rm_combustion_solve_dense_f32` | `None`; updates `a`, `b` |
| `mixture_u_r` | `rm_combustion_mixture_u_r` | `float` |
| `mixture_u_r_f32` | `rm_combustion_mixture_u_r_f32` | `float` |
| `flame_temperature_hp` | `rm_combustion_flame_temperature_hp` | `float` |
| `flame_temperature_hp_f32` | `rm_combustion_flame_temperature_hp_f32` | `float` |
| `flame_temperature_uv` | `rm_combustion_flame_temperature_uv` | `float` |
| `flame_temperature_uv_f32` | `rm_combustion_flame_temperature_uv_f32` | `float` |
| `explosion_pressure_ratio` | `rm_combustion_explosion_pressure_ratio` | `float` |
| `explosion_pressure_ratio_f32` | `rm_combustion_explosion_pressure_ratio_f32` | `float` |
| `flame_temperature_hp_loss` | `rm_combustion_flame_temperature_hp_loss` | `float` |
| `flame_temperature_hp_loss_f32` | `rm_combustion_flame_temperature_hp_loss_f32` | `float` |
| `preheat_temperature_hp` | `rm_combustion_preheat_temperature_hp` | `float` |
| `preheat_temperature_hp_f32` | `rm_combustion_preheat_temperature_hp_f32` | `float` |
| `cj_detonation` | `rm_combustion_cj_detonation` | `Detonation` |
| `cj_detonation_f32` | `rm_combustion_cj_detonation_f32` | `Detonation` |
| `element_totals` | `rm_combustion_element_totals` | `None`; updates `b` |
| `element_totals_f32` | `rm_combustion_element_totals_f32` | `None`; updates `b` |
| `stoichiometric_ratio` | `rm_combustion_stoichiometric_ratio` | `float` |
| `stoichiometric_ratio_f32` | `rm_combustion_stoichiometric_ratio_f32` | `float` |
| `equivalence_ratio` | `rm_combustion_equivalence_ratio` | `float` |
| `equivalence_ratio_f32` | `rm_combustion_equivalence_ratio_f32` | `float` |
| `reaction_h_r` | `rm_combustion_reaction_h_r` | `float` |
| `reaction_h_r_f32` | `rm_combustion_reaction_h_r_f32` | `float` |
| `reaction_ln_kp` | `rm_combustion_reaction_ln_kp` | `float` |
| `reaction_ln_kp_f32` | `rm_combustion_reaction_ln_kp_f32` | `float` |
| `reaction_s_r` | `rm_combustion_reaction_s_r` | `float` |
| `reaction_s_r_f32` | `rm_combustion_reaction_s_r_f32` | `float` |
| `reaction_cp_r` | `rm_combustion_reaction_cp_r` | `float` |
| `reaction_cp_r_f32` | `rm_combustion_reaction_cp_r_f32` | `float` |
| `reaction_ln_kc` | `rm_combustion_reaction_ln_kc` | `float` |
| `reaction_ln_kc_f32` | `rm_combustion_reaction_ln_kc_f32` | `float` |
| `arrhenius_rate` | `rm_combustion_arrhenius_rate` | `float` |
| `arrhenius_rate_f32` | `rm_combustion_arrhenius_rate_f32` | `float` |
| `reverse_rate_constant` | `rm_combustion_reverse_rate_constant` | `float` |
| `reverse_rate_constant_f32` | `rm_combustion_reverse_rate_constant_f32` | `float` |
| `rate_of_progress` | `rm_combustion_rate_of_progress` | `float` |
| `rate_of_progress_f32` | `rm_combustion_rate_of_progress_f32` | `float` |
| `falloff_rate_lindemann` | `rm_combustion_falloff_rate_lindemann` | `float` |
| `falloff_rate_lindemann_f32` | `rm_combustion_falloff_rate_lindemann_f32` | `float` |
| `falloff_rate_troe` | `rm_combustion_falloff_rate_troe` | `float` |
| `falloff_rate_troe_f32` | `rm_combustion_falloff_rate_troe_f32` | `float` |
| `falloff_rate_sri` | `rm_combustion_falloff_rate_sri` | `float` |
| `falloff_rate_sri_f32` | `rm_combustion_falloff_rate_sri_f32` | `float` |
| `frozen_gamma` | `rm_combustion_frozen_gamma` | `float` |
| `frozen_gamma_f32` | `rm_combustion_frozen_gamma_f32` | `float` |
| `frozen_sound_speed` | `rm_combustion_frozen_sound_speed` | `float` |
| `frozen_sound_speed_f32` | `rm_combustion_frozen_sound_speed_f32` | `float` |
| `rocket_frozen` | `rm_combustion_rocket_frozen` | `Rocket` |
| `rocket_frozen_f32` | `rm_combustion_rocket_frozen_f32` | `Rocket` |
| `characteristic_velocity` | `rm_combustion_characteristic_velocity` | `float` |
| `characteristic_velocity_f32` | `rm_combustion_characteristic_velocity_f32` | `float` |
| `thrust_coefficient` | `rm_combustion_thrust_coefficient` | `float` |
| `thrust_coefficient_f32` | `rm_combustion_thrust_coefficient_f32` | `float` |
| `exhaust_velocity` | `rm_combustion_exhaust_velocity` | `float` |
| `exhaust_velocity_f32` | `rm_combustion_exhaust_velocity_f32` | `float` |
| `area_ratio_from_mach` | `rm_combustion_area_ratio_from_mach` | `float` |
| `area_ratio_from_mach_f32` | `rm_combustion_area_ratio_from_mach_f32` | `float` |
| `pressure_ratio_from_mach` | `rm_combustion_pressure_ratio_from_mach` | `float` |
| `pressure_ratio_from_mach_f32` | `rm_combustion_pressure_ratio_from_mach_f32` | `float` |
| `mach_from_area_ratio` | `rm_combustion_mach_from_area_ratio` | `float` |
| `mach_from_area_ratio_f32` | `rm_combustion_mach_from_area_ratio_f32` | `float` |
| `normal_shock` | `rm_combustion_normal_shock` | `Shock` |
| `normal_shock_f32` | `rm_combustion_normal_shock_f32` | `Shock` |
| `mach_from_shock_pressure_ratio` | `rm_combustion_mach_from_shock_pressure_ratio` | `float` |
| `mach_from_shock_pressure_ratio_f32` | `rm_combustion_mach_from_shock_pressure_ratio_f32` | `float` |
| `rocket_shifting` | `rm_combustion_rocket_shifting` | `Rocket`; updates `n`, `work` |
| `rocket_shifting_f32` | `rm_combustion_rocket_shifting_f32` | `Rocket`; updates `n`, `work` |

Result dataclasses are immutable and shared by both prec
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 3762 bytes)
