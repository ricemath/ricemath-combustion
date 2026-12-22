# pyrmathcombustion

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/p <<cut 1575 chars by kit>>

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle. Engine <<cut 310 chars by kit>>

This package is for people who write Python. You need no knowledge of Rust. The package bundles no species data: you give the thermodynamic coefficients or callbacks.

## Install

```sh
pip install pyrmathcombustion
```

- Python versions: CPython 3.11 and later.
- Platforms: Linux x86_64, Linux aarch64, macOS x86_64, macOS arm64 and Windows AMD64. Each platform has one wheel (a ready-made package file).
- A wheel has no runtime dependency. It uses the Python standard library only.
- The import line is:

```python
import pyrmathcombustion as api
```

For more, read the [install guide](https://github.com/ricemath/ricemath-combustion/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-combustion/blob/main/docs/python-wheels.md) and the [notes for Pyth <<cut 205 chars by kit>>

## Quick start

This program gets two results. The first uses a heat capacity ratio (`gamma`) of 1.4, a gas constant per kilogram of 287 J/(kg K), and a chamber temperature of 3000 K. The second gives the pressure rise in a closed vessel. The mole lists gi <<cut 41 chars by kit>>

```python
import pyrmathcombustion as api

velocity = api.characteristic_velocity(1.4, 287.0, 3000.0)
print(f"characteristic_velocity = {velocity:.15g}")
ratio = api.explosion_pressure_ratio([1.0, 2.0], 300.0, [2.0, 2.0], 1200.0)
print(f"explosion_pressure_ratio = {ratio:.15g}")
```

Output:

```text
characteristic_velocity = 1355.13104901334
explosion_pressure_ratio = 5.33333333333333
```
This program shows an error. The first argument `gamma` must be above 1:

```python
import pyrmathcombustion as api

try:
    api.characteristic_velocity(1.0, 287.0, 3000.0)
except api.InvalidInput as error:
    print(f"error: {error.name} {error.reason}")
```

Output:

```text
error: gamma must be finite and above the lower bound
```
## Functions

Each function has a 64-bit form (Python `float`) and a 32-bit form with the suffix `_f32`. Click a name to go to its section.

| Group | Functions |
|---|---|
| Mixture properties | [`mixture_cp_r`](#mixture_cp_r), [`mixture_h_r`](#mixture_h_r), [`mixture_s_r`](#mixture_s_r), [`mixture_u_r`](#mixture_u_r), [`temperature_from_enthalpy`](#temperature_from_enthalpy), [`temperature_from_entropy`](#te <<cut 103 chars by kit>>
| Chemical equilibrium | [`equilibrium_work_len`](#equilibrium_work_len), [`equilibrium_tp`](#equilibrium_tp), [`equilibrium_hp`](#equilibrium_hp), [`equilibrium_sp`](#equilibrium_sp), [`element_totals`](#element_totals), [`solve_dense`](#s <<cut 13 chars by kit>>
| Flames and explosions | [`flame_temperature_hp`](#flame_temperature_hp), [`flame_temperature_uv`](#flame_temperature_uv), [`flame_temperature_hp_loss`](#flame_temperature_hp_loss), [`preheat_temperature_hp`](#preheat_temperature_hp), [`ex <<cut 88 chars by kit>>
| Mixture ratios | [`stoichiometric_ratio`](#stoichiometric_ratio), [`equivalence_ratio`](#equivalence_ratio) |
| Reactions and rates | [`reaction_h_r`](#reaction_h_r), [`reaction_s_r`](#reaction_s_r), [`reaction_cp_r`](#reaction_cp_r), [`reaction_ln_kp`](#reaction_ln_kp), [`reaction_ln_kc`](#reaction_ln_kc), [`arrhenius_rate`](#arrhenius_rate), [`re <<cut 225 chars by kit>>
| Rockets | [`rocket_frozen`](#rocket_frozen), [`rocket_shifting`](#rocket_shifting), [`characteristic_velocity`](#characteristic_velocity), [`thrust_coefficient`](#thrust_coefficient), [`exhaust_velocity`](#exhaust_velocity) |
| Nozzle flow and shocks | [`area_ratio_from_mach`](#area_ratio_from_mach), [`pressure_ratio_from_mach`](#pressure_ratio_from_mach), [`mach_from_area_ratio`](#mach_from_area_ratio), [`normal_shock`](#normal_shock), [`mach_from_shock_pressur <<cut 44 chars by kit>>

### Species setup

A species is one kind of molecule. Many functions need the heat properties of each species.
The package holds no species data. Use your own checked data for a real gas.
The [Python guide](https://github.com/ricemath/ricemath-combustion/blob/main/docs/python.md#api) explains how to make species records, an equilibrium system and solver options.

The examples marked `# uses species setup` assume these objects:

- `thermo`: two synthetic species, X and X2. These are example gases, not real substances.
- Each species is valid from 200 K to 6000 K. Its heat capacity divided by R is constant.
- For X, `cp/R = 2.5`, `h/R = 0 K` and `s/R = 20` at 298.15 K.
- For X2, `cp/R = 3.5`, `h/R = -1000 K` and `s/R = 30` at 298.15 K.
- At temperature `t`, use `h/R = h0/R + (cp/R) * (t - 298.15)` and `s/R = s0/R + (cp/R) * ln(t / 298.15)`. Here `ln` is the natural logarithm.
- `system`: these species, the formula row `[1.0, 2.0]`, and an element total of `[2.0]` mol of X atoms.
- `options`: a solver tolerance `tol = 1e-10` and a step limit `max_iter = 100`. The tolerance sets when the solver stops.
- `api`: the package imported as in Install.

A `Sequence` is an ordered group, such as a list. A `MutableSequence` is a group whose values you can change, such as a list.
A result dataclass is an object with named fields. An immutable result has fields that you cannot change.
All number inputs must be finite: do not use infinity or `nan` (not a number).

The [word list](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/functions.md#words-to-know) explains heat capacity, enthalpy, entropy, equilibrium, Mach number and nozzle terms.

The words in the unit column: "mol" is moles, "mol K" is moles times kelvin, "none" is a number with no unit. R is the gas constant. The page `functions.md` of the library has the [list of words](https://github.com/ricemath/ricemath-combust <<cut 39 chars by kit>>

#### Mixture properties

### `mixture_cp_r`

- **In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

- **Call:** `mixture_cp_r(thermo: Sequence[object], n: MutableSequence[float], t: float) -> float`. The 32-bit form `mixture_cp_r_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | Each 0 or more; total above 0; one value for each species. |
| `t` | `float` | K | The temperature. | Above 0 and inside the range of every species. |

- **Result:** `float`. The heat capacity divided by R, in the unit of `n` (moles).
- **Errors:**
  - Possible causes: `n` has the wrong length or a bad number, `t` is not valid, or `t` is outside the range of a species.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `OutOfRange` (also `ValueError`): a temperature is outside the range of a species. Use a temperature inside that range.
- **Example:**

```python
# uses species setup
value = api.mixture_cp_r(thermo, [1.0, 2.0], 1000.0)
print(f"mixture_cp_r = {value:.10g}")
```

Output:

```text
mixture_cp_r = 9.5
```

- **Method:** It adds the heat capacity of each species, weighted by its moles.

### `mixture_h_r`

- **In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

- **Call:** `mixture_h_r(thermo: Sequence[object], n: MutableSequence[float], t: float) -> float`. The 32-bit form `mixture_h_r_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | Each 0 or more; total above 0; one value for each species. |
| `t` | `float` | K | The temperature. | Above 0 and inside the range of every species. |

- **Result:** `float`. The enthalpy divided by R, in mole kelvin.
- **Errors:**
  - Possible causes: `n` is not valid, `t` is not valid, or `t` is outside a species range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `OutOfRange` (also `ValueError`): a temperature is outside the range of a species. Use a temperature inside that range.
- **Example:**

```python
# uses species setup
value = api.mixture_h_r(thermo, [1.0, 2.0], 1000.0)
print(f"mixture_h_r = {value:.10g}")
```

Output:

```text
mixture_h_r = 4667.575
```

- **Method:** It adds the enthalpy of each species, weighted by its moles.

### `mixture_s_r`

- **In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

- **Call:** `mixture_s_r(thermo: Sequence[object], n: MutableSequence[float], t: float, p_ratio: float) -> float`. The 32-bit form `mixture_s_r_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | Each 0 or more; total above 0; one value for each species. |
| `t` | `float` | K | The temperature. | Above 0 and inside the range of every species. |
| `p_ratio` | `float` | none | The pressure divided by the pressure of the species data. | Above 0. |

- **Result:** `float`. The entropy divided by R, with the term for the mixing of the species.
- **Errors:**
  - Possible causes: `n`, `t` or `p_ratio` is not valid, or `t` is outside a species range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `OutOfRange` (also `ValueError`): a temperature is outside the range of a species. Use a temperature inside that range.
- **Example:**

```python
# uses species setup
value = api.mixture_s_r(thermo, [1.0, 2.0], 1000.0, 1.0)
print(f"mixture_s_r = {value:.10g}")
```

Output:

```text
mixture_s_r = 93.40604886
```

- **Method:** It adds the entropy of each species, the mixing term and the pressure term.

### `mixture_u_r`

- **In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

- **Call:** `mixture_u_r(thermo: Sequence[object], n: MutableSequence[float], t: float) -> float`. The 32-bit form `mixture_u_r_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | Each 0 or more; total above 0; one value for each species. |
| `t` | `float` | K | The temperature. | Above 0 and inside the range of every species. |

- **Result:** `float`. The internal energy divided by R, in mole kelvin.
- **Errors:**
  - Possible causes: `n` or
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 80511 bytes)
