# pyrmathcombustion

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-combustion/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-combustion/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-combustion/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-combustion/blob/main/vb/README.md)

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle. Engineers who design engines, burners and rockets use it. Students and researchers use it too. For example, you can ask: "If I burn hydrogen in oxygen at a set pressure, how hot is the flame, and how much water is in it?" You give the library the data of each gas. The library does the sums and gives you the answer.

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

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (CPython 3.11 and later) | Wheel | On PyPI |
| Other systems with Rust (for example FreeBSD, riscv64 or ppc64le) | Source package | Build from source with `pip install .` |
| Free-threaded Python (3.14t) | Wheel for free-threaded Python | Build from source with `pip install .` |

For more, read the [install guide](https://github.com/ricemath/ricemath-combustion/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-combustion/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-combustion/blob/main/docs/python-notes.md). Build details are in the [Python guide](https://github.com/ricemath/ricemath-combustion/blob/main/docs/python.md).

## Quick start

This program gets two results. The first uses a heat capacity ratio (`gamma`) of 1.4, a gas constant per kilogram of 287 J/(kg K), and a chamber temperature of 3000 K. The second gives the pressure rise in a closed vessel. The mole lists give the amounts before and after the burn.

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
| Mixture properties | [`mixture_cp_r`](#mixture_cp_r), [`mixture_h_r`](#mixture_h_r), [`mixture_s_r`](#mixture_s_r), [`mixture_u_r`](#mixture_u_r), [`temperature_from_enthalpy`](#temperature_from_enthalpy), [`temperature_from_entropy`](#temperature_from_entropy), [`frozen_gamma`](#frozen_gamma), [`frozen_sound_speed`](#frozen_sound_speed) |
| Chemical equilibrium | [`equilibrium_work_len`](#equilibrium_work_len), [`equilibrium_tp`](#equilibrium_tp), [`equilibrium_hp`](#equilibrium_hp), [`equilibrium_sp`](#equilibrium_sp), [`element_totals`](#element_totals), [`solve_dense`](#solve_dense) |
| Flames and explosions | [`flame_temperature_hp`](#flame_temperature_hp), [`flame_temperature_uv`](#flame_temperature_uv), [`flame_temperature_hp_loss`](#flame_temperature_hp_loss), [`preheat_temperature_hp`](#preheat_temperature_hp), [`explosion_pressure_ratio`](#explosion_pressure_ratio), [`cj_detonation`](#cj_detonation) |
| Mixture ratios | [`stoichiometric_ratio`](#stoichiometric_ratio), [`equivalence_ratio`](#equivalence_ratio) |
| Reactions and rates | [`reaction_h_r`](#reaction_h_r), [`reaction_s_r`](#reaction_s_r), [`reaction_cp_r`](#reaction_cp_r), [`reaction_ln_kp`](#reaction_ln_kp), [`reaction_ln_kc`](#reaction_ln_kc), [`arrhenius_rate`](#arrhenius_rate), [`reverse_rate_constant`](#reverse_rate_constant), [`rate_of_progress`](#rate_of_progress), [`falloff_rate_lindemann`](#falloff_rate_lindemann), [`falloff_rate_troe`](#falloff_rate_troe), [`falloff_rate_sri`](#falloff_rate_sri) |
| Rockets | [`rocket_frozen`](#rocket_frozen), [`rocket_shifting`](#rocket_shifting), [`characteristic_velocity`](#characteristic_velocity), [`thrust_coefficient`](#thrust_coefficient), [`exhaust_velocity`](#exhaust_velocity) |
| Nozzle flow and shocks | [`area_ratio_from_mach`](#area_ratio_from_mach), [`pressure_ratio_from_mach`](#pressure_ratio_from_mach), [`mach_from_area_ratio`](#mach_from_area_ratio), [`normal_shock`](#normal_shock), [`mach_from_shock_pressure_ratio`](#mach_from_shock_pressure_ratio) |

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

The words in the unit column: "mol" is moles, "mol K" is moles times kelvin, "none" is a number with no unit. R is the gas constant. The page `functions.md` of the library has the [list of words](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/functions.md).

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
  - Possible causes: `n` or `t` is not valid, or `t` is outside a species range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `OutOfRange` (also `ValueError`): a temperature is outside the range of a species. Use a temperature inside that range.
- **Example:**

```python
# uses species setup
value = api.mixture_u_r(thermo, [1.0, 2.0], 1000.0)
print(f"mixture_u_r = {value:.10g}")
```

Output:

```text
mixture_u_r = 1667.575
```

- **Method:** It takes the enthalpy and subtracts the moles times the temperature.

### `temperature_from_enthalpy`

- **In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

- **Call:** `temperature_from_enthalpy(thermo: Sequence[object], n: MutableSequence[float], h_r: float) -> float`. The 32-bit form `temperature_from_enthalpy_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | Each 0 or more; total above 0. |
| `h_r` | `float` | mol K | The enthalpy divided by the gas constant R. | Inside the range of the species data. |

- **Result:** `float`. The temperature in K.
- **Errors:**
  - Possible causes: `n` or `h_r` is not valid, the species ranges do not overlap, `h_r` is outside the range, or the search does not finish in 200 steps.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoSolution` (also `ArithmeticError`): no temperature in the search range gives the requested state. Change the requested value or the species data.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. Use data that give a smooth solution inside the stated range.
- **Example:**

```python
# uses species setup
value = api.temperature_from_enthalpy(thermo, [1.0, 2.0], 6773.125)
print(f"temperature_from_enthalpy = {value:.10g}")
```

Output:

```text
temperature_from_enthalpy = 1221.636842
```

- **Method:** It searches the temperature range with a bracketing root search.

### `temperature_from_entropy`

- **In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

- **Call:** `temperature_from_entropy(thermo: Sequence[object], n: MutableSequence[float], s_r: float, p_ratio: float) -> float`. The 32-bit form `temperature_from_entropy_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | Each 0 or more; total above 0; one value for each species. |
| `s_r` | `float` | mol | The entropy divided by the gas constant R. | Inside the range of the species data. |
| `p_ratio` | `float` | none | The pressure divided by the pressure of the species data. | Above 0. |

- **Result:** `float`. The temperature in K.
- **Errors:**
  - Possible causes: an input is not valid, the species ranges do not overlap, `s_r` is outside the range, or the search does not finish in 200 steps.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoSolution` (also `ArithmeticError`): no temperature in the search range gives the requested state. Change the requested value or the species data.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. Use data that give a smooth solution inside the stated range.
- **Example:**

```python
# uses species setup
value = api.temperature_from_entropy(thermo, [1.0, 2.0], 93.4, 1.0)
print(f"temperature_from_entropy = {value:.10g}")
```

Output:

```text
temperature_from_entropy = 999.3634808
```

- **Method:** It searches the temperature range with a bracketing root search.

### `frozen_gamma`

- **In plain words:** Tells you the gamma of a mixture at one temperature when its make-up stays fixed.

- **Call:** `frozen_gamma(thermo: Sequence[object], n: MutableSequence[float], t: float) -> float`. The 32-bit form `frozen_gamma_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | Each 0 or more; total above 0; one value for each species. |
| `t` | `float` | K | The temperature. | Above 0 and inside the range of every species. |

- **Result:** `float`. Gamma, with no unit.
- **Errors:**
  - Possible causes: `n` or `t` is not valid, or `t` is outside a species range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `OutOfRange` (also `ValueError`): a temperature is outside the range of a species. Use a temperature inside that range.
- **Example:**

```python
# uses species setup
value = api.frozen_gamma(thermo, [1.0, 2.0], 1000.0)
print(f"frozen_gamma = {value:.10g}")
```

Output:

```text
frozen_gamma = 1.461538462
```

- **Method:** It divides the heat capacity by the heat capacity minus the total moles.

### `frozen_sound_speed`

- **In plain words:** Tells you how fast sound moves in a mixture whose make-up stays fixed.

- **Call:** `frozen_sound_speed(thermo: Sequence[object], n: MutableSequence[float], molar_mass: MutableSequence[float], t: float) -> float`. The 32-bit form `frozen_sound_speed_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | Each 0 or more; total above 0; one value for each species. |
| `molar_mass` | `MutableSequence[float]` | kg/mol | The mass of one mole of each species. | Each above 0. |
| `t` | `float` | K | The temperature. | Above 0 and inside every species range. |

- **Result:** `float`. The speed of sound in m/s.
- **Errors:**
  - Possible causes: `n`, `molar_mass` or `t` is not valid, or `t` is outside a species range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `OutOfRange` (also `ValueError`): a temperature is outside the range of a species. Use a temperature inside that range.
- **Example:**

```python
# uses species setup
value = api.frozen_sound_speed(thermo, [1.0, 2.0], [0.001, 0.002], 1000.0)
print(f"frozen_sound_speed = {value:.10g}")
```

Output:

```text
frozen_sound_speed = 2700.21187
```

- **Method:** It uses gamma, the gas constant, the temperature and the mean molar mass.

#### Chemical equilibrium

### `equilibrium_work_len`

- **In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

- **Call:** `equilibrium_work_len(elements: int, species: int) -> int`. The 32-bit form `equilibrium_work_len_f32` takes the same arguments in the same order. It takes integer counts and returns an `int`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | `int` | none | The number of elements. | At least 1. |
| `species` | `int` | none | The number of species. | At least 1. |

- **Result:** `int`. The length that the `work` list must have.
- **Errors:**
  - None. This function does not raise a calculation error.
- **Example:**

```python
import pyrmathcombustion as api

value = api.equilibrium_work_len(1, 2)
print(f"equilibrium_work_len = {value}")
```

Output:

```text
equilibrium_work_len = 10
```

- **Method:** It computes the size of the matrix and the vectors that the solver uses.

### `equilibrium_tp`

- **In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

- **Call:** `equilibrium_tp(system: object, t: float, p_ratio: float, options: object, n: MutableSequence[float], work: MutableSequence[float]) -> object`. The 32-bit form `equilibrium_tp_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `Equilibrium`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | `object` | none | The species and the atom totals of the mixture. | Use the records described in [Species setup](#species-setup). |
| `t` | `float` | K | The temperature. | Above 0 and inside the range of every species. |
| `p_ratio` | `float` | none | The pressure divided by the pressure of the species data. | Above 0. |
| `options` | `object` | none | The iteration settings: `tol` and `max_iter`. | Use the records described in [Species setup](#species-setup). |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | One value for each species. All positive finite values give a warm start; otherwise the solver chooses a start. |
| `work` | `MutableSequence[float]` | none | The work list. The function uses it as scratch space. | Length from `equilibrium_work_len(elements, species)`. |

- **Result:** `Equilibrium` (an immutable dataclass). The temperature, the total moles and the number of iterations. The moles of each species are in `n`.

  The fields of `Equilibrium` (the function also changes `work`):

  | Field | Type | Unit | Meaning |
  |---|---|---|---|
  | `t` | `float` | K | The temperature. |
  | `n_total` | `float` | mol | The total moles of gas. |
  | `iterations` | `int` | none | The number of solver steps. |
- **Errors:**
  - Possible causes: an input or a list size is not valid, the temperature ranges do not overlap, the iteration does not settle in the limit, or the matrix cannot be solved.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoSolution` (also `ArithmeticError`): no temperature in the search range gives the requested state. Change the requested value or the species data.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. For functions with `options`, you can also relax `tol`, raise `max_iter` or change the start values.
  - `Singular` (also `ArithmeticError`): the solver finds a zero pivot (a zero divisor in the matrix solve). Check that the matrix equations are independent. For an equilibrium system, check the species data and atom totals.
  - `OutOfRange` (also `ValueError`): `t` is outside the common species range. Use a temperature that every species supports.
- **Example:**

```python
# uses species setup
n = [1.0, 0.5]
work = [0.0] * api.equilibrium_work_len(1, 2)
result = api.equilibrium_tp(system, 2000.0, 1.0, options, n, work)
print(result)
print(f"n = {n[0]:.6g}, {n[1]:.6g}")
```

Output:

```text
Equilibrium(t=2000.0, n_total=1.9999691221127363, iterations=10)
n = 1.99994, 3.08779e-05
```

- **Method:** It minimizes the free energy of the gas with Newton steps, and keeps the atom totals fixed.

### `equilibrium_hp`

- **In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

- **Call:** `equilibrium_hp(system: object, h_r: float, p_ratio: float, options: object, n: MutableSequence[float], work: MutableSequence[float]) -> object`. The 32-bit form `equilibrium_hp_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `Equilibrium`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | `object` | none | The species and the atom totals of the mixture. | Use the records described in [Species setup](#species-setup). |
| `h_r` | `float` | mol K | The enthalpy divided by the gas constant R. | Inside the range of the species data. |
| `p_ratio` | `float` | none | The pressure divided by the pressure of the species data. | Above 0. |
| `options` | `object` | none | The iteration settings: `tol` and `max_iter`. | Use the records described in [Species setup](#species-setup). |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | One value for each species. All positive finite values give a warm start; otherwise the solver chooses a start. |
| `work` | `MutableSequence[float]` | none | The work list. The function uses it as scratch space. | Length from `equilibrium_work_len(elements, species)`. |

- **Result:** `Equilibrium` (an immutable dataclass). The temperature, the total moles and the iterations. The moles are in `n`. The fields are in the section of the first function that returns `Equilibrium`. The function also writes the moles of each species into the list `n`.
- **Errors:**
  - Possible causes: an input is not valid, `h_r` is outside the range of the data, or the inner solve fails.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoSolution` (also `ArithmeticError`): no temperature in the search range gives the requested state. Change the requested value or the species data.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. For functions with `options`, you can also relax `tol`, raise `max_iter` or change the start values.
  - `Singular` (also `ArithmeticError`): the solver finds a zero pivot (a zero divisor in the matrix solve). Check that the matrix equations are independent. For an equilibrium system, check the species data and atom totals.
- **Example:**

```python
# uses species setup
n = [1.0, 0.5]
work = [0.0] * api.equilibrium_work_len(1, 2)
result = api.equilibrium_hp(system, 5000.0, 1.0, options, n, work)
print(result)
print(f"n = {n[0]:.6g}, {n[1]:.6g}")
```

Output:

```text
Equilibrium(t=1298.1842794769457, n_total=1.9999314424561787, iterations=47)
n = 1.99986, 6.85575e-05
```

- **Method:** It searches the temperature at which the equilibrium mixture holds the given enthalpy.

### `equilibrium_sp`

- **In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

- **Call:** `equilibrium_sp(system: object, s_r: float, p_ratio: float, options: object, n: MutableSequence[float], work: MutableSequence[float]) -> object`. The 32-bit form `equilibrium_sp_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `Equilibrium`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | `object` | none | The species and the atom totals of the mixture. | Use the records described in [Species setup](#species-setup). |
| `s_r` | `float` | mol | The entropy divided by the gas constant R. | Inside the range of the species data. |
| `p_ratio` | `float` | none | The pressure divided by the pressure of the species data. | Above 0. |
| `options` | `object` | none | The iteration settings: `tol` and `max_iter`. | Use the records described in [Species setup](#species-setup). |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | One value for each species. All positive finite values give a warm start; otherwise the solver chooses a start. |
| `work` | `MutableSequence[float]` | none | The work list. The function uses it as scratch space. | Length from `equilibrium_work_len(elements, species)`. |

- **Result:** `Equilibrium` (an immutable dataclass). The temperature, the total moles and the iterations. The moles are in `n`. The fields are in the section of the first function that returns `Equilibrium`. The function also writes the moles of each species into the list `n`.
- **Errors:**
  - Possible causes: an input is not valid, `s_r` is outside the range of the data, or the inner solve fails.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoSolution` (also `ArithmeticError`): no temperature in the search range gives the requested state. Change the requested value or the species data.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. For functions with `options`, you can also relax `tol`, raise `max_iter` or change the start values.
  - `Singular` (also `ArithmeticError`): the solver finds a zero pivot (a zero divisor in the matrix solve). Check that the matrix equations are independent. For an equilibrium system, check the species data and atom totals.
- **Example:**

```python
# uses species setup
n = [1.0, 0.5]
work = [0.0] * api.equilibrium_work_len(1, 2)
result = api.equilibrium_sp(system, 42.8, 0.5, options, n, work)
print(result)
print(f"n = {n[0]:.6g}, {n[1]:.6g}")
```

Output:

```text
Equilibrium(t=395.6546900655939, n_total=1.9994622462536211, iterations=76)
n = 1.99892, 0.000537754
```

- **Method:** It searches the temperature at which the equilibrium mixture has the given entropy.

### `element_totals`

- **In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

- **Call:** `element_totals(formula: MutableSequence[float], n: MutableSequence[float], b: MutableSequence[float]) -> None`. The 32-bit form `element_totals_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns `None`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `formula` | `MutableSequence[float]` | none | The atoms of each element in each species, one row for each element. | Finite numbers. |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | Each 0 or more. |
| `b` | `MutableSequence[float]` | mol | The output list. The atom totals replace its numbers. | Not empty; one place for each element. |

- **Result:** nothing (`None`). The moles of atoms of each element, written into `b`.
- **Errors:**
  - Possible causes: `b` is empty, `n` has a bad number or the wrong size for `formula`, or a formula number is not finite.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

b = [0.0]
api.element_totals([1.0, 2.0], [1.0, 0.5], b)
print(f"b = {b[0]:.10g}")
```

Output:

```text
b = 2
```

- **Method:** It multiplies the formula matrix by the moles.

### `solve_dense`

- **In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

- **Call:** `solve_dense(n: int, a: MutableSequence[float], b: MutableSequence[float]) -> None`. The 32-bit form `solve_dense_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns `None`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number of equations. | At least 1. |
| `a` | `MutableSequence[float]` | none | The `n` by `n` matrix, row by row. The function changes it. | Finite numbers; length `n * n`. |
| `b` | `MutableSequence[float]` | none | The `n` right-hand numbers. The answer replaces them. | Finite numbers; length `n`. |

- **Result:** nothing (`None`). The answer replaces `b`. The function also changes the matrix `a`.
- **Errors:**
  - Possible causes: a size is wrong, a number is not finite, or the matrix is singular (has no single answer).
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `Singular` (also `ArithmeticError`): the solver finds a zero pivot (a zero divisor in the matrix solve). Check that the matrix equations are independent. For an equilibrium system, check the species data and atom totals.
- **Example:**

```python
import pyrmathcombustion as api

a = [2.0, 1.0, 1.0, 3.0]
b = [3.0, 5.0]
api.solve_dense(2, a, b)
print(f"b = {b[0]:.10g}, {b[1]:.10g}")
```

Output:

```text
b = 0.8, 1.4
```

- **Method:** Gaussian elimination with partial pivoting.

#### Flames and explosions

### `flame_temperature_hp`

- **In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

- **Call:** `flame_temperature_hp(thermo: Sequence[object], reactants: MutableSequence[float], t_reactants: float, products: MutableSequence[float]) -> float`. The 32-bit form `flame_temperature_hp_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `reactants` | `MutableSequence[float]` | mol | The moles of each species before the reaction. | Each 0 or more; total above 0. |
| `t_reactants` | `float` | K | The start temperature of the reactants. | Above 0; inside the common species range. |
| `products` | `MutableSequence[float]` | mol | The moles of each species after the reaction. | Each 0 or more; total above 0. |

- **Result:** `float`. The flame temperature in K.
- **Errors:**
  - Possible causes: an input is not valid, the species ranges do not overlap, the heat target is not reached in the range, or the search does not finish.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoSolution` (also `ArithmeticError`): no temperature in the search range gives the requested state. Change the requested value or the species data.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. Use data that give a smooth solution inside the stated range.
- **Example:**

```python
# uses species setup
value = api.flame_temperature_hp(thermo, [1.0, 0.5], 300.0, [1.0, 0.5])
print(f"flame_temperature_hp = {value:.10g}")
```

Output:

```text
flame_temperature_hp = 300
```

- **Method:** It finds the temperature at which the products hold the heat energy of the reactants.

### `flame_temperature_uv`

- **In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

- **Call:** `flame_temperature_uv(thermo: Sequence[object], reactants: MutableSequence[float], t_reactants: float, products: MutableSequence[float]) -> float`. The 32-bit form `flame_temperature_uv_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `reactants` | `MutableSequence[float]` | mol | The moles of each species before the reaction. | Each 0 or more; total above 0. |
| `t_reactants` | `float` | K | The start temperature of the reactants. | Above 0; inside the common species range. |
| `products` | `MutableSequence[float]` | mol | The moles of each species after the reaction. | Each 0 or more; total above 0. |

- **Result:** `float`. The flame temperature in K.
- **Errors:**
  - Possible causes: an input is not valid, the species ranges do not overlap, the energy target is not reached in the range, or the search does not finish.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoSolution` (also `ArithmeticError`): no temperature in the search range gives the requested state. Change the requested value or the species data.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. Use data that give a smooth solution inside the stated range.
- **Example:**

```python
# uses species setup
value = api.flame_temperature_uv(thermo, [1.0, 0.5], 300.0, [1.0, 0.5])
print(f"flame_temperature_uv = {value:.10g}")
```

Output:

```text
flame_temperature_uv = 300
```

- **Method:** It finds the temperature at which the products hold the internal energy of the reactants.

### `flame_temperature_hp_loss`

- **In plain words:** Tells you how hot a flame gets at constant pressure when some heat leaves the flame.

- **Call:** `flame_temperature_hp_loss(thermo: Sequence[object], reactants: MutableSequence[float], t_reactants: float, products: MutableSequence[float], heat_loss_r: float) -> float`. The 32-bit form `flame_temperature_hp_loss_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `reactants` | `MutableSequence[float]` | mol | The moles of each species before the reaction. | Each 0 or more; total above 0. |
| `t_reactants` | `float` | K | The start temperature of the reactants. | Above 0; inside the common species range. |
| `products` | `MutableSequence[float]` | mol | The moles of each species after the reaction. | Each 0 or more; total above 0. |
| `heat_loss_r` | `float` | mol K | The heat removed divided by R. A negative number adds heat. | Finite. |

- **Result:** `float`. The flame temperature in K.
- **Errors:**
  - Possible causes: an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoSolution` (also `ArithmeticError`): no temperature in the search range gives the requested state. Change the requested value or the species data.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. Use data that give a smooth solution inside the stated range.
- **Example:**

```python
# uses species setup
value = api.flame_temperature_hp_loss(thermo, [1.0, 0.5], 300.0, [1.0, 0.5], 100.0)
print(f"flame_temperature_hp_loss = {value:.10g}")
```

Output:

```text
flame_temperature_hp_loss = 276.4705882
```

- **Method:** It finds the temperature at which the products hold the heat of the reactants minus the loss.

### `preheat_temperature_hp`

- **In plain words:** Tells you how warm you must heat the reactants to reach a flame temperature that you want.

- **Call:** `preheat_temperature_hp(thermo: Sequence[object], reactants: MutableSequence[float], products: MutableSequence[float], t_flame: float) -> float`. The 32-bit form `preheat_temperature_hp_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `reactants` | `MutableSequence[float]` | mol | The moles of each species before the reaction. | Each 0 or more; total above 0. |
| `products` | `MutableSequence[float]` | mol | The moles of each species after the reaction. | Each 0 or more; total above 0. |
| `t_flame` | `float` | K | The wanted flame temperature. | Inside every species range. |

- **Result:** `float`. The start temperature of the reactants in K.
- **Errors:**
  - Possible causes: an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoSolution` (also `ArithmeticError`): no temperature in the search range gives the requested state. Change the requested value or the species data.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. Use data that give a smooth solution inside the stated range.
- **Example:**

```python
# uses species setup
value = api.preheat_temperature_hp(thermo, [1.0, 0.5], [1.0, 0.5], 1500.0)
print(f"preheat_temperature_hp = {value:.10g}")
```

Output:

```text
preheat_temperature_hp = 1500
```

- **Method:** It computes the heat of the products and searches for the reactant temperature with that heat.

### `explosion_pressure_ratio`

- **In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

- **Call:** `explosion_pressure_ratio(reactants: MutableSequence[float], t_reactants: float, products: MutableSequence[float], t_products: float) -> float`. The 32-bit form `explosion_pressure_ratio_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `reactants` | `MutableSequence[float]` | mol | The moles of each species before the reaction. | Each 0 or more; total above 0. |
| `t_reactants` | `float` | K | The start temperature of the reactants. | Above 0; inside the common species range. |
| `products` | `MutableSequence[float]` | mol | The moles of each species after the reaction. | Each 0 or more; total above 0. |
| `t_products` | `float` | K | The temperature of the products. | Above 0. |

- **Result:** `float`. The final pressure divided by the start pressure, with no unit.
- **Errors:**
  - Possible causes: a list or a temperature is not valid, or the lists differ in length.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

value = api.explosion_pressure_ratio([1.0, 2.0], 300.0, [2.0, 2.0], 1200.0)
print(f"explosion_pressure_ratio = {value:.10g}")
```

Output:

```text
explosion_pressure_ratio = 5.333333333
```

- **Method:** It uses the ideal gas law for the total moles and the temperatures.

### `cj_detonation`

- **In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

- **Call:** `cj_detonation(gamma: float, q_rt: float) -> object`. The 32-bit form `cj_detonation_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `Detonation`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `float` | none | The ratio of heat capacities of the gas. | Above 1. |
| `q_rt` | `float` | none | The heat released divided by R times the start temperature. | 0 or more. |

- **Result:** `Detonation` (an immutable dataclass). Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave.

  The fields of `Detonation`:

  | Field | Type | Unit | Meaning |
  |---|---|---|---|
  | `mach` | `float` | none | The Mach number of the wave. |
  | `p_ratio` | `float` | none | The pressure behind the wave divided by the pressure in front. |
  | `rho_ratio` | `float` | none | The density ratio. |
  | `t_ratio` | `float` | none | The temperature ratio. |
- **Errors:**
  - Possible causes: `gamma` or `q_rt` is not valid, or the result is not finite.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

print(api.cj_detonation(1.4, 10.0))
```

Output:

```text
Detonation(mach=3.9560573227817075, p_ratio=9.54606056566195, rho_ratio=1.639460532801421, t_ratio=5.822683971141508)
```

- **Method:** It uses the closed-form Chapman-Jouguet relations for a gas with one constant gamma.

#### Mixture ratios

### `stoichiometric_ratio`

- **In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

- **Call:** `stoichiometric_ratio(valence: MutableSequence[float], fuel: MutableSequence[float], oxidizer: MutableSequence[float]) -> float`. The 32-bit form `stoichiometric_ratio_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `valence` | `MutableSequence[float]` | none | The signed charge number of each element. | Finite numbers. |
| `fuel` | `MutableSequence[float]` | mol or kg | The atoms of each element in one unit of fuel. | Same length as `valence`. |
| `oxidizer` | `MutableSequence[float]` | mol or kg | The atoms of each element in one unit of oxidizer. | Same basis and length as `fuel`. |

- **Result:** `float`. The units of oxidizer for each unit of fuel.
- **Errors:**
  - Possible causes: the lists differ in length, a number is not finite, or the fuel and oxidizer sums have the wrong sign.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

value = api.stoichiometric_ratio([1.0, -2.0], [2.0, 0.0], [0.0, 2.0])
print(f"stoichiometric_ratio = {value:.10g}")
```

Output:

```text
stoichiometric_ratio = 0.5
```

- **Method:** It divides the valence sum of the fuel by the valence sum of the oxidizer.

### `equivalence_ratio`

- **In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

- **Call:** `equivalence_ratio(valence: MutableSequence[float], fuel: MutableSequence[float], oxidizer: MutableSequence[float], ratio: float) -> float`. The 32-bit form `equivalence_ratio_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `valence` | `MutableSequence[float]` | none | The signed charge number of each element. | Finite numbers. |
| `fuel` | `MutableSequence[float]` | mol or kg | The atoms of each element in one unit of fuel. | Same length as `valence`. |
| `oxidizer` | `MutableSequence[float]` | mol or kg | The atoms of each element in one unit of oxidizer. | Same basis and length as `fuel`. |
| `ratio` | `float` | none | The oxidizer to fuel ratio of the mixture. | Above 0. |

- **Result:** `float`. The equivalence ratio, with no unit.
- **Errors:**
  - Possible causes: the lists differ in length, a number is not finite, the fuel and oxidizer sums have the wrong sign, or `ratio` is not above 0.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

value = api.equivalence_ratio([1.0, -2.0], [2.0, 0.0], [0.0, 2.0], 0.5)
print(f"equivalence_ratio = {value:.10g}")
```

Output:

```text
equivalence_ratio = 1
```

- **Method:** It divides the stoichiometric ratio by your ratio.

#### Reactions and rates

### `reaction_h_r`

- **In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

- **Call:** `reaction_h_r(thermo: Sequence[object], nu: MutableSequence[float], t: float) -> float`. The 32-bit form `reaction_h_r_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `nu` | `MutableSequence[float]` | none | The coefficient of each species. Reactants are negative. | One finite value for each species. |
| `t` | `float` | K | The temperature. | Inside the range of every species. |

- **Result:** `float`. The reaction enthalpy divided by R, in K.
- **Errors:**
  - Possible causes: `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `OutOfRange` (also `ValueError`): a temperature is outside the range of a species. Use a temperature inside that range.
- **Example:**

```python
# uses species setup
value = api.reaction_h_r(thermo, [2.0, -1.0], 1000.0)
print(f"reaction_h_r = {value:.10g}")
```

Output:

```text
reaction_h_r = 2052.775
```

- **Method:** It adds the enthalpy of each species, weighted by its coefficient.

### `reaction_s_r`

- **In plain words:** Tells you how much the disorder of the energy changes in a reaction.

- **Call:** `reaction_s_r(thermo: Sequence[object], nu: MutableSequence[float], t: float) -> float`. The 32-bit form `reaction_s_r_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `nu` | `MutableSequence[float]` | none | The coefficient of each species. Reactants are negative. | One finite value for each species. |
| `t` | `float` | K | The temperature. | Above 0 and inside the range of every species. |

- **Result:** `float`. The reaction entropy divided by R, with no unit.
- **Errors:**
  - Possible causes: `nu` or `t` is not valid, or `t` is outside a species range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `OutOfRange` (also `ValueError`): a temperature is outside the range of a species. Use a temperature inside that range.
- **Example:**

```python
# uses species setup
value = api.reaction_s_r(thermo, [2.0, -1.0], 1000.0)
print(f"reaction_s_r = {value:.10g}")
```

Output:

```text
reaction_s_r = 11.81523785
```

- **Method:** It adds the entropy of each species, weighted by its coefficient.

### `reaction_cp_r`

- **In plain words:** Tells you how the heat of a reaction changes when the temperature rises.

- **Call:** `reaction_cp_r(thermo: Sequence[object], nu: MutableSequence[float], t: float) -> float`. The 32-bit form `reaction_cp_r_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `nu` | `MutableSequence[float]` | none | The coefficient of each species. Reactants are negative. | One finite value for each species. |
| `t` | `float` | K | The temperature. | Above 0 and inside the range of every species. |

- **Result:** `float`. The reaction heat capacity divided by R, with no unit.
- **Errors:**
  - Possible causes: `nu` or `t` is not valid, or `t` is outside a species range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `OutOfRange` (also `ValueError`): a temperature is outside the range of a species. Use a temperature inside that range.
- **Example:**

```python
# uses species setup
value = api.reaction_cp_r(thermo, [2.0, -1.0], 1000.0)
print(f"reaction_cp_r = {value:.10g}")
```

Output:

```text
reaction_cp_r = 1.5
```

- **Method:** It adds the heat capacity of each species, weighted by its coefficient.

### `reaction_ln_kp`

- **In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

- **Call:** `reaction_ln_kp(thermo: Sequence[object], nu: MutableSequence[float], t: float) -> float`. The 32-bit form `reaction_ln_kp_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `nu` | `MutableSequence[float]` | none | The coefficient of each species. Reactants are negative. | One finite value for each species. |
| `t` | `float` | K | The temperature. | Above 0 and inside the range of every species. |

- **Result:** `float`. The natural logarithm of the equilibrium constant, with no unit.
- **Errors:**
  - Possible causes: `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `OutOfRange` (also `ValueError`): a temperature is outside the range of a species. Use a temperature inside that range.
- **Example:**

```python
# uses species setup
value = api.reaction_ln_kp(thermo, [2.0, -1.0], 1000.0)
print(f"reaction_ln_kp = {value:.10g}")
```

Output:

```text
reaction_ln_kp = 9.762462845
```

- **Method:** It adds the free energy of each species, weighted by its coefficient, and changes the sign.

### `reaction_ln_kc`

- **In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

- **Call:** `reaction_ln_kc(thermo: Sequence[object], nu: MutableSequence[float], t: float, p_ref: float) -> float`. The 32-bit form `reaction_ln_kc_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `nu` | `MutableSequence[float]` | none | The coefficient of each species. Reactants are negative. | One finite value for each species. |
| `t` | `float` | K | The temperature. | Above 0 and inside the range of every species. |
| `p_ref` | `float` | Pa | The reference pressure. | Above 0. |

- **Result:** `float`. The natural logarithm of the concentration equilibrium constant, using concentrations in mol/m3. The logarithm has no unit.
- **Errors:**
  - Possible causes: `nu`, `p_ref` or `t` is not valid, or `t` is outside a species range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `OutOfRange` (also `ValueError`): a temperature is outside the range of a species. Use a temperature inside that range.
- **Example:**

```python
# uses species setup
value = api.reaction_ln_kc(thermo, [2.0, -1.0], 1000.0, 101325.0)
print(f"reaction_ln_kc = {value:.10g}")
```

Output:

```text
reaction_ln_kc = 12.26279954
```

- **Method:** It takes the logarithm of the pressure constant and adds a term for the change in moles.

### `arrhenius_rate`

- **In plain words:** Tells you how fast a reaction goes at a given temperature.

- **Call:** `arrhenius_rate(a: float, b: float, ea_r: float, t: float) -> float`. The 32-bit form `arrhenius_rate_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `float` | rate unit / K**b | The rate factor. | Above 0. |
| `b` | `float` | none | The temperature exponent. | Finite. |
| `ea_r` | `float` | K | The activation energy divided by R. | Finite. |
| `t` | `float` | K | The temperature. | Above 0. |

- **Result:** `float`. The forward rate constant. Its unit is the unit of `a` times K raised to `b`. Multiply the result by the concentration terms to get the forward reaction rate.
- **Errors:**
  - Possible causes: an input is not valid or the result is not finite.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

value = api.arrhenius_rate(1.0e6, 0.5, 5000.0, 1000.0)
print(f"arrhenius_rate = {value:.10g}")
```

Output:

```text
arrhenius_rate = 213072.5927
```

- **Method:** It evaluates the Arrhenius formula, `a * t**b * exp(-ea_r / t)`, with logarithms to limit overflow.

### `reverse_rate_constant`

- **In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

- **Call:** `reverse_rate_constant(kf: float, ln_kc: float) -> float`. The 32-bit form `reverse_rate_constant_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kf` | `float` | rate unit | The forward rate constant. | 0 or more. |
| `ln_kc` | `float` | none | The natural logarithm of the concentration equilibrium constant. | Finite. |

- **Result:** `float`. The reverse rate constant. Choose its unit so that the reverse rate has the same concentration per time unit as the forward rate.
- **Errors:**
  - Possible causes: an input is not valid or the result is not finite.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

value = api.reverse_rate_constant(2000.0, 1.5)
print(f"reverse_rate_constant = {value:.10g}")
```

Output:

```text
reverse_rate_constant = 446.2603203
```

- **Method:** It divides the forward rate constant by the equilibrium constant.

### `rate_of_progress`

- **In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

- **Call:** `rate_of_progress(kf: float, kr: float, conc: MutableSequence[float], nu: MutableSequence[float]) -> float`. The 32-bit form `rate_of_progress_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kf` | `float` | rate unit | The forward rate constant. | 0 or more. |
| `kr` | `float` | rate unit | The reverse rate constant. | 0 or more. |
| `conc` | `MutableSequence[float]` | mol/m3 | The concentration of each species. | Each 0 or more. |
| `nu` | `MutableSequence[float]` | none | The coefficient of each species. Reactants are negative. | One finite value for each species. |

- **Result:** `float`. The net rate in mol/(m3 s), when concentrations are in mol/m3 and the rate constants use seconds.
- **Errors:**
  - Possible causes: an input is not valid, the lists differ in length, or the result is not finite.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

value = api.rate_of_progress(2.0, 0.5, [1.0, 0.5], [-1.0, 1.0])
print(f"rate_of_progress = {value:.10g}")
```

Output:

```text
rate_of_progress = 1.75
```

- **Method:** It uses the law of mass action for the forward and the reverse step.

### `falloff_rate_lindemann`

- **In plain words:** Tells you the speed of a reaction that depends on pressure, with the simplest blending rule.

- **Call:** `falloff_rate_lindemann(k0: float, kinf: float, m: float) -> float`. The 32-bit form `falloff_rate_lindemann_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k0` | `float` | rate unit * m3/mol | The low-pressure rate constant. | Above 0. |
| `kinf` | `float` | rate unit | The high-pressure rate constant. | Above 0. |
| `m` | `float` | mol/m3 | The third-body concentration. | 0 or more, and finite. |

- **Result:** `float`. The rate constant, in the units of `kinf`.
- **Errors:**
  - Possible causes: an input is not valid or the result is not finite.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

value = api.falloff_rate_lindemann(1.5e3, 2.0e6, 40.0)
print(f"falloff_rate_lindemann = {value:.10g}")
```

Output:

```text
falloff_rate_lindemann = 58252.42718
```

- **Method:** It multiplies the high-pressure rate by `Pr / (1 + Pr)`, where `Pr` is `k0 * m / kinf`.

### `falloff_rate_troe`

- **In plain words:** Tells you the speed of a pressure-dependent reaction with the Troe correction.

- **Call:** `falloff_rate_troe(k0: float, kinf: float, m: float, t: float, a: float, t3: float, t1: float, t2: float, has_t2: int) -> float`. The 32-bit form `falloff_rate_troe_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Measured:** `falloff_rate_troe` also takes measured numbers (objects with `nominal` and `std_dev`) for each input in the order of the call; a `std_dev` that is negative, infinite or NaN raises `BadStdDev`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k0` | `float` | rate unit * m3/mol | The low-pressure rate constant. | Above 0. |
| `kinf` | `float` | rate unit | The high-pressure rate constant. | Above 0. |
| `m` | `float` | mol/m3 | The third-body concentration. | 0 or more, and finite. |
| `t` | `float` | K | The temperature. | Above 0. |
| `a` | `float` | none | The Troe center factor `a`. | Finite. |
| `t3` | `float` | K | The Troe temperature `T***`. | Above 0. |
| `t1` | `float` | K | The Troe temperature `T*`. | Above 0. |
| `t2` | `float` | K | The Troe temperature `T**`. | Finite. Read only when `has_t2` is 1. |
| `has_t2` | `int` | none | Whether to use `t2`. | 0 or 1. |

- **Result:** `float`. The rate constant, in the units of `kinf`.
- **Errors:**
  - Possible causes: an input is not valid, `has_t2` is not 0 or 1, the center factor is not positive, or the result is not finite.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

value = api.falloff_rate_troe(1.5e3, 2.0e6, 40.0, 1000.0, 0.6, 100.0, 2000.0, 5000.0, 1)
print(f"falloff_rate_troe = {value:.10g}")
```

Output:

```text
falloff_rate_troe = 36687.30768
```

- **Method:** It multiplies the Lindemann rate by the Troe broadening factor.

### `falloff_rate_sri`

- **In plain words:** Tells you the speed of a pressure-dependent reaction with the SRI correction.

- **Call:** `falloff_rate_sri(k0: float, kinf: float, m: float, t: float, a: float, b: float, c: float, d: float, e: float) -> float`. The 32-bit form `falloff_rate_sri_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Measured:** `falloff_rate_sri` also takes measured numbers (objects with `nominal` and `std_dev`) for each input in the order of the call; a `std_dev` that is negative, infinite or NaN raises `BadStdDev`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k0` | `float` | rate unit * m3/mol | The low-pressure rate constant. | Above 0. |
| `kinf` | `float` | rate unit | The high-pressure rate constant. | Above 0. |
| `m` | `float` | mol/m3 | The third-body concentration. | 0 or more, and finite. |
| `t` | `float` | K | The temperature. | Above 0. |
| `a` | `float` | none | The SRI parameter `a`. | Finite. |
| `b` | `float` | K | The SRI parameter `b`. | Finite. |
| `c` | `float` | K | The SRI parameter `c`. | Above 0. |
| `d` | `float` | none | The SRI parameter `d`. | Above 0. |
| `e` | `float` | none | The SRI parameter `e`. | Finite. |

- **Result:** `float`. The rate constant, in the units of `kinf`.
- **Errors:**
  - Possible causes: an input is not valid, the broadening base is not positive, or the result is not finite.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

value = api.falloff_rate_sri(1.5e3, 2.0e6, 40.0, 1000.0, 0.54, 201.0, 1024.0, 1.0, 0.0)
print(f"falloff_rate_sri = {value:.10g}")
```

Output:

```text
falloff_rate_sri = 54836.83918
```

- **Method:** It multiplies the Lindemann rate by the SRI broadening factor.

#### Rockets

### `rocket_frozen`

- **In plain words:** Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.

- **Call:** `rocket_frozen(thermo: Sequence[object], n: MutableSequence[float], molar_mass: MutableSequence[float], t_c: float, pc_pe: float) -> Rocket`. The 32-bit form `rocket_frozen_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `Rocket`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | `Sequence[object]` | none | The species, one record for each species. | At least one species. |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | Each 0 or more; total above 0; one value for each species. |
| `molar_mass` | `MutableSequence[float]` | kg/mol | The mass of one mole of each species. | Each above 0. |
| `t_c` | `float` | K | The chamber temperature. | Above 0. |
| `pc_pe` | `float` | none | The chamber pressure divided by the exit pressure. | Above 1. |

- **Result:** `Rocket` (an immutable dataclass). A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s).

  The fields of `Rocket`:

  | Field | Type | Unit | Meaning |
  |---|---|---|---|
  | `t_chamber` | `float` | K | The chamber temperature. |
  | `t_throat` | `float` | K | The throat temperature. |
  | `pt_pc` | `float` | none | The throat pressure divided by the chamber pressure. |
  | `t_exit` | `float` | K | The exit temperature. |
  | `velocity_exit` | `float` | m/s | The exit velocity. |
  | `area_ratio` | `float` | none | The exit area divided by the throat area. |
  | `cstar` | `float` | m/s | The characteristic velocity. |
  | `cf` | `float` | none | The thrust coefficient. |
  | `isp_vacuum` | `float` | m/s | The vacuum specific impulse, as a velocity. |
- **Errors:**
  - Possible causes: an input is not valid, a temperature is outside a species range, or an inner search fails.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `OutOfRange` (also `ValueError`): a temperature is outside the range of a species. Use a temperature inside that range.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. Use data that give a smooth solution inside the stated range.
  - `NoSolution` (also `ArithmeticError`): the chamber or an expansion state is outside the common temperature range. Check the species ranges, chamber state and pressure ratio.
- **Example:**

```python
# uses species setup
print(api.rocket_frozen(thermo, [1.0, 0.5], [0.001, 0.002], 3000.0, 100.0))
```

Output:

```text
Rocket(t_chamber=3000.0, t_throat=2357.14288106191, pt_pc=0.5049517163008193, t_exit=590.5258341859835, velocity_exit=9227.258652738257, area_ratio=6.534298011190233, cstar=6107.4893455497795, cf=1.5108104379194205, isp_vacuum=9626.340207578172)
```

- **Method:** It follows a smooth expansion with the heat capacity that changes with temperature, and finds the throat where the mass flow peaks.

### `rocket_shifting`

- **In plain words:** Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.

- **Call:** `rocket_shifting(system: object, molar_mass: MutableSequence[float], h_r: float, pc_ratio: float, pc_pe: float, options: object, n: MutableSequence[float], work: MutableSequence[float]) -> Rocket`. The 32-bit form `rocket_shifting_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `Rocket`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | `object` | none | The species and the atom totals of the mixture. | Use the records described in [Species setup](#species-setup). |
| `molar_mass` | `MutableSequence[float]` | kg/mol | The mass of one mole of each species. | Each above 0. |
| `h_r` | `float` | mol K | The enthalpy divided by the gas constant R. | Inside the range of the species data. |
| `pc_ratio` | `float` | none | The chamber pressure divided by the pressure of the species data. | Above 0. |
| `pc_pe` | `float` | none | The chamber pressure divided by the exit pressure. | Above 1. |
| `options` | `object` | none | The iteration settings: `tol` and `max_iter`. | Use the records described in [Species setup](#species-setup). |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | One value for each species. All positive finite values give a warm start; otherwise the solver chooses a start. |
| `work` | `MutableSequence[float]` | none | The work list. The function uses it as scratch space. | Length from `equilibrium_work_len(elements, species)`. |

- **Result:** `Rocket` (an immutable dataclass). A rocket result, as for `rocket_frozen`. The exit moles are in `n`. The fields are in the section of the first function that returns `Rocket`. The function also writes the moles of each species into the list `n`.
- **Errors:**
  - Possible causes: an input is not valid, an equilibrium solve fails, or the throat search fails.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. For functions with `options`, you can also relax `tol`, raise `max_iter` or change the start values.
  - `Singular` (also `ArithmeticError`): the solver finds a zero pivot (a zero divisor in the matrix solve). Check that the matrix equations are independent. For an equilibrium system, check the species data and atom totals.
  - `NoSolution` (also `ArithmeticError`): the chamber or an expansion state is outside the common temperature range. Check the species ranges, chamber state and pressure ratio.
  - `OutOfRange` (also `ValueError`): a temperature is outside a species range. Supply data for the required temperatures.
- **Example:**

```python
# uses species setup
n = [1.0, 0.5]
work = [0.0] * api.equilibrium_work_len(1, 2)
result = api.rocket_shifting(system, [0.001, 0.002], 15000.0, 1.0, 100.0, options, n, work)
print(result)
```

Output:

```text
Rocket(t_chamber=3298.1643861520492, t_throat=2473.62405876361, pt_pc=0.4871399671598312, t_exit=522.7237373302088, velocity_exit=10741.552292399505, area_ratio=5.610905879184444, cstar=7211.162473423349, cf=1.489572913103451, isp_vacuum=11146.163831578358)
```

- **Method:** It solves the chamber equilibrium and then solves equilibrium at the same entropy at each point of the expansion.

### `equilibrium_newton_tp`

- **In plain words:** Solve at fixed temperature and pressure.

- **Call:** `equilibrium_newton_tp(system: object, t: float, p_ratio: float, options: object, n: MutableSequence[float], work: MutableSequence[float]) -> object`. The 32-bit form `equilibrium_newton_tp_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns an `Equilibrium`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | `object` | none | The species and the atom totals of the mixture. | Use the records described in [Species setup](#species-setup). |
| `t` | `float` | K | The temperature. | Above 0 and inside the range of the species data. |
| `p_ratio` | `float` | none | The pressure divided by the pressure of the species data. | Above 0. |
| `options` | `object` | none | The iteration settings: `tol` and `max_iter`. | Use the records described in [Species setup](#species-setup). |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | One value for each species. All positive finite values give a warm start; otherwise the solver chooses a start. |
| `work` | `MutableSequence[float]` | none | The work list. The function uses it as scratch space. | Long enough for the solver; 4000 values are enough for small systems. A short list gives `InvalidInput` for `work`. |

- **Result:** `Equilibrium`: the temperature `t`, the total moles `n_total` and the number of `iterations`. The moles of each species are in `n`. The function also writes the moles of each species into the lists `n` (or `n_injector`, `n_combustor` and `n_exit`) and uses `work` as scratch space.
- **Errors:**
  - Possible causes: an input is not valid or the solver does not converge.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. For functions with `options`, you can also relax `tol`, raise `max_iter` or change the start values.
  - `Singular` (also `ArithmeticError`): the solver finds a zero pivot. Check the species data and atom totals.
  - `OutOfRange` (also `ValueError`): a temperature is outside a species range. Supply data for the required temperatures.
- **Example:**

```python
# uses species setup
result = api.equilibrium_newton_tp(system, 1000.0, 1.0, options, [1.0, 0.5], [0.0] * 4000)
print(result)
```

Output:

```text
Equilibrium(t=1000.0, n_total=1.9998848745741418, iterations=10)
```

- **Method:** It solves the equilibrium conditions with a Newton iteration; it gives the same state as `equilibrium_tp`.

### `equilibrium_newton_hp`

- **In plain words:** Solve at fixed enthalpy and pressure.

- **Call:** `equilibrium_newton_hp(system: object, h_r: float, p_ratio: float, t_start: float, options: object, n: MutableSequence[float], work: MutableSequence[float]) -> object`. The 32-bit form `equilibrium_newton_hp_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns an `Equilibrium`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | `object` | none | The species and the atom totals of the mixture. | Use the records described in [Species setup](#species-setup). |
| `h_r` | `float` | K | The enthalpy divided by the gas constant R. | Finite. |
| `p_ratio` | `float` | none | The pressure divided by the pressure of the species data. | Above 0. |
| `t_start` | `float` | K | The first guess of the temperature. | Above 0. |
| `options` | `object` | none | The iteration settings: `tol` and `max_iter`. | Use the records described in [Species setup](#species-setup). |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | One value for each species. All positive finite values give a warm start; otherwise the solver chooses a start. |
| `work` | `MutableSequence[float]` | none | The work list. The function uses it as scratch space. | Long enough for the solver; 4000 values are enough for small systems. A short list gives `InvalidInput` for `work`. |

- **Result:** `Equilibrium`: the temperature `t` that was found, the total moles `n_total` and the number of `iterations`. The moles of each species are in `n`. The function also writes the moles of each species into the lists `n` (or `n_injector`, `n_combustor` and `n_exit`) and uses `work` as scratch space.
- **Errors:**
  - Possible causes: an input is not valid or the solver does not converge.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. For functions with `options`, you can also relax `tol`, raise `max_iter` or change the start values.
  - `Singular` (also `ArithmeticError`): the solver finds a zero pivot. Check the species data and atom totals.
  - `OutOfRange` (also `ValueError`): a temperature is outside a species range. Supply data for the required temperatures.
- **Example:**

```python
# uses species setup
result = api.equilibrium_newton_hp(system, 1000.0, 1.0, 1000.0, options, [1.0, 0.5], [0.0] * 4000)
print(result)
```

Output:

```text
Equilibrium(t=498.2983865709172, n_total=1.999429380118388, iterations=9)
```

- **Method:** It adds the temperature to the Newton unknowns and keeps the enthalpy fixed.

### `equilibrium_newton_sp`

- **In plain words:** Solve at fixed entropy and pressure.

- **Call:** `equilibrium_newton_sp(system: object, s_r: float, p_ratio: float, t_start: float, options: object, n: MutableSequence[float], work: MutableSequence[float]) -> object`. The 32-bit form `equilibrium_newton_sp_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns an `Equilibrium`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | `object` | none | The species and the atom totals of the mixture. | Use the records described in [Species setup](#species-setup). |
| `s_r` | `float` | none | The entropy divided by the gas constant R. | Finite. |
| `p_ratio` | `float` | none | The pressure divided by the pressure of the species data. | Above 0. |
| `t_start` | `float` | K | The first guess of the temperature. | Above 0. |
| `options` | `object` | none | The iteration settings: `tol` and `max_iter`. | Use the records described in [Species setup](#species-setup). |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | One value for each species. All positive finite values give a warm start; otherwise the solver chooses a start. |
| `work` | `MutableSequence[float]` | none | The work list. The function uses it as scratch space. | Long enough for the solver; 4000 values are enough for small systems. A short list gives `InvalidInput` for `work`. |

- **Result:** `Equilibrium`: the temperature `t` that was found, the total moles `n_total` and the number of `iterations`. The moles of each species are in `n`. The function also writes the moles of each species into the lists `n` (or `n_injector`, `n_combustor` and `n_exit`) and uses `work` as scratch space.
- **Errors:**
  - Possible causes: an input is not valid or the solver does not converge.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. For functions with `options`, you can also relax `tol`, raise `max_iter` or change the start values.
  - `Singular` (also `ArithmeticError`): the solver finds a zero pivot. Check the species data and atom totals.
  - `OutOfRange` (also `ValueError`): a temperature is outside a species range. Supply data for the required temperatures.
- **Example:**

```python
# uses species setup
result = api.equilibrium_newton_sp(system, 50.0, 1.0, 1000.0, options, [1.0, 0.5], [0.0] * 4000)
print(result)
```

Output:

```text
Equilibrium(t=2203.0556903329752, n_total=1.999973962815865, iterations=11)
```

- **Method:** It adds the temperature to the Newton unknowns and keeps the entropy fixed.

### `equilibrium_derivatives`

- **In plain words:** Find heat capacity and sound gamma at equilibrium.

- **Call:** `equilibrium_derivatives(system: object, t: float, p_ratio: float, options: object, n: MutableSequence[float], work: MutableSequence[float]) -> object`. The 32-bit form `equilibrium_derivatives_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns an `EquilibriumDerivatives`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | `object` | none | The species and the atom totals of the mixture. | Use the records described in [Species setup](#species-setup). |
| `t` | `float` | K | The temperature. | Above 0 and inside the range of the species data. |
| `p_ratio` | `float` | none | The pressure divided by the pressure of the species data. | Above 0. |
| `options` | `object` | none | The iteration settings: `tol` and `max_iter`. | Use the records described in [Species setup](#species-setup). |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | One value for each species. All positive finite values give a warm start; otherwise the solver chooses a start. |
| `work` | `MutableSequence[float]` | none | The work list. The function uses it as scratch space. | Long enough for the solver; 4000 values are enough for small systems. A short list gives `InvalidInput` for `work`. |

- **Result:** `EquilibriumDerivatives` (an immutable dataclass): the solved `equilibrium`, the heat capacities `cp_r` and `cv_r`, the slopes `dlnv_dlnt` and `dlnv_dlnp`, and the ratios `gamma` and `gamma_s`. The function also writes the moles of each species into the lists `n` (or `n_injector`, `n_combustor` and `n_exit`) and uses `work` as scratch space.
- **Errors:**
  - Possible causes: an input is not valid or the solver does not converge.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. For functions with `options`, you can also relax `tol`, raise `max_iter` or change the start values.
  - `Singular` (also `ArithmeticError`): the solver finds a zero pivot. Check the species data and atom totals.
  - `OutOfRange` (also `ValueError`): a temperature is outside a species range. Supply data for the required temperatures.
- **Example:**

```python
# uses species setup
result = api.equilibrium_derivatives(system, 1000.0, 1.0, options, [1.0, 0.5], [0.0] * 4000)
print(result)
```

Output:

```text
EquilibriumDerivatives(equilibrium=Equilibrium(t=1000.0, n_total=1.9998848745741409, iterations=10), cp_r=5.000312353417279, cv_r=3.000070005472971, dlnv_dlnt=1.0001181496944338, dlnv_dlnp=-1.0000575560859977, gamma=1.6667318910209774, gamma_s=1.6666359659779928)
```

- **Method:** It solves the equilibrium and then solves the linear equations for the derivatives of the make-up.

### `equilibrium_sound_speed`

- **In plain words:** Find sound speed at equilibrium.

- **Call:** `equilibrium_sound_speed(system: object, t: float, p_ratio: float, molar_mass: MutableSequence[float], options: object, n: MutableSequence[float], work: MutableSequence[float]) -> float`. The 32-bit form `equilibrium_sound_speed_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | `object` | none | The species and the atom totals of the mixture. | Use the records described in [Species setup](#species-setup). |
| `t` | `float` | K | The temperature. | Above 0 and inside the range of the species data. |
| `p_ratio` | `float` | none | The pressure divided by the pressure of the species data. | Above 0. |
| `molar_mass` | `MutableSequence[float]` | kg/mol | The mass of one mole of each species. | Each above 0. |
| `options` | `object` | none | The iteration settings: `tol` and `max_iter`. | Use the records described in [Species setup](#species-setup). |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | One value for each species. All positive finite values give a warm start; otherwise the solver chooses a start. |
| `work` | `MutableSequence[float]` | none | The work list. The function uses it as scratch space. | Long enough for the solver; 4000 values are enough for small systems. A short list gives `InvalidInput` for `work`. |

- **Result:** `float`: the speed of sound in m/s. The function also writes the moles of each species into the lists `n` (or `n_injector`, `n_combustor` and `n_exit`) and uses `work` as scratch space.
- **Errors:**
  - Possible causes: an input is not valid or the solver does not converge.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. For functions with `options`, you can also relax `tol`, raise `max_iter` or change the start values.
  - `Singular` (also `ArithmeticError`): the solver finds a zero pivot. Check the species data and atom totals.
  - `OutOfRange` (also `ValueError`): a temperature is outside a species range. Supply data for the required temperatures.
- **Example:**

```python
# uses species setup
result = api.equilibrium_sound_speed(
    system, 1000.0, 1.0, [0.001, 0.002], options, [1.0, 0.5], [0.0] * 4000
)
print(result)
```

Output:

```text
3722.4165242727863
```

- **Method:** It uses `gamma_s` of `equilibrium_derivatives` and the mean molar mass.

### `equilibrium_condensed_tp`

- **In plain words:** Finds the gas and solid or liquid amounts at a given temperature and pressure.

- **Call:** `equilibrium_condensed_tp(system: object, gas_species: int, t: float, p_ratio: float, options: object, n: MutableSequence[float], work: MutableSequence[float]) -> object`. The 32-bit form `equilibrium_condensed_tp_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns an `Equilibrium`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | `object` | none | The species and the atom totals of the mixture. | Use the records described in [Species setup](#species-setup). |
| `gas_species` | `int` | none | The number of species that are gas. The species after them are condensed. | From 0 to the number of species. |
| `t` | `float` | K | The temperature. | Above 0 and inside the range of the species data. |
| `p_ratio` | `float` | none | The pressure divided by the pressure of the species data. | Above 0. |
| `options` | `object` | none | The iteration settings: `tol` and `max_iter`. | Use the records described in [Species setup](#species-setup). |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | One value for each species. All positive finite values give a warm start; otherwise the solver chooses a start. |
| `work` | `MutableSequence[float]` | none | The work list. The function uses it as scratch space. | Long enough for the solver; 4000 values are enough for small systems. A short list gives `InvalidInput` for `work`. |

- **Result:** `Equilibrium`: the temperature `t`, the total moles `n_total` and the number of `iterations`. The moles of each species are in `n`. The function also writes the moles of each species into the lists `n` (or `n_injector`, `n_combustor` and `n_exit`) and uses `work` as scratch space.
- **Errors:**
  - Possible causes: an input is not valid or the solver does not converge.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. For functions with `options`, you can also relax `tol`, raise `max_iter` or change the start values.
  - `Singular` (also `ArithmeticError`): the solver finds a zero pivot. Check the species data and atom totals.
  - `OutOfRange` (also `ValueError`): a temperature is outside a species range. Supply data for the required temperatures.
- **Example:**

```python
# uses species setup
result = api.equilibrium_condensed_tp(system, 1, 1000.0, 1.0, options, [1.0, 0.5], [0.0] * 4000)
print(result)
```

Output:

```text
Equilibrium(t=1000.0, n_total=1.9999999999999987, iterations=6)
```

- **Method:** It solves the gas equilibrium and adds or drops the condensed species until the conditions hold.

### `equilibrium_ions_tp`

- **In plain words:** Finds charged gas amounts while keeping total charge zero.

- **Call:** `equilibrium_ions_tp(system: object, charges: MutableSequence[float], electron: int, t: float, p_ratio: float, options: object, n: MutableSequence[float], work: MutableSequence[float]) -> object`. The 32-bit form `equilibrium_ions_tp_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns an `Equilibrium`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | `object` | none | The species and the atom totals of the mixture. | Use the records described in [Species setup](#species-setup). |
| `charges` | `MutableSequence[float]` | e | The electric charge of each species, in units of the proton charge. | One whole number for each species; at least one positive. |
| `electron` | `int` | none | The index of the electron species. | The index of an atomless species of charge -1. |
| `t` | `float` | K | The temperature. | Above 0 and inside the range of the species data. |
| `p_ratio` | `float` | none | The pressure divided by the pressure of the species data. | Above 0. |
| `options` | `object` | none | The iteration settings: `tol` and `max_iter`. | Use the records described in [Species setup](#species-setup). |
| `n` | `MutableSequence[float]` | mol | The moles of each species. | One value for each species. All positive finite values give a warm start; otherwise the solver chooses a start. |
| `work` | `MutableSequence[float]` | none | The work list. The function uses it as scratch space. | Long enough for the solver; 4000 values are enough for small systems. A short list gives `InvalidInput` for `work`. |

- **Result:** `Equilibrium`: the temperature `t`, the total moles `n_total` and the number of `iterations`. The moles of each species are in `n`. The function also writes the moles of each species into the lists `n` (or `n_injector`, `n_combustor` and `n_exit`) and uses `work` as scratch space.
- **Errors:**
  - Possible causes: an input is not valid or the solver does not converge.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. For functions with `options`, you can also relax `tol`, raise `max_iter` or change the start values.
  - `Singular` (also `ArithmeticError`): the solver finds a zero pivot. Check the species data and atom totals.
  - `OutOfRange` (also `ValueError`): a temperature is outside a species range. Supply data for the required temperatures.
- **Example:**
  This example uses a system with no electron species, so it shows the error that the function gives. Use a system that has an atomless species of charge -1 for a real solve.

```python
# uses species setup
try:
    api.equilibrium_ions_tp(system, [1.0, 0.0], 1, 1000.0, 1.0, options, [1.0, 0.5], [0.0] * 4000)
except api.errors.InvalidInput as error:
    print(error)
```

Output:

```text
invalid_input: electron: must index an atomless species of charge -1
```

- **Method:** It adds the charge balance to the atom balance and solves for the ion and electron moles.

### `reflected_shock`

- **In plain words:** Find the shock that returns from a closed wall. The gas starts and ends at rest at the wall.

- **Call:** `reflected_shock(gamma: float, mach: float) -> object`. The 32-bit form `reflected_shock_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `Detonation`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `float` | none | The ratio of heat capacities of the gas. | Above 1. |
| `mach` | `float` | none | The Mach number of the incident shock. | At least 1. |

- **Result:** `Detonation` (an immutable dataclass): `mach`, `p_ratio`, `rho_ratio` and `t_ratio` of the reflected shock.
- **Errors:**
  - Possible causes: `gamma` or `mach` is not finite or not in its range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.

- **Example:**

```python
import pyrmathcombustion as api

print(api.reflected_shock(1.4, 2.0))
```

Output:

```text
Detonation(mach=1.7320508075688776, p_ratio=3.3333333333333344, rho_ratio=2.250000000000001, t_ratio=1.4814814814814814)
```

- **Method:** It uses the closed-form relations for a reflected shock.

### `rocket_finite_area`

- **In plain words:** Find the gas states and nozzle performance when the combustion chamber has a finite area.

- **Call:** `rocket_finite_area(system: object, molar_mass: MutableSequence[float], h_r: float, pinj_ratio: float, pinj_pe: float, ac_at: float, n_injector: MutableSequence[float], n_combustor: MutableSequence[float], n_exit: MutableSequence[float], work: MutableSequence[float]) -> object`. The 32-bit form `rocket_finite_area_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `FiniteAreaRocket`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | `object` | none | The species and the atom totals of the mixture. | Use the records described in [Species setup](#species-setup). |
| `molar_mass` | `MutableSequence[float]` | kg/mol | The mass of one mole of each species. | Each above 0. |
| `h_r` | `float` | K | The enthalpy divided by the gas constant R. | Finite. |
| `pinj_ratio` | `float` | none | The injector pressure divided by the pressure of the species data. | Above 0. |
| `pinj_pe` | `float` | none | The injector pressure divided by the exit pressure. | Above 1. |
| `ac_at` | `float` | none | The combustor area divided by the throat area. | Above 1. |
| `n_injector` | `MutableSequence[float]` | mol | The moles of each species at the injector. The function writes the result here. | One value for each species. |
| `n_combustor` | `MutableSequence[float]` | mol | The moles of each species at the end of the combustor. The function writes the result here. | One value for each species. |
| `n_exit` | `MutableSequence[float]` | mol | The moles of each species at the exit. The function writes the result here. | One value for each species. |
| `work` | `MutableSequence[float]` | none | The work list. The function uses it as scratch space. | Long enough for the solver; 4000 values are enough for small systems. A short list gives `InvalidInput` for `work`. |

- **Result:** `FiniteAreaRocket` (an immutable dataclass): `injector` and `combustor` (each a `CombustorState` with `t`, `p_ratio`, `velocity` and `n_total`), `p_inf_ratio` and `rocket` (a `Rocket`). The function also writes the moles of each species into the lists `n` (or `n_injector`, `n_combustor` and `n_exit`) and uses `work` as scratch space.
- **Errors:**
  - Possible causes: an input is not valid or the solver does not converge.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. For functions with `options`, you can also relax `tol`, raise `max_iter` or change the start values.
  - `Singular` (also `ArithmeticError`): the solver finds a zero pivot. Check the species data and atom totals.
  - `OutOfRange` (also `ValueError`): a temperature is outside a species range. Supply data for the required temperatures.
- **Example:**

```python
# uses species setup
result = api.rocket_finite_area(
    system,
    [0.001, 0.002],
    15000.0,
    1.0,
    100.0,
    2.0,
    [1.0, 0.5],
    [1.0, 0.5],
    [1.0, 0.5],
    [0.0] * 4000,
)
print(result)
```

Output:

```text
FiniteAreaRocket(injector=CombustorState(t=3298.1643861520492, p_ratio=1.0, velocity=0.0, n_total=1.9999869217312642), combustor=CombustorState(t=3203.237551916271, p_ratio=0.8709498758481345, velocity=1986.5202665911559, n_total=1.9999880401447305), p_inf_ratio=0.936916117358342, rocket=Rocket(t_chamber=3298.1634786372674, t_throat=2473.623124516823, pt_pc=0.48713982344765955, t_exit=536.5272834870609, velocity_exit=10714.80739547048, area_ratio=5.409237180707211, cstar=7211.162590739112, cf=1.4858640698562116, isp_vacuum=11131.140171471086))
```

- **Method:** It solves the injector state, the combustor state with momentum loss, and then the nozzle expansion.

### `rocket_finite_area_with_options`

- **In plain words:** Find the finite-area chamber and nozzle result with your chosen solve limits.

- **Call:** `rocket_finite_area_with_options(system: object, molar_mass: MutableSequence[float], h_r: float, pinj_ratio: float, pinj_pe: float, ac_at: float, options: object, n_injector: MutableSequence[float], n_combustor: MutableSequence[float], n_exit: MutableSequence[float], work: MutableSequence[float]) -> object`. The 32-bit form `rocket_finite_area_with_options_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `FiniteAreaRocket`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | `object` | none | The species and the atom totals of the mixture. | Use the records described in [Species setup](#species-setup). |
| `molar_mass` | `MutableSequence[float]` | kg/mol | The mass of one mole of each species. | Each above 0. |
| `h_r` | `float` | K | The enthalpy divided by the gas constant R. | Finite. |
| `pinj_ratio` | `float` | none | The injector pressure divided by the pressure of the species data. | Above 0. |
| `pinj_pe` | `float` | none | The injector pressure divided by the exit pressure. | Above 1. |
| `ac_at` | `float` | none | The combustor area divided by the throat area. | Above 1. |
| `options` | `object` | none | The iteration settings: `tol` and `max_iter`. | Use the records described in [Species setup](#species-setup). |
| `n_injector` | `MutableSequence[float]` | mol | The moles of each species at the injector. The function writes the result here. | One value for each species. |
| `n_combustor` | `MutableSequence[float]` | mol | The moles of each species at the end of the combustor. The function writes the result here. | One value for each species. |
| `n_exit` | `MutableSequence[float]` | mol | The moles of each species at the exit. The function writes the result here. | One value for each species. |
| `work` | `MutableSequence[float]` | none | The work list. The function uses it as scratch space. | Long enough for the solver; 4000 values are enough for small systems. A short list gives `InvalidInput` for `work`. |

- **Result:** `FiniteAreaRocket`, as for `rocket_finite_area`. The function also writes the moles of each species into the lists `n` (or `n_injector`, `n_combustor` and `n_exit`) and uses `work` as scratch space.
- **Errors:**
  - Possible causes: an input is not valid or the solver does not converge.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. For functions with `options`, you can also relax `tol`, raise `max_iter` or change the start values.
  - `Singular` (also `ArithmeticError`): the solver finds a zero pivot. Check the species data and atom totals.
  - `OutOfRange` (also `ValueError`): a temperature is outside a species range. Supply data for the required temperatures.
- **Example:**

```python
# uses species setup
result = api.rocket_finite_area_with_options(
    system,
    [0.001, 0.002],
    15000.0,
    1.0,
    100.0,
    2.0,
    options,
    [1.0, 0.5],
    [1.0, 0.5],
    [1.0, 0.5],
    [0.0] * 4000,
)
print(result)
```

Output:

```text
FiniteAreaRocket(injector=CombustorState(t=3298.1643861520492, p_ratio=1.0, velocity=0.0, n_total=1.9999869217312642), combustor=CombustorState(t=3203.2375519161833, p_ratio=0.8709498758481197, velocity=1986.520266591271, n_total=1.9999880401447345), p_inf_ratio=0.9369161173583384, rocket=Rocket(t_chamber=3298.1634786372674, t_throat=2473.6229278457554, pt_pc=0.48713972661984817, t_exit=536.5272834870514, velocity_exit=10714.807395470498, area_ratio=5.409237180707473, cstar=7211.162590738608, cf=1.485864069856318, isp_vacuum=11131.140171471097))
```

- **Method:** It is the method of `rocket_finite_area`, with the `tol` and `max_iter` of `options`.

### `characteristic_velocity`

- **In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

- **Call:** `characteristic_velocity(gamma: float, r_specific: float, t_c: float) -> float`. The 32-bit form `characteristic_velocity_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `float` | none | The ratio of heat capacities of the gas. | Above 1. |
| `r_specific` | `float` | J/(kg K) | The gas constant for one kilogram of the gas. | Above 0. |
| `t_c` | `float` | K | The chamber temperature. | Above 0. |

- **Result:** `float`. The characteristic velocity in m/s.
- **Errors:**
  - Possible causes: an input is not finite or not in its range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

value = api.characteristic_velocity(1.4, 287.0, 3000.0)
print(f"characteristic_velocity = {value:.10g}")
```

Output:

```text
characteristic_velocity = 1355.131049
```

- **Method:** It uses the closed-form relation for a gas with constant gamma.

### `thrust_coefficient`

- **In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

- **Call:** `thrust_coefficient(gamma: float, pe_pc: float, ambient_pc: float, area_ratio: float) -> float`. The 32-bit form `thrust_coefficient_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `float` | none | The ratio of heat capacities of the gas. | Above 1. |
| `pe_pc` | `float` | none | The exit pressure divided by the chamber pressure. | Above 0 and at most 1. |
| `ambient_pc` | `float` | none | The outside pressure divided by the chamber pressure. | 0 or more. |
| `area_ratio` | `float` | none | The exit area divided by the throat area. | At least 1. |

- **Result:** `float`. The thrust coefficient, with no unit.
- **Errors:**
  - Possible causes: an input is not finite or not in its range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

value = api.thrust_coefficient(1.4, 0.01, 0.0, 10.0)
print(f"thrust_coefficient = {value:.10g}")
```

Output:

```text
thrust_coefficient = 1.649690087
```

- **Method:** It uses the closed-form relation, with a term for the outside pressure.

### `exhaust_velocity`

- **In plain words:** Tells you how fast the gas leaves the nozzle.

- **Call:** `exhaust_velocity(gamma: float, r_specific: float, t_c: float, pe_pc: float) -> float`. The 32-bit form `exhaust_velocity_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `float` | none | The ratio of heat capacities of the gas. | Above 1. |
| `r_specific` | `float` | J/(kg K) | The gas constant for one kilogram of the gas. | Above 0. |
| `t_c` | `float` | K | The chamber temperature. | Above 0. |
| `pe_pc` | `float` | none | The exit pressure divided by the chamber pressure. | Above 0 and at most 1. |

- **Result:** `float`. The exit speed in m/s.
- **Errors:**
  - Possible causes: an input is not finite or not in its range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

value = api.exhaust_velocity(1.4, 287.0, 3000.0, 0.01)
print(f"exhaust_velocity = {value:.10g}")
```

Output:

```text
exhaust_velocity = 2100.033153
```

- **Method:** It uses the closed-form relation for an ideal, smooth expansion.

#### Nozzle flow and shocks

### `area_ratio_from_mach`

- **In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

- **Call:** `area_ratio_from_mach(gamma: float, mach: float) -> float`. The 32-bit form `area_ratio_from_mach_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `float` | none | The ratio of heat capacities of the gas. | Above 1. |
| `mach` | `float` | none | The Mach number. | Above 0. |

- **Result:** `float`. The local area divided by the throat area.
- **Errors:**
  - Possible causes: `gamma` or `mach` is not finite or not in its range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

value = api.area_ratio_from_mach(1.4, 2.0)
print(f"area_ratio_from_mach = {value:.10g}")
```

Output:

```text
area_ratio_from_mach = 1.6875
```

- **Method:** It uses the closed-form area-Mach relation.

### `pressure_ratio_from_mach`

- **In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

- **Call:** `pressure_ratio_from_mach(gamma: float, mach: float) -> float`. The 32-bit form `pressure_ratio_from_mach_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `float` | none | The ratio of heat capacities of the gas. | Above 1. |
| `mach` | `float` | none | The Mach number. | Above 0. |

- **Result:** `float`. The local pressure divided by the chamber pressure.
- **Errors:**
  - Possible causes: `gamma` or `mach` is not finite or not in its range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

value = api.pressure_ratio_from_mach(1.4, 2.0)
print(f"pressure_ratio_from_mach = {value:.10g}")
```

Output:

```text
pressure_ratio_from_mach = 0.1278045255
```

- **Method:** It uses the closed-form smooth-flow pressure relation.

### `mach_from_area_ratio`

- **In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

- **Call:** `mach_from_area_ratio(gamma: float, area_ratio: float, supersonic: bool) -> float`. The 32-bit form `mach_from_area_ratio_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `float` | none | The ratio of heat capacities of the gas. | Above 1. |
| `area_ratio` | `float` | none | The exit area divided by the throat area. | At least 1. |
| `supersonic` | `bool` | none | `True` for the faster answer, `False` for the slower one. | A bool or an integer. |

- **Result:** `float`. The Mach number. At area ratio 1 it is 1.
- **Errors:**
  - Possible causes: an input is not valid, the search has no answer in its range, or the search does not finish.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
  - `NoConvergence` (also `ArithmeticError`): the iteration stops at its limit. Check the input data and the requested state. Use data that give a smooth solution inside the stated range.
- **Example:**

```python
import pyrmathcombustion as api

value = api.mach_from_area_ratio(1.4, 2.0, True)
print(f"mach_from_area_ratio = {value:.10g}")
```

Output:

```text
mach_from_area_ratio = 2.197198122
```

- **Method:** It solves the area-Mach relation for the branch that you choose.

### `normal_shock`

- **In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

- **Call:** `normal_shock(gamma: float, mach: float) -> Shock`. The 32-bit form `normal_shock_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `Shock`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `float` | none | The ratio of heat capacities of the gas. | Above 1. |
| `mach` | `float` | none | The Mach number. | Above 0. |

- **Result:** `Shock` (an immutable dataclass). Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure.

  The fields of `Shock`:

  | Field | Type | Unit | Meaning |
  |---|---|---|---|
  | `mach` | `float` | none | The Mach number behind the shock. |
  | `p_ratio` | `float` | none | The pressure ratio. |
  | `rho_ratio` | `float` | none | The density ratio. |
  | `t_ratio` | `float` | none | The temperature ratio. |
  | `p0_ratio` | `float` | none | The total pressure ratio. |
- **Errors:**
  - Possible causes: `gamma` or `mach` is not finite or not in its range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

print(api.normal_shock(1.4, 2.0))
```

Output:

```text
Shock(mach=0.5773502691896257, p_ratio=4.5, rho_ratio=2.666666666666667, t_ratio=1.6874999999999998, p0_ratio=0.7208738614847447)
```

- **Method:** It uses the closed-form shock relations.

### `mach_from_shock_pressure_ratio`

- **In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

- **Call:** `mach_from_shock_pressure_ratio(gamma: float, p2_p1: float) -> float`. The 32-bit form `mach_from_shock_pressure_ratio_f32` takes the same arguments in the same order. It uses 32-bit numbers and returns a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | `float` | none | The ratio of heat capacities of the gas. | Above 1. |
| `p2_p1` | `float` | none | The pressure behind the shock divided by the pressure in front. | At least 1. |

- **Result:** `float`. The Mach number in front of the shock.
- **Errors:**
  - Possible causes: `gamma` or `p2_p1` is not finite or not in its range.
  - `InvalidInput` (also `ValueError`): an argument is not valid. For example, it is not a finite number, a list has the wrong length, or a value is outside its limit. Read `error.position` and `error.name`. Correct that argument.
- **Example:**

```python
import pyrmathcombustion as api

value = api.mach_from_shock_pressure_ratio(1.4, 4.5)
print(f"mach_from_shock_pressure_ratio = {value:.10g}")
```

Output:

```text
mach_from_shock_pressure_ratio = 2
```

- **Method:** It inverts the closed-form shock relation.

## Errors

Every error of a calculation is a `CombustionError`. This example catches it and reads the attributes:

```python
import pyrmathcombustion as api

try:
    api.normal_shock(1.4, 0.5)
except api.CombustionError as error:
    print(type(error).__name__, isinstance(error, ValueError))
    print(error.status, error.kind, error.kind_name)
    print(error.name, error.reason, error.position)
```

Output:

```text
InvalidInput True
513 1 invalid_input
mach must be finite and above the lower bound 1
```
The attributes are:

- `status`: the full error code.
- `kind` and `kind_name`: the kind of the error as a number and as a word.
- `name`: the name of the argument or the field that caused the error.
- `reason`: a plain sentence about the cause.
- `position`: the position of the argument, counted from 0, or `None`.
- `expected`, `found`, `index`, `expected_value` and `found_value` exist only when the library sets them. Test with `hasattr` before you read them.

The classes are:

| Class | Also | Meaning |
|---|---|---|
| `InvalidInput` | `ValueError` | An argument is not valid. |
| `OutOfRange` | `ValueError` | A temperature is outside the range of a species. |
| `NullPointer` | `ValueError` | A required argument is missing. |
| `NoSolution` | `ArithmeticError` | The requested state has no solution in the search range. |
| `NoConvergence` | `ArithmeticError` | The iteration reached its limit. |
| `Singular` | `ArithmeticError` | The solver found a zero pivot. |
| `Panic` | `ArithmeticError` | The library stopped on an internal fault. |
| `UnknownError` | `ArithmeticError` | An error code that the package does not know. |

Argument binding can also raise `TypeError`. Use the argument names and types shown in each signature. A conversion can raise `OverflowError` when a count is too large. Use counts that fit the supported range.

## Number types

Keep the same function name. Python floats use the existing double precision backend,
including the compiled pyo3 module when installed. Plain results keep the same bits.
An integer or `fractions.Fraction` selects the ratio form when the C ABI has it.
Rounded ratio forms return floats (or the existing result records); an exact result
would be a `Fraction`. This binding currently has no exact-result C ratio ABI.
Ratio numerators and denominators must fit the signed 64-bit C ABI.
A float mixed with exact arguments selects the plain form. Every integer must be
exactly representable as a double: `2**53 + 1` raises `ValueError`, while `2**54` works.
A zero denominator raises `ZeroDivisionError` when constructing a `Fraction`.
Booleans are refused as real numbers; flags such as `supersonic` still accept them.

```python
from fractions import Fraction
import pyrmathcombustion as c
print(c.reverse_rate_constant(1.5, 0.0))  # 1.5 (plain)
print(c.reverse_rate_constant(2, 0))  # 2.0 (integer)
print(c.reverse_rate_constant(Fraction(3, 2), Fraction(0)))  # 1.5 (ratio)
```

Output:

```text
1.5
2.0
1.5
```

If every real argument is a `numpy.float32`, the existing single precision form
runs. NumPy is never imported by this package. Inputs above the finite f32 range
raise `ValueError` in the single precision forms. The previous `_f32` names remain
available; no new suffixed names are exported.

```python
import numpy as np  # optional, imported by the caller
import pyrmathcombustion as c
print(c.reverse_rate_constant(np.float32(1.5), np.float32(0)))  # 1.5 (f32)
```

Output:

```text
1.5
```

Forms marked `-` in the Rust index are absent here too. Remaining exclusions are
listed below; the generator checks this section together with the dispatch metadata.

No present Python binding for the Rust-only types or callback.

`nasa7_cp_r_batch`, `nasa7_h_rt_batch`.

Ratio/integer forms need a caller-owned conversion ABI for list, structure, callback or workspace inputs. Checked integers still work as plain inputs.

`explosion_pressure_ratio`, `stoichiometric_ratio`, `equivalence_ratio`, `rate_of_progress`.

## Accuracy

The library was compared with independent calculations: mpmath at 40 digits, numpy and scipy, and property checks. The validation report records 1,258 rows for the 64-bit form and 1,245 rows for the 32-bit form. The largest error is 1.736 (64-bit) and 2.562 (32-bit) times `u * scale`. Here `u` is the rounding unit of the number type. The scale accounts for the size of the calculation and how sensitive the answer is to small input changes. Both occur for the inversion of the Mach number. The checks use synthetic species, not measured data of real substances. The Python results have the same bits as the Rust results. See the [validation report](https://github.com/ricemath/ricemath-combustion/blob/main/docs/validation-report.json).

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-combustion/blob/main/CHANGELOG.md) has the other languages.

- **Unreleased:** nothing yet.
- **0.1.2 (2026-12-14):** new pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **0.1.1 (2026-12-11):** the PyPI package `pyrmathcombustion` is available. The [Python guide](https://github.com/ricemath/ricemath-combustion/blob/main/docs/python.md) has an example that you can run.

## Numbers with an uncertainty

More in the [guide](https://github.com/ricemath/ricemath-combustion/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Plain calls do not change: a plain call has the same signature, result and bits as before. If you also have measurements with a standard deviation, pass an object with the attributes `nominal` and `std_dev` (for example a `pyrmathuncertain.Uncertain`) instead of a number, in any argument. You can mix them with plain numbers. The package does not import or require such a package.

```py
import pyrmathcombustion as api
from pyrmathuncertain import Uncertain

plain = api.area_ratio_from_mach(1.4, 2.0)
measured = api.area_ratio_from_mach(1.4, Uncertain(2.0, 0.1))  # mach = 2.0 +/- 0.1
print(plain, measured.nominal == plain)
```

The value of the uncertain result is the plain result. The result is made with the operators of your objects, so a number that you use in two calls keeps its correlation. Near the end of the range of an input (within 2 standard deviations) the call gives the result and a `NearLimitWarning` that names the input. A result with more than one field has an uncertain value in each field; a field that is not available is `None` and `unavailable` gives the reason. A standard deviation that is negative, infinite or NaN raises an error that names `std_dev`. Arrays of samples are not accepted.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-combustion/issues). The package calls the Rust crate [ricemath-combustion](https://crates.io/crates/ricemath-combustion). The licence is `MIT OR Apache-2.0`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
