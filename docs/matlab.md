# ricemath.combustion, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#vb)

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle. Engineers who design engines, burners and rockets use it. Students and researchers use it too. For example, you can ask: "If I burn hydrogen in oxygen at a set pressure, how hot is the flame, and how much water is in it?" You give the library the data of each gas. The library does the sums and gives you the answer.

## Install

This language is in this repository. It is in no package registry. You build it from a checkout. You need Rust, a C compiler, Python 3, and Octave 8.0.0 or newer, or MATLAB (R2018a MEX API). The commands are for Linux. Other platforms need other link flags. Rebuild the files for each platform.

### Octave

From the repository root, use the gate's Linux build commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-combustion-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex \
  -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_combustion_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_combustion_mex.mex
```

Then in Octave, from the same root:

```octave
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'), fullfile(pwd, 'matlab/pkg'));
eval(fileread('matlab/examples/example.m'));
archive = build_pkg(tempname(), which('ricemath_combustion_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-combustion');
ricemath.combustion.version()
```

Use installed packages in a fresh Octave session or remove checkout paths first. Uninstall with `pkg uninstall ricemath-combustion`. `build_pkg(out_dir, mex_file)` requires output outside the checkout; it stages `matlab/src`, generated namespace, MEX, DESCRIPTION, both licences and INDEX from `python3 -I tools/matlab/gen_mex.py --list`, then cleans staging. It returns `out_dir/ricemath-combustion-0.1.1.tar.gz`. Building needs Python 3; installation needs Octave >= 8.0.0.

### MATLAB

Build the Rust static library above first. From the root in MATLAB on Linux:

```octave
mex('-R2018a', 'CFLAGS=$CFLAGS -std=c99', '-Icapi/include', '-Imatlab/src', ...
    '-Imatlab/generated', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_combustion_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_combustion_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

Platform link flags vary. The gate has no MATLAB licence. Compilation and `checkcode` are owner checks (D54). MATLAB uses source paths and its own MEX; `build_pkg` requires Octave.

After the build, the namespace is `ricemath.combustion`. Call each function as `ricemath.combustion.<name>(...)`. In Octave, run `pkg load ricemath-combustion` first, or add the paths of the checkout.

## Quick start

This program gets results and ends with an error. It is the file `matlab/examples/example.m`.

```matlab
% Checked MATLAB/Octave example with illustrative caller inputs.
% Copyright (c) 2026 Kevin J. Rice
ratio = ricemath.combustion.pressure_ratio_from_mach(1.4, 2);
fprintf('pressure ratio = %.12g\n', ratio);
rate = ricemath.combustion.arrhenius_rate(1e7, 0.5, 5000, 1200);
fprintf('rate constant = %.12g\n', rate);
solution = ricemath.combustion.solve_dense(2, [2, 0, 0, 4], [6, 8]);
fprintf('dense solution = %.12g %.12g\n', solution);
th = struct('t_low', 200, 't_high', 6000, 'eval', @(kind, t) 3.5);
cp_r = ricemath.combustion.mixture_cp_r(th, 2, 1000);
fprintf('mixture Cp/R = %.12g\n', cp_r);
shock = ricemath.combustion.normal_shock(single(1.4), single(2));
fprintf('shock Mach (single) = %.12g\n', shock.mach);
[value, err] = ricemath.combustion.pressure_ratio_from_mach(1, 2);
fprintf('error = %s, field = %s, empty result = %.12g\n', ...
        err.kind_name, err.field, isempty(value));
```

<!-- expected output of matlab/examples/example.m -->
```text
pressure ratio = 0.127804525463
rate constant = 5370692.42932
dense solution = 3 2
mixture Cp/R = 7
shock Mach (single) = 0.577350258827
error = invalid_input, field = gamma, empty result = 1
```

This program shows an error and catches it:

```matlab
try
    ricemath.combustion.area_ratio_from_mach(1, 2);
catch caught
    fprintf('%s\n', caught.identifier);
end
```

<!-- output -->
```text
ricemath:combustion:invalid_input
```

## Functions

Words to know:

- **Species:** one kind of molecule in a mixture, for example water or carbon dioxide.
- **Mole:** a fixed, very large count of molecules. Chemists use it to state an amount.
- **Enthalpy:** the heat energy in a gas at constant pressure.
- **Internal energy:** the heat energy in a gas that is in a closed box of fixed size.
- **Entropy:** a measure of how spread out the energy of a gas is. It stays the same in an ideal, smooth expansion.
- **Heat capacity:** the heat that you add to warm a gas by one degree.
- **Gas constant (R):** a fixed number that links the energy, the temperature and the amount of a gas. Many results in this library are divided by it, so they have no heat units.
- **Equilibrium:** the final state of a mixture when its reactions have stopped changing it.
- **Frozen flow:** a flow in which the mixture keeps the same make-up while it cools.
- **Shifting flow:** a flow in which the mixture changes its make-up all the time to stay in equilibrium.
- **Equivalence ratio:** a number that says if a fuel mixture has more fuel than it needs (above 1) or less (below 1).
- **Mach number:** the speed of a flow divided by the speed of sound in that gas.
- **Nozzle:** a shaped tube that speeds up a hot gas.
- **Throat:** the narrowest part of a nozzle.
- **Gamma:** the heat capacity of a gas at constant pressure divided by its heat capacity at constant volume.
- **NASA polynomial:** a short formula with fixed numbers that gives the heat properties of a species at a given temperature. The "7-term" and "9-term" forms differ in how many numbers they use.
- **Pressure ratio:** a pressure divided by another pressure. It has no unit.

The caller gives the species data. The library holds none. A `thermo` is a struct array with one element for each species. Each element has `t_low` and `t_high` (K) and `eval`, a function handle `eval(kind, t)`. The `kind` is 0 for cp/R, 1 for h/(R t), 2 for s/R and 3 for g/(R t). A `system` struct has `thermo`, `formula` (element counts, flattened in row order) and `b` (the element totals). `options` has `tol` and `max_iter`.

| Function | Call |
|---|---|
| [`mixture_cp_r`](#mixture_cp_r) | `ricemath.combustion.mixture_cp_r(thermo, n, t)` |
| [`mixture_h_r`](#mixture_h_r) | `ricemath.combustion.mixture_h_r(thermo, n, t)` |
| [`mixture_s_r`](#mixture_s_r) | `ricemath.combustion.mixture_s_r(thermo, n, t, p_ratio)` |
| [`temperature_from_enthalpy`](#temperature_from_enthalpy) | `ricemath.combustion.temperature_from_enthalpy(thermo, n, h_r)` |
| [`temperature_from_entropy`](#temperature_from_entropy) | `ricemath.combustion.temperature_from_entropy(thermo, n, s_r, p_ratio)` |
| [`element_totals`](#element_totals) | `ricemath.combustion.element_totals(formula, n, b_len)` |
| [`stoichiometric_ratio`](#stoichiometric_ratio) | `ricemath.combustion.stoichiometric_ratio(valence, fuel, oxidizer)` |
| [`equivalence_ratio`](#equivalence_ratio) | `ricemath.combustion.equivalence_ratio(valence, fuel, oxidizer, ratio)` |
| [`reaction_h_r`](#reaction_h_r) | `ricemath.combustion.reaction_h_r(thermo, nu, t)` |
| [`reaction_ln_kp`](#reaction_ln_kp) | `ricemath.combustion.reaction_ln_kp(thermo, nu, t)` |
| [`mixture_u_r`](#mixture_u_r) | `ricemath.combustion.mixture_u_r(thermo, n, t)` |
| [`flame_temperature_hp`](#flame_temperature_hp) | `ricemath.combustion.flame_temperature_hp(thermo, reactants, t_reactants, products)` |
| [`flame_temperature_uv`](#flame_temperature_uv) | `ricemath.combustion.flame_temperature_uv(thermo, reactants, t_reactants, products)` |
| [`explosion_pressure_ratio`](#explosion_pressure_ratio) | `ricemath.combustion.explosion_pressure_ratio(reactants, t_reactants, products, t_products)` |
| [`flame_temperature_hp_loss`](#flame_temperature_hp_loss) | `ricemath.combustion.flame_temperature_hp_loss(thermo, reactants, t_reactants, products, heat_loss_r)` |
| [`preheat_temperature_hp`](#preheat_temperature_hp) | `ricemath.combustion.preheat_temperature_hp(thermo, reactants, products, t_flame)` |
| [`cj_detonation`](#cj_detonation) | `ricemath.combustion.cj_detonation(gamma, q_rt)` |
| [`equilibrium_work_len`](#equilibrium_work_len) | `ricemath.combustion.equilibrium_work_len(elements, species)` |
| [`equilibrium_tp`](#equilibrium_tp) | `ricemath.combustion.equilibrium_tp(system, t, p_ratio, options, n)` |
| [`equilibrium_hp`](#equilibrium_hp) | `ricemath.combustion.equilibrium_hp(system, h_r, p_ratio, options, n)` |
| [`equilibrium_sp`](#equilibrium_sp) | `ricemath.combustion.equilibrium_sp(system, s_r, p_ratio, options, n)` |
| [`solve_dense`](#solve_dense) | `ricemath.combustion.solve_dense(n, a, b)` |
| [`characteristic_velocity`](#characteristic_velocity) | `ricemath.combustion.characteristic_velocity(gamma, r_specific, t_c)` |
| [`thrust_coefficient`](#thrust_coefficient) | `ricemath.combustion.thrust_coefficient(gamma, pe_pc, pa_pc, area_ratio)` |
| [`exhaust_velocity`](#exhaust_velocity) | `ricemath.combustion.exhaust_velocity(gamma, r_specific, t_c, pe_pc)` |
| [`area_ratio_from_mach`](#area_ratio_from_mach) | `ricemath.combustion.area_ratio_from_mach(gamma, mach)` |
| [`pressure_ratio_from_mach`](#pressure_ratio_from_mach) | `ricemath.combustion.pressure_ratio_from_mach(gamma, mach)` |
| [`mach_from_area_ratio`](#mach_from_area_ratio) | `ricemath.combustion.mach_from_area_ratio(gamma, area_ratio, supersonic)` |
| [`normal_shock`](#normal_shock) | `ricemath.combustion.normal_shock(gamma, mach)` |
| [`mach_from_shock_pressure_ratio`](#mach_from_shock_pressure_ratio) | `ricemath.combustion.mach_from_shock_pressure_ratio(gamma, p2_p1)` |
| [`frozen_gamma`](#frozen_gamma) | `ricemath.combustion.frozen_gamma(thermo, n, t)` |
| [`frozen_sound_speed`](#frozen_sound_speed) | `ricemath.combustion.frozen_sound_speed(thermo, n, molar_mass, t)` |
| [`rocket_frozen`](#rocket_frozen) | `ricemath.combustion.rocket_frozen(thermo, n, molar_mass, t_c, pc_pe)` |
| [`rocket_shifting`](#rocket_shifting) | `ricemath.combustion.rocket_shifting(system, molar_mass, h_r, pc_ratio, pc_pe, options, n)` |
| [`reaction_s_r`](#reaction_s_r) | `ricemath.combustion.reaction_s_r(thermo, nu, t)` |
| [`reaction_cp_r`](#reaction_cp_r) | `ricemath.combustion.reaction_cp_r(thermo, nu, t)` |
| [`reaction_ln_kc`](#reaction_ln_kc) | `ricemath.combustion.reaction_ln_kc(thermo, nu, t, p_ref)` |
| [`arrhenius_rate`](#arrhenius_rate) | `ricemath.combustion.arrhenius_rate(a, b, ea_r, t)` |
| [`reverse_rate_constant`](#reverse_rate_constant) | `ricemath.combustion.reverse_rate_constant(kf, ln_kc)` |
| [`rate_of_progress`](#rate_of_progress) | `ricemath.combustion.rate_of_progress(kf, kr, conc, nu)` |
| [`version`](#version) | `ricemath.combustion.version()` |

### `mixture_cp_r`

- **In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.
- **Call:** `ricemath.combustion.mixture_cp_r(thermo, n, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | the species | none given |
| `n` | numeric vector | mol | the moles of each species | 0 or more, total above 0 |
| `t` | double or single, scalar or array | K | the temperature in K | above 0 and inside the range of each species |

- **Result:** The heat capacity divided by R, in the unit of `n` (moles). The type is `double`, or `single` when any input is `single`.
- **Errors:** `n` has the wrong length or a bad number, `t` is not valid, or `t` is outside the range of a species. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
value = ricemath.combustion.mixture_cp_r(th, [1, 1], 500);
fprintf('mixture_cp_r = %.12g\n', value);
```

<!-- output -->
```text
mixture_cp_r = 8
```

- **Method:** It adds the heat capacity of each species, weighted by its moles.

### `mixture_h_r`

- **In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.
- **Call:** `ricemath.combustion.mixture_h_r(thermo, n, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | the species | none given |
| `n` | numeric vector | mol | the moles | 0 or more, total above 0 |
| `t` | double or single, scalar or array | K | the temperature in K | inside the range of each species |

- **Result:** The enthalpy divided by R, in mole kelvin. The type is `double`, or `single` when any input is `single`.
- **Errors:** `n` is not valid, `t` is not valid, or `t` is outside a species range. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
value = ricemath.combustion.mixture_h_r(th, [1, 1], 500);
fprintf('mixture_h_r = %.12g\n', value);
```

<!-- output -->
```text
mixture_h_r = 1000
```

- **Method:** It adds the enthalpy of each species, weighted by its moles.

### `mixture_s_r`

- **In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.
- **Call:** `ricemath.combustion.mixture_s_r(thermo, n, t, p_ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | the species | none given |
| `n` | numeric vector | mol | the moles | 0 or more, total above 0 |
| `t` | double or single, scalar or array | K | the temperature in K | none given |
| `p_ratio` | double or single, scalar or array | none | the pressure divided by the pressure of the species data | above 0, no unit |

- **Result:** The entropy divided by R, with the term for the mixing of the species. The type is `double`, or `single` when any input is `single`.
- **Errors:** `n`, `t` or `p_ratio` is not valid, or `t` is outside a species range. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
value = ricemath.combustion.mixture_s_r(th, [1, 1], 500, 1);
fprintf('mixture_s_r = %.12g\n', value);
```

<!-- output -->
```text
mixture_s_r = 53.1031591485
```

- **Method:** It adds the entropy of each species, the mixing term and the pressure term.

### `temperature_from_enthalpy`

- **In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.
- **Call:** `ricemath.combustion.temperature_from_enthalpy(thermo, n, h_r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | the species | none given |
| `n` | numeric vector | mol | the moles | 0 or more, total above 0 |
| `h_r` | double or single, scalar or array | mol K | the enthalpy divided by R in mole kelvin. It | must lie between the values at the two ends of the common temperature range |

- **Result:** The temperature in K. The type is `double`, or `single` when any input is `single`.
- **Errors:** `n` or `h_r` is not valid, the species ranges do not overlap, `h_r` is outside the range, or the search does not finish in 200 steps. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
value = ricemath.combustion.temperature_from_enthalpy(th, [1, 1], 4000);
fprintf('temperature_from_enthalpy = %.12g\n', value);
```

<!-- output -->
```text
temperature_from_enthalpy = 875
```

- **Method:** It searches the temperature range with a bracketing root search.

### `temperature_from_entropy`

- **In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.
- **Call:** `ricemath.combustion.temperature_from_entropy(thermo, n, s_r, p_ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | the species | none given |
| `n` | numeric vector | mol | the moles | none given |
| `s_r` | double or single, scalar or array | none | the entropy divided by R | none given |
| `p_ratio` | double or single, scalar or array | none | the new pressure divided by the data pressure | above 0, no unit |

- **Result:** The temperature in K. The type is `double`, or `single` when any input is `single`.
- **Errors:** An input is not valid, the species ranges do not overlap, `s_r` is outside the range, or the search does not finish in 200 steps. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
value = ricemath.combustion.temperature_from_entropy(th, [1, 1], 55, 1);
fprintf('temperature_from_entropy = %.12g\n', value);
```

<!-- output -->
```text
temperature_from_entropy = 633.787170499
```

- **Method:** It searches the temperature range with a bracketing root search.

### `element_totals`

- **In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.
- **Call:** `ricemath.combustion.element_totals(formula, n, b_len)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `formula` | double or single, scalar or array | none | the atoms of each element in each species | one row for each element, one column for each species |
| `n` | numeric vector | mol | the moles of each species | 0 or more |
| `b_len` | double or single, scalar or array | none | same as for `equilibrium_tp` | none given |

- **Result:** The moles of atoms of each element, written into `b`. The type is `double`, or `single` when any input is `single`.
- **Errors:** `b` is empty, `n` has a bad number or the wrong size for `formula`, or a formula number is not finite. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.combustion.element_totals([1, 2; 0, 1], [1, 1], 2);
fprintf('element_totals = %s\n', mat2str(value, 12));
```

<!-- output -->
```text
element_totals = [3;1]
```

- **Method:** It multiplies the formula matrix by the moles.

### `stoichiometric_ratio`

- **In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.
- **Call:** `ricemath.combustion.stoichiometric_ratio(valence, fuel, oxidizer)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `valence` | double or single, scalar or array | none | the signed charge number of each element | none given |
| `fuel` | double or single, scalar or array | mol | the atoms of each element in one unit of fuel and of oxidizer, on the same basis | moles or mass |
| `oxidizer` | double or single, scalar or array | mol | the atoms of each element in one unit of fuel and of oxidizer, on the same basis | moles or mass |

- **Result:** The units of oxidizer for each unit of fuel. The type is `double`, or `single` when any input is `single`.
- **Errors:** The lists differ in length, a number is not finite, or the fuel and oxidizer sums have the wrong sign. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.combustion.stoichiometric_ratio([4, 1, -2], [1, 4, 0], [0, 0, 2]);
fprintf('stoichiometric_ratio = %.12g\n', value);
```

<!-- output -->
```text
stoichiometric_ratio = 2
```

- **Method:** It divides the valence sum of the fuel by the valence sum of the oxidizer.

### `equivalence_ratio`

- **In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.
- **Call:** `ricemath.combustion.equivalence_ratio(valence, fuel, oxidizer, ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `valence` | double or single, scalar or array | none | as for `stoichiometric_ratio` | none given |
| `fuel` | double or single, scalar or array | none | as for `stoichiometric_ratio` | none given |
| `oxidizer` | double or single, scalar or array | none | as for `stoichiometric_ratio` | none given |
| `ratio` | double or single, scalar or array | none | the units of oxidizer for each unit of fuel in your mixture | above 0 |

- **Result:** The equivalence ratio, with no unit. The type is `double`, or `single` when any input is `single`.
- **Errors:** The lists differ in length, a number is not finite, the fuel and oxidizer sums have the wrong sign, or `ratio` is not above 0. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.combustion.equivalence_ratio([4, 1, -2], [1, 4, 0], [0, 0, 2], 0.5);
fprintf('equivalence_ratio = %.12g\n', value);
```

<!-- output -->
```text
equivalence_ratio = 4
```

- **Method:** It divides the stoichiometric ratio by your ratio.

### `reaction_h_r`

- **In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.
- **Call:** `ricemath.combustion.reaction_h_r(thermo, nu, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | the species | none given |
| `nu` | double or single, scalar or array | none | the coefficient of each species | negative for reactants, positive for products |
| `t` | double or single, scalar or array | K | the temperature in K | inside the range of every species |

- **Result:** The reaction enthalpy divided by R, in K. The type is `double`, or `single` when any input is `single`.
- **Errors:** `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
value = ricemath.combustion.reaction_h_r(th, [-1, 1], 500);
fprintf('reaction_h_r = %.12g\n', value);
```

<!-- output -->
```text
reaction_h_r = -2500
```

- **Method:** It adds the enthalpy of each species, weighted by its coefficient.

### `reaction_ln_kp`

- **In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.
- **Call:** `ricemath.combustion.reaction_ln_kp(thermo, nu, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | the species | none given |
| `nu` | double or single, scalar or array | none | the coefficient of each species | negative for reactants |
| `t` | double or single, scalar or array | K | the temperature in K | inside the range of every species |

- **Result:** The natural logarithm of the equilibrium constant, with no unit. The type is `double`, or `single` when any input is `single`.
- **Errors:** `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
value = ricemath.combustion.reaction_ln_kp(th, [-1, 1], 500);
fprintf('reaction_ln_kp = %.12g\n', value);
```

<!-- output -->
```text
reaction_ln_kp = 13.2146080984
```

- **Method:** It adds the free energy of each species, weighted by its coefficient, and changes the sign.

### `mixture_u_r`

- **In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.
- **Call:** `ricemath.combustion.mixture_u_r(thermo, n, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | the species | none given |
| `n` | numeric vector | mol | the moles | 0 or more, total above 0 |
| `t` | double or single, scalar or array | K | the temperature in K | inside the range of each species |

- **Result:** The internal energy divided by R, in mole kelvin. The type is `double`, or `single` when any input is `single`.
- **Errors:** `n` or `t` is not valid, or `t` is outside a species range. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
value = ricemath.combustion.mixture_u_r(th, [1, 1], 500);
fprintf('mixture_u_r = %.12g\n', value);
```

<!-- output -->
```text
mixture_u_r = 0
```

- **Method:** It takes the enthalpy and subtracts the moles times the temperature.

### `flame_temperature_hp`

- **In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.
- **Call:** `ricemath.combustion.flame_temperature_hp(thermo, reactants, t_reactants, products)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | the species | none given |
| `reactants` | double or single, scalar or array | mol | the moles of each species | 0 or more, totals above 0 |
| `t_reactants` | double or single, scalar or array | K | the start temperature in K | inside the common range |
| `products` | double or single, scalar or array | mol | the moles of each species | 0 or more, totals above 0 |

- **Result:** The flame temperature in K. The type is `double`, or `single` when any input is `single`.
- **Errors:** An input is not valid, the species ranges do not overlap, the heat target is not reached in the range, or the search does not finish. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
value = ricemath.combustion.flame_temperature_hp(th, [1, 0], 300, [0, 1]);
fprintf('flame_temperature_hp = %.12g\n', value);
```

<!-- output -->
```text
flame_temperature_hp = 900
```

- **Method:** It finds the temperature at which the products hold the heat energy of the reactants.

### `flame_temperature_uv`

- **In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.
- **Call:** `ricemath.combustion.flame_temperature_uv(thermo, reactants, t_reactants, products)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | the species | none given |
| `reactants` | double or single, scalar or array | mol | the moles | none given |
| `t_reactants` | double or single, scalar or array | K | the start temperature in K | inside the common range |
| `products` | double or single, scalar or array | mol | the moles | none given |

- **Result:** The flame temperature in K. The type is `double`, or `single` when any input is `single`.
- **Errors:** An input is not valid, the species ranges do not overlap, the energy target is not reached in the range, or the search does not finish. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
value = ricemath.combustion.flame_temperature_uv(th, [1, 0], 300, [0, 1]);
fprintf('flame_temperature_uv = %.12g\n', value);
```

<!-- output -->
```text
flame_temperature_uv = 1071.42857143
```

- **Method:** It finds the temperature at which the products hold the internal energy of the reactants.

### `explosion_pressure_ratio`

- **In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.
- **Call:** `ricemath.combustion.explosion_pressure_ratio(reactants, t_reactants, products, t_products)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `reactants` | double or single, scalar or array | mol | the moles | equal lengths, totals above 0 |
| `t_reactants` | double or single, scalar or array | K | the temperatures in K | above 0 |
| `products` | double or single, scalar or array | mol | the moles | equal lengths, totals above 0 |
| `t_products` | double or single, scalar or array | K | the temperatures in K | above 0 |

- **Result:** The final pressure divided by the start pressure, with no unit. The type is `double`, or `single` when any input is `single`.
- **Errors:** A list or a temperature is not valid, or the lists differ in length. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.combustion.explosion_pressure_ratio([1, 0], 300, [0, 1], 900);
fprintf('explosion_pressure_ratio = %.12g\n', value);
```

<!-- output -->
```text
explosion_pressure_ratio = 3
```

- **Method:** It uses the ideal gas law for the total moles and the temperatures.

### `flame_temperature_hp_loss`

- **In plain words:** Tells you how hot a flame gets at constant pressure when some heat leaves the flame.
- **Call:** `ricemath.combustion.flame_temperature_hp_loss(thermo, reactants, t_reactants, products, heat_loss_r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | same as for `equilibrium_tp` | none given |
| `reactants` | double or single, scalar or array | none | same as for `equilibrium_tp` | none given |
| `t_reactants` | double or single, scalar or array | none | same as for `equilibrium_tp` | none given |
| `products` | double or single, scalar or array | none | same as for `equilibrium_tp` | none given |
| `heat_loss_r` | double or single, scalar or array | none | same as for `equilibrium_tp` | none given |

- **Result:** The flame temperature in K. The type is `double`, or `single` when any input is `single`.
- **Errors:** An input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
value = ricemath.combustion.flame_temperature_hp_loss(th, [1, 0], 300, [0, 1], 500);
fprintf('flame_temperature_hp_loss = %.12g\n', value);
```

<!-- output -->
```text
flame_temperature_hp_loss = 788.888888889
```

- **Method:** It finds the temperature at which the products hold the heat of the reactants minus the loss.

### `preheat_temperature_hp`

- **In plain words:** Tells you how warm you must heat the reactants to reach a flame temperature that you want.
- **Call:** `ricemath.combustion.preheat_temperature_hp(thermo, reactants, products, t_flame)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | the species | none given |
| `reactants` | double or single, scalar or array | mol | the moles | none given |
| `products` | double or single, scalar or array | mol | the moles | none given |
| `t_flame` | double or single, scalar or array | K | the wanted flame temperature in K | inside every species range |

- **Result:** The start temperature of the reactants in K. The type is `double`, or `single` when any input is `single`.
- **Errors:** An input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
value = ricemath.combustion.preheat_temperature_hp(th, [1, 0], [0, 1], 900);
fprintf('preheat_temperature_hp = %.12g\n', value);
```

<!-- output -->
```text
preheat_temperature_hp = 300
```

- **Method:** It computes the heat of the products and searches for the reactant temperature with that heat.

### `cj_detonation`

- **In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.
- **Call:** `ricemath.combustion.cj_detonation(gamma, q_rt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | double or single, scalar or array | none |  | above 1, no unit |
| `q_rt` | double or single, scalar or array | none | the heat released divided by R times the start temperature | 0 or more, no unit |

- **Result:** Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave. Fields: `mach`, `p_ratio`, `rho_ratio`, `t_ratio`. The type is `double`, or `single` when any input is `single`.
- **Errors:** `gamma` or `q_rt` is not valid, or the result is not finite. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
result = ricemath.combustion.cj_detonation(1.4, 10);
fprintf('mach = %.12g\n', result.mach);
fprintf('p_ratio = %.12g\n', result.p_ratio);
fprintf('rho_ratio = %.12g\n', result.rho_ratio);
fprintf('t_ratio = %.12g\n', result.t_ratio);
```

<!-- output -->
```text
mach = 3.95605732278
p_ratio = 9.54606056566
rho_ratio = 1.6394605328
t_ratio = 5.82268397114
```

- **Method:** It uses the closed-form Chapman-Jouguet relations for a gas with one constant gamma.

### `equilibrium_work_len`

- **In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.
- **Call:** `ricemath.combustion.equilibrium_work_len(elements, species)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | double or single, scalar or array | none | the number of elements | none given |
| `species` | double or single, scalar or array | none | the number of species | none given |

- **Result:** The length that the `work` list must have. The type is `double`, or `single` when any input is `single`.
- **Errors:** It does not fail. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.combustion.equilibrium_work_len(2, 3);
fprintf('equilibrium_work_len = %.12g\n', value);
```

<!-- output -->
```text
equilibrium_work_len = 18
```

- **Method:** It computes the size of the matrix and the vectors that the solver uses.

### `equilibrium_tp`

- **In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.
- **Call:** `ricemath.combustion.equilibrium_tp(system, t, p_ratio, options, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | struct with `thermo`, `formula`, `b` | none | the species and the atom totals | none given |
| `t` | double or single, scalar or array | K | the temperature in K | inside every species range |
| `p_ratio` | double or single, scalar or array | none | the pressure divided by the data pressure | above 0 |
| `options` | struct with `tol`, `max_iter` | none | the iteration settings | none given |
| `n` | numeric vector | mol | the list that receives the moles of each species | none given |

- **Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`. Fields: `t`, `n_total`, `iterations`, `n`. The type is `double`, or `single` when any input is `single`.
- **Errors:** An input or a list size is not valid, the temperature ranges do not overlap, the iteration does not settle in the limit, or the matrix cannot be solved. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
sys = struct('thermo', th, 'formula', [1, 2], 'b', 2);
opts = struct('tol', 1e-8, 'max_iter', 200);
result = ricemath.combustion.equilibrium_tp(sys, 1500, 1, opts, [1; 1]);
fprintf('t = %.12g\n', result.t);
fprintf('n_total = %.12g\n', result.n_total);
fprintf('iterations = %.12g\n', result.iterations);
fprintf('n = %s\n', mat2str(result.n, 12));
```

<!-- output -->
```text
t = 1500
n_total = 1.99998473468
iterations = 11
n = [1.99996946935;1.52653243301e-05;2.00003053065;2;0;-1.99996946982;-22.0962789876;-3.55276791213e-15;0.693131915119;-11.0899266854;-22.0962713548;-32.4094917419;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0]
```

- **Method:** It minimizes the free energy of the gas with Newton steps, and keeps the atom totals fixed.

### `equilibrium_hp`

- **In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.
- **Call:** `ricemath.combustion.equilibrium_hp(system, h_r, p_ratio, options, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | struct with `thermo`, `formula`, `b` | none |  | none given |
| `h_r` | double or single, scalar or array | mol K | the enthalpy divided by R in mole kelvin | none given |
| `p_ratio` | double or single, scalar or array | none | the pressure ratio | above 0 |
| `options` | struct with `tol`, `max_iter` | none |  | none given |
| `n` | numeric vector | none | as for `equilibrium_tp` | none given |

- **Result:** The temperature, the total moles and the iterations. The moles are in `n`. Fields: `t`, `n_total`, `iterations`, `n`. The type is `double`, or `single` when any input is `single`.
- **Errors:** An input is not valid, `h_r` is outside the range of the data, or the inner solve fails. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
sys = struct('thermo', th, 'formula', [1, 2], 'b', 2);
opts = struct('tol', 1e-8, 'max_iter', 200);
result = ricemath.combustion.equilibrium_hp(sys, 4000, 1, opts, [1; 1]);
fprintf('t = %.12g\n', result.t);
fprintf('n_total = %.12g\n', result.n_total);
fprintf('iterations = %.12g\n', result.iterations);
fprintf('n = %s\n', mat2str(result.n, 12));
```

<!-- output -->
```text
t = 574.097907488
n_total = 1.99578707526
iterations = 61
n = [1.99157415052;0.00421292474072;2.00842584948;2;0;-1.99160949907;-18.7369129731;0;0.688925356448;-5.46959815973;-18.7347998331;-31.31318929;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0]
```

- **Method:** It searches the temperature at which the equilibrium mixture holds the given enthalpy.

### `equilibrium_sp`

- **In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.
- **Call:** `ricemath.combustion.equilibrium_sp(system, s_r, p_ratio, options, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | struct with `thermo`, `formula`, `b` | none |  | none given |
| `s_r` | double or single, scalar or array | none | the entropy divided by R | none given |
| `p_ratio` | double or single, scalar or array | none | the pressure ratio | above 0 |
| `options` | struct with `tol`, `max_iter` | none |  | none given |
| `n` | numeric vector | none | as for `equilibrium_tp` | none given |

- **Result:** The temperature, the total moles and the iterations. The moles are in `n`. Fields: `t`, `n_total`, `iterations`, `n`. The type is `double`, or `single` when any input is `single`.
- **Errors:** An input is not valid, `s_r` is outside the range of the data, or the inner solve fails. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
sys = struct('thermo', th, 'formula', [1, 2], 'b', 2);
opts = struct('tol', 1e-8, 'max_iter', 200);
result = ricemath.combustion.equilibrium_sp(sys, 30, 1, opts, [1; 1]);
fprintf('t = %.12g\n', result.t);
fprintf('n_total = %.12g\n', result.n_total);
fprintf('iterations = %.12g\n', result.iterations);
fprintf('n = %s\n', mat2str(result.n, 12));
```

<!-- output -->
```text
t = 263.126024009
n_total = 1.18356531628
iterations = 97
n = [0.367130632558;0.816434683721;3.63286936744;2;0;-1.10105803304;-17.1747847213;0;-1.00203754724;-0.202808365214;-16.0042158365;-33.9782297398;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0]
```

- **Method:** It searches the temperature at which the equilibrium mixture has the given entropy.

### `solve_dense`

- **In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.
- **Call:** `ricemath.combustion.solve_dense(n, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | numeric vector | none | the number of equations | at least 1 |
| `a` | double or single, scalar or array | none | the `n` by `n` numbers, row by row | none given |
| `b` | double or single, scalar or array | none | the `n` right-hand numbers | none given |

- **Result:** Nothing. The answer replaces `b`. The type is `double`, or `single` when any input is `single`.
- **Errors:** A size is wrong, a number is not finite, or the matrix is singular (has no single answer). The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.combustion.solve_dense(2, [2, 0, 0, 4], [6, 8]);
fprintf('solve_dense = %s\n', mat2str(value, 12));
```

<!-- output -->
```text
solve_dense = [2;0;0;4;3;2]
```

- **Method:** Gaussian elimination with partial pivoting.

### `characteristic_velocity`

- **In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.
- **Call:** `ricemath.combustion.characteristic_velocity(gamma, r_specific, t_c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | double or single, scalar or array | none |  | above 1 |
| `r_specific` | double or single, scalar or array | none | the gas constant for one kilogram, in J/ | kg K), above 0 |
| `t_c` | double or single, scalar or array | K | the chamber temperature in K | above 0 |

- **Result:** The characteristic velocity in m/s. The type is `double`, or `single` when any input is `single`.
- **Errors:** An input is not finite or not in its range. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.combustion.characteristic_velocity(1.4, 287, 3000);
fprintf('characteristic_velocity = %.12g\n', value);
```

<!-- output -->
```text
characteristic_velocity = 1355.13104901
```

- **Method:** It uses the closed-form relation for a gas with constant gamma.

### `thrust_coefficient`

- **In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.
- **Call:** `ricemath.combustion.thrust_coefficient(gamma, pe_pc, pa_pc, area_ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | double or single, scalar or array | none |  | above 1 |
| `pe_pc` | double or single, scalar or array | none | the exit pressure divided by the chamber pressure | above 0 and at most 1 |
| `pa_pc` | double or single, scalar or array | none | same as for `equilibrium_tp` | none given |
| `area_ratio` | double or single, scalar or array | none | the exit area divided by the throat area | at least 1 |

- **Result:** The thrust coefficient, with no unit. The type is `double`, or `single` when any input is `single`.
- **Errors:** An input is not finite or not in its range. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.combustion.thrust_coefficient(1.4, 0.05, 0.01, 8);
fprintf('thrust_coefficient = %.12g\n', value);
```

<!-- output -->
```text
thrust_coefficient = 1.69386647174
```

- **Method:** It uses the closed-form relation, with a term for the outside pressure.

### `exhaust_velocity`

- **In plain words:** Tells you how fast the gas leaves the nozzle.
- **Call:** `ricemath.combustion.exhaust_velocity(gamma, r_specific, t_c, pe_pc)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | double or single, scalar or array | none |  | above 1 |
| `r_specific` | double or single, scalar or array | none | in J/ | kg K), above 0 |
| `t_c` | double or single, scalar or array | K | in K | above 0 |
| `pe_pc` | double or single, scalar or array | none | the exit pressure divided by the chamber pressure | above 0 and at most 1 |

- **Result:** The exit speed in m/s. The type is `double`, or `single` when any input is `single`.
- **Errors:** An input is not finite or not in its range. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.combustion.exhaust_velocity(1.4, 287, 3000, 0.05);
fprintf('exhaust_velocity = %.12g\n', value);
```

<!-- output -->
```text
exhaust_velocity = 1861.76911305
```

- **Method:** It uses the closed-form relation for an ideal, smooth expansion.

### `area_ratio_from_mach`

- **In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.
- **Call:** `ricemath.combustion.area_ratio_from_mach(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | double or single, scalar or array | none |  | above 1 |
| `mach` | double or single, scalar or array | none |  | above 0 |

- **Result:** The local area divided by the throat area. The type is `double`, or `single` when any input is `single`.
- **Errors:** `gamma` or `mach` is not finite or not in its range. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.combustion.area_ratio_from_mach(1.4, 2);
fprintf('area_ratio_from_mach = %.12g\n', value);
```

<!-- output -->
```text
area_ratio_from_mach = 1.6875
```

- **Method:** It uses the closed-form area-Mach relation.

### `pressure_ratio_from_mach`

- **In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.
- **Call:** `ricemath.combustion.pressure_ratio_from_mach(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | double or single, scalar or array | none |  | above 1 |
| `mach` | double or single, scalar or array | none |  | above 0 |

- **Result:** The local pressure divided by the chamber pressure. The type is `double`, or `single` when any input is `single`.
- **Errors:** `gamma` or `mach` is not finite or not in its range. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.combustion.pressure_ratio_from_mach(1.4, 2);
fprintf('pressure_ratio_from_mach = %.12g\n', value);
```

<!-- output -->
```text
pressure_ratio_from_mach = 0.127804525463
```

- **Method:** It uses the closed-form smooth-flow pressure relation.

### `mach_from_area_ratio`

- **In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.
- **Call:** `ricemath.combustion.mach_from_area_ratio(gamma, area_ratio, supersonic)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | double or single, scalar or array | none |  | above 1 |
| `area_ratio` | double or single, scalar or array | none |  | at least 1 |
| `supersonic` | double or single, scalar or array | none | true for the faster answer and false for the slower one | none given |

- **Result:** The Mach number. At area ratio 1 it is 1. The type is `double`, or `single` when any input is `single`.
- **Errors:** An input is not valid, the search has no answer in its range, or the search does not finish. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.combustion.mach_from_area_ratio(1.4, 1.6875, true);
fprintf('mach_from_area_ratio = %.12g\n', value);
```

<!-- output -->
```text
mach_from_area_ratio = 2
```

- **Method:** It solves the area-Mach relation for the branch that you choose.

### `normal_shock`

- **In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.
- **Call:** `ricemath.combustion.normal_shock(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | double or single, scalar or array | none |  | above 1 |
| `mach` | double or single, scalar or array | none | the Mach number in front of the shock | at least 1 |

- **Result:** Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure. Fields: `mach`, `p_ratio`, `rho_ratio`, `t_ratio`, `p0_ratio`. The type is `double`, or `single` when any input is `single`.
- **Errors:** `gamma` or `mach` is not finite or not in its range. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
result = ricemath.combustion.normal_shock(1.4, 2);
fprintf('mach = %.12g\n', result.mach);
fprintf('p_ratio = %.12g\n', result.p_ratio);
fprintf('rho_ratio = %.12g\n', result.rho_ratio);
fprintf('t_ratio = %.12g\n', result.t_ratio);
fprintf('p0_ratio = %.12g\n', result.p0_ratio);
```

<!-- output -->
```text
mach = 0.57735026919
p_ratio = 4.5
rho_ratio = 2.66666666667
t_ratio = 1.6875
p0_ratio = 0.720873861485
```

- **Method:** It uses the closed-form shock relations.

### `mach_from_shock_pressure_ratio`

- **In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.
- **Call:** `ricemath.combustion.mach_from_shock_pressure_ratio(gamma, p2_p1)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | double or single, scalar or array | none |  | above 1 |
| `p2_p1` | double or single, scalar or array | none | the pressure behind the shock divided by the pressure in front | at least 1 |

- **Result:** The Mach number in front of the shock. The type is `double`, or `single` when any input is `single`.
- **Errors:** `gamma` or `p2_p1` is not finite or not in its range. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.combustion.mach_from_shock_pressure_ratio(1.4, 4.5);
fprintf('mach_from_shock_pressure_ratio = %.12g\n', value);
```

<!-- output -->
```text
mach_from_shock_pressure_ratio = 2
```

- **Method:** It inverts the closed-form shock relation.

### `frozen_gamma`

- **In plain words:** Tells you the gamma of a mixture at one temperature when its make-up stays fixed.
- **Call:** `ricemath.combustion.frozen_gamma(thermo, n, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | the species | none given |
| `n` | numeric vector | mol | the moles | 0 or more, total above 0 |
| `t` | double or single, scalar or array | K | the temperature in K | inside every species range |

- **Result:** Gamma, with no unit. The type is `double`, or `single` when any input is `single`.
- **Errors:** `n` or `t` is not valid, or `t` is outside a species range. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
value = ricemath.combustion.frozen_gamma(th, [1, 1], 500);
fprintf('frozen_gamma = %.12g\n', value);
```

<!-- output -->
```text
frozen_gamma = 1.33333333333
```

- **Method:** It divides the heat capacity by the heat capacity minus the total moles.

### `frozen_sound_speed`

- **In plain words:** Tells you how fast sound moves in a mixture whose make-up stays fixed.
- **Call:** `ricemath.combustion.frozen_sound_speed(thermo, n, molar_mass, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | the species | none given |
| `n` | numeric vector | mol | the moles | none given |
| `molar_mass` | double or single, scalar or array | kg/mol | the mass of one mole of each species in kg/mol | above 0 |
| `t` | double or single, scalar or array | K | the temperature in K | none given |

- **Result:** The speed of sound in m/s. The type is `double`, or `single` when any input is `single`.
- **Errors:** `n`, `molar_mass` or `t` is not valid, or `t` is outside a species range. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
value = ricemath.combustion.frozen_sound_speed(th, [1, 1], [0.016, 0.044], 500);
fprintf('frozen_sound_speed = %.12g\n', value);
```

<!-- output -->
```text
frozen_sound_speed = 429.843966991
```

- **Method:** It uses gamma, the gas constant, the temperature and the mean molar mass.

### `rocket_frozen`

- **In plain words:** Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.
- **Call:** `ricemath.combustion.rocket_frozen(thermo, n, molar_mass, t_c, pc_pe)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | the species | none given |
| `n` | numeric vector | mol | the moles in the chamber | none given |
| `molar_mass` | double or single, scalar or array | kg/mol | in kg/mol | none given |
| `t_c` | double or single, scalar or array | K | the chamber temperature in K | none given |
| `pc_pe` | double or single, scalar or array | none | the chamber pressure divided by the exit pressure | above 1 |

- **Result:** A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s). Fields: `t_chamber`, `t_throat`, `pt_pc`, `t_exit`, `velocity_exit`, `area_ratio`, `cstar`, `cf`, `isp_vacuum`. The type is `double`, or `single` when any input is `single`.
- **Errors:** An input is not valid, a temperature is outside a species range, or an inner search fails. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
result = ricemath.combustion.rocket_frozen(th, [1, 1], [0.016, 0.044], 900, 20);
fprintf('t_chamber = %.12g\n', result.t_chamber);
fprintf('t_throat = %.12g\n', result.t_throat);
fprintf('pt_pc = %.12g\n', result.pt_pc);
fprintf('t_exit = %.12g\n', result.t_exit);
fprintf('velocity_exit = %.12g\n', result.velocity_exit);
fprintf('area_ratio = %.12g\n', result.area_ratio);
fprintf('cstar = %.12g\n', result.cstar);
fprintf('cf = %.12g\n', result.cf);
fprintf('isp_vacuum = %.12g\n', result.isp_vacuum);
```

<!-- output -->
```text
t_chamber = 900
t_throat = 771.428577475
pt_pc = 0.539775110635
t_exit = 425.583724051
velocity_exit = 1025.60764321
area_ratio = 3.10044886145
cstar = 741.860273485
cf = 1.38248087931
isp_vacuum = 1140.61263523
```

- **Method:** It follows a smooth expansion with the heat capacity that changes with temperature, and finds the throat where the mass flow peaks.

### `rocket_shifting`

- **In plain words:** Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.
- **Call:** `ricemath.combustion.rocket_shifting(system, molar_mass, h_r, pc_ratio, pc_pe, options, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | struct with `thermo`, `formula`, `b` | none |  | none given |
| `molar_mass` | double or single, scalar or array | kg/mol | in kg/mol | none given |
| `h_r` | double or single, scalar or array | mol K | the reactant enthalpy divided by R in mole kelvin | none given |
| `pc_ratio` | double or single, scalar or array | none | the chamber pressure divided by the data pressure | none given |
| `pc_pe` | double or single, scalar or array | none | the chamber pressure divided by the exit pressure | above 1 |
| `options` | struct with `tol`, `max_iter` | none |  | none given |
| `n` | numeric vector | none | as for `equilibrium_tp` | none given |

- **Result:** A rocket result, as for `rocket_frozen`. The exit moles are in `n`. Fields: `t_chamber`, `t_throat`, `pt_pc`, `t_exit`, `velocity_exit`, `area_ratio`, `cstar`, `cf`, `isp_vacuum`, `n`. The type is `double`, or `single` when any input is `single`.
- **Errors:** An input is not valid, an equilibrium solve fails, or the throat search fails. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
sys = struct('thermo', th, 'formula', [1, 2], 'b', 2);
opts = struct('tol', 1e-8, 'max_iter', 200);
result = ricemath.combustion.rocket_shifting(sys, [0.016, 0.044], 4000, 1, 20, opts, [1; 1]);
fprintf('t_chamber = %.12g\n', result.t_chamber);
fprintf('t_throat = %.12g\n', result.t_throat);
fprintf('pt_pc = %.12g\n', result.pt_pc);
fprintf('t_exit = %.12g\n', result.t_exit);
fprintf('velocity_exit = %.12g\n', result.velocity_exit);
fprintf('area_ratio = %.12g\n', result.area_ratio);
fprintf('cstar = %.12g\n', result.cstar);
fprintf('cf = %.12g\n', result.cf);
fprintf('isp_vacuum = %.12g\n', result.isp_vacuum);
fprintf('n = %s\n', mat2str(result.n, 12));
```

<!-- output -->
```text
t_chamber = 574.097907488
t_throat = 482.283733896
pt_pc = 0.531730612424
t_exit = 296.515232582
velocity_exit = 1110.64546665
area_ratio = 3.2590292879
cstar = 798.569528374
cf = 1.39079369696
isp_vacuum = 1240.77354072
n = [1.75777530319;0.121112348406;2.24222469681;2;0;-1.78394253069;-19.4847082946;3.98299117566e-15;0.564048977207;-2.11103666495;-16.4223450712;-33.2319677236;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0;0]
```

- **Method:** It solves the chamber equilibrium and then solves equilibrium at the same entropy at each point of the expansion.

### `reaction_s_r`

- **In plain words:** Tells you how much the disorder of the energy changes in a reaction.
- **Call:** `ricemath.combustion.reaction_s_r(thermo, nu, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | the species | none given |
| `nu` | double or single, scalar or array | none | the signed coefficients | none given |
| `t` | double or single, scalar or array | K | the temperature in K | none given |

- **Result:** The reaction entropy divided by R. The type is `double`, or `single` when any input is `single`.
- **Errors:** `nu` or `t` is not valid, or `t` is outside a species range. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
value = ricemath.combustion.reaction_s_r(th, [-1, 1], 500);
fprintf('reaction_s_r = %.12g\n', value);
```

<!-- output -->
```text
reaction_s_r = 8.21460809842
```

- **Method:** It adds the entropy of each species, weighted by its coefficient.

### `reaction_cp_r`

- **In plain words:** Tells you how the heat of a reaction changes when the temperature rises.
- **Call:** `ricemath.combustion.reaction_cp_r(thermo, nu, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | the species | none given |
| `nu` | double or single, scalar or array | none | the signed coefficients | none given |
| `t` | double or single, scalar or array | K | the temperature in K | none given |

- **Result:** The reaction heat capacity divided by R. The type is `double`, or `single` when any input is `single`.
- **Errors:** `nu` or `t` is not valid, or `t` is outside a species range. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
value = ricemath.combustion.reaction_cp_r(th, [-1, 1], 500);
fprintf('reaction_cp_r = %.12g\n', value);
```

<!-- output -->
```text
reaction_cp_r = 1
```

- **Method:** It adds the heat capacity of each species, weighted by its coefficient.

### `reaction_ln_kc`

- **In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.
- **Call:** `ricemath.combustion.reaction_ln_kc(thermo, nu, t, p_ref)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | struct array, one element per species | none | the species | none given |
| `nu` | double or single, scalar or array | none | the signed coefficients | none given |
| `t` | double or single, scalar or array | K | the temperature in K | none given |
| `p_ref` | double or single, scalar or array | none | the reference pressure in Pa | above 0 |

- **Result:** The natural logarithm of the concentration equilibrium constant. The type is `double`, or `single` when any input is `single`.
- **Errors:** `nu`, `p_ref` or `t` is not valid, or `t` is outside a species range. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
make = @(a1, a6, a7) @(k, t) (k == 0) * a1 + (k == 1) * (a1 + a6 / t) + ...
                      (k == 2) * (a1 * log(t) + a7) + (k == 3) * (a1 + a6 / t - a1 * log(t) - a7);
th = struct('t_low', {200, 200}, 't_high', {6000, 6000}, ...
            'eval', {make(3.5, 0, 0), make(4.5, -3000, 2)});
value = ricemath.combustion.reaction_ln_kc(th, [-1, 1], 500, 1);
fprintf('reaction_ln_kc = %.12g\n', value);
```

<!-- output -->
```text
reaction_ln_kc = 13.2146080984
```

- **Method:** It takes the logarithm of the pressure constant and adds a term for the change in moles.

### `arrhenius_rate`

- **In plain words:** Tells you how fast a reaction goes at a given temperature.
- **Call:** `ricemath.combustion.arrhenius_rate(a, b, ea_r, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | double or single, scalar or array | none | the rate factor | above 0 |
| `b` | double or single, scalar or array | none | the temperature exponent | none given |
| `ea_r` | double or single, scalar or array | K | the activation energy divided by R in K | none given |
| `t` | double or single, scalar or array | K | the temperature in K | above 0 |

- **Result:** The rate constant, in logarithmic form. The type is `double`, or `single` when any input is `single`.
- **Errors:** An input is not valid or the result is not finite. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.combustion.arrhenius_rate(1e7, 0.5, 5000, 1200);
fprintf('arrhenius_rate = %.12g\n', value);
```

<!-- output -->
```text
arrhenius_rate = 5370692.42932
```

- **Method:** It uses the Arrhenius formula in logarithmic form.

### `reverse_rate_constant`

- **In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.
- **Call:** `ricemath.combustion.reverse_rate_constant(kf, ln_kc)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kf` | double or single, scalar or array | none | the forward rate constant | 0 or more |
| `ln_kc` | double or single, scalar or array | none | the natural logarithm of the concentration equilibrium constant | none given |

- **Result:** The reverse rate constant. The type is `double`, or `single` when any input is `single`.
- **Errors:** An input is not valid or the result is not finite. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.combustion.reverse_rate_constant(3, 1.5);
fprintf('reverse_rate_constant = %.12g\n', value);
```

<!-- output -->
```text
reverse_rate_constant = 0.669390480445
```

- **Method:** It divides the forward rate constant by the equilibrium constant.

### `rate_of_progress`

- **In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.
- **Call:** `ricemath.combustion.rate_of_progress(kf, kr, conc, nu)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kf` | double or single, scalar or array | none | the forward and reverse rate constants | none given |
| `kr` | double or single, scalar or array | none | the forward and reverse rate constants | none given |
| `conc` | double or single, scalar or array | none | the concentrations | 0 or more |
| `nu` | double or single, scalar or array | none | the signed coefficients, one for each concentration | none given |

- **Result:** The net rate. The type is `double`, or `single` when any input is `single`.
- **Errors:** An input is not valid, the lists differ in length, or the result is not finite. The error identifier is `ricemath:combustion:<kind>` (see Errors). Correct the input that the message names.
- **Example:**

```matlab
value = ricemath.combustion.rate_of_progress(3, 0.5, [2, 1], [-1, 1]);
fprintf('rate_of_progress = %.12g\n', value);
```

<!-- output -->
```text
rate_of_progress = 5.5
```

- **Method:** It uses the law of mass action for the forward and the reverse step.

### `version`

- **Call:** `ricemath.combustion.version()`
- **Inputs:** none.
- **Result:** a char row vector with the version of the library.
- **Errors:** none.
- **Example:**

```matlab
fprintf('%s\n', ricemath.combustion.version());
```

<!-- output -->
```text
0.1.1
```

- **Method:** It returns the version text of the C library.

## Errors

A call `result = ricemath.combustion.f(...)` throws an error on failure. Catch it with `try ... catch caught`, and read `caught.identifier`. A call `[result, err] = ricemath.combustion.f(...)` does not throw for a library error. It gives `err = []` on success, or `result = []` and an error struct on failure. Conversion errors (for example a complex input) may still throw.

The identifier is `ricemath:combustion:<kind>`. The kinds are `invalid_input` (a bad value), `out_of_range`, `no_solution`, `no_convergence`, `singular` (the matrix has no single answer), `null_pointer`, `panic`, `unknown_error` and `unknown`. The struct `err` has `status`, `kind_name` and `message`. It may have `field`, `reason`, `expected`, `found`, `index`, `expected_value` and `found_value`. Check them with `isfield`.

MATLAB and Octave differ here: Octave needs `pkg load ricemath-combustion` or the checkout paths; MATLAB uses the source paths and its own MEX file; `build_pkg` needs Octave; the package needs Octave 8.0.0 or newer; the automatic checks run Octave only.

## Number types

- A `double` input gives a `double` result (Rust `f64`).
- If any numeric input is `single`, the call uses `f32` for all inputs and gives `single`.
- Inputs may be scalars or arrays. A scalar broadcasts against arrays.
- Complex and sparse inputs are rejected.
- Flatten a matrix in row order: `reshape(A.', [], 1)`.

## Accuracy

The tests compare the library with independent calculations (mpmath at 40 digits, and numpy and scipy). The validation report records 1,258 rows for `f64` and 1,245 rows for `f32`. The largest error is 1.736 times the unit `u * scale` of the row for `f64`, and 2.562 times for `f32`. Both come from Mach inversion. The tests use synthetic species, not measured data for real substances. See the [validation report](https://github.com/ricemath/ricemath-combustion/blob/main/docs/validation-report.json).

## Release notes

Newest first. This page lists only what a user of this language can see.

- **Unreleased:** this language is in the repository only. It is in no package registry. Build it from a checkout.
- **Rust 0.1.1 (2026-12-08)** and **Rust 0.1.0 (2026-12-07)** on crates.io hold the same core functions.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-combustion/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-combustion/issues).

## Technical notes

### Status

The unpublished `ricemath.combustion` functions use one C-library MEX gateway and caller-supplied species data. Rebuild each Octave archive for its destination platform, architecture and ABI.

### Gateway details

Each computation has a `rm_combustion_` C export and `_f32` variant. `double` selects f64; any `single` numeric input selects f32 throughout. Scalar calls broadcast arrays; slices return columns. Flatten matrices in C row order: `reshape(A.', [], 1)`. Complex/sparse inputs are rejected. `thermo` supplies `t_low`, `t_high`, `eval(kind, t)`; kinds 0–3 mean cp/R, h/(RT), s/R, g/(RT). `system` contains `thermo`, row-order `formula`, `b`; `options` contains `tol`, `max_iter`. Workspace is automatic. See [C contract](c-api.md) and [specs](../spec/) for units and input domains.

- Equilibrium: `t`, `n_total`, `iterations`, `n` (updated mole column).
- Rocket: `t_chamber`, `t_throat`, `pt_pc`, `t_exit`, `velocity_exit`, `area_ratio`, `cstar`, `cf`, `isp_vacuum`; shifting adds `n`.
- Shock: `mach`, `p_ratio`, `rho_ratio`, `t_ratio`, `p0_ratio`.
- Detonation: `mach`, `p_ratio`, `rho_ratio`, `t_ratio`.

`rm_combustion_error_kind` and `rm_combustion_error_kind_name` are internal diagnostic helpers. `result = ricemath.combustion.function(...)` throws on failure. `[result, err] = ...` returns `err = []` on success, or `result = []` and an error struct on C failure. Conversion errors may throw. `version()` has one output. Identifiers use `ricemath:combustion:<kind_name>`; kinds are `invalid_input`, `out_of_range`, `no_solution`, `no_convergence`, `singular`, `null_pointer`, `panic`, `unknown_error`, `unknown`. Error fields: `status`, `kind_name`, `message`; optional `field`, `reason`, `expected`, `found`, `index`, `expected_value`, `found_value` (check with `isfield`). `bitand(err.status, 255)` gives numeric kind. See the C guide for status argument positions and detail meanings. Error state is local to each call.

### Bits

Synthetic fixture replay checks f64/f32 scalar bits, status kinds and diagnostic fields against Rust: 813 of 2196 records; 28 skipped slice functions are printed. Slice bits/buffers remain unverified. This checks binding fidelity, not numerical accuracy. Callbacks must return identical typed values.

### Lint and tests

Run `nice -n 10 tools/gate.sh`; success ends with `GATE GREEN`. Generation check: `python3 -I tools/matlab/gen_mex.py --check`; never hand-edit generated files. Installed lint tools: `mh_style matlab/`, `mh_lint matlab/`, `mh_metric --ci matlab/`, gateway C warnings, clang-tidy, cppcheck. Exceptions need reasons: `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`. The gate builds native fixture results and runs every Octave `%!test` via `matlab/tests/run_tests.m`. `test_docs.m` checks script/output blocks, mismatch line numbers and every `--list` function. `test_pkg.m` builds, installs, loads, calls and uninstalls in isolated temporary paths with `onCleanup`. Both tests run under one minute. Example inputs are illustrative, not real species data.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
