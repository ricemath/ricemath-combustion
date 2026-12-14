# ricemath.combustion, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#vb)

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle. Engineers who design engines, burners and rockets use it. Students and researchers use it too. For example, you can ask: "If I burn hydrogen in oxygen at a set pressure, how hot is the flame, and how much water is in it?" You give the library the data of each gas. The library does the sums and gives you the answer.

## Install

This language is in this repository. It is in no package registry. You build it from a checkout. You need Rust, a C compiler, Python 3, and Octave 8.0.0 or newer, or MATLAB (R2018a MEX API). The commands are for Linux. Other platforms need other link flags. Rebuild the files for each platform.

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
| [`version`](#version) | `ricemath.combustion.version()` |

The MATLAB and Octave package has only `version` today. The other functions of the library have no MATLAB or Octave call yet. The next line names them.

Not in this language: area_ratio_from_mach, characteristic_velocity, element_totals, equilibrium_hp, equilibrium_sp, equilibrium_tp, equilibrium_work_len, equivalence_ratio, exhaust_velocity, explosion_pressure_ratio, flame_temperature_hp, flame_temperature_uv, frozen_gamma, frozen_sound_speed, mach_from_area_ratio, mixture_cp_r, mixture_h_r, mixture_s_r, mixture_u_r, pressure_ratio_from_mach, reaction_h_r, reaction_ln_kp, rocket_frozen, rocket_shifting, solve_dense, stoichiometric_ratio, temperature_from_enthalpy, temperature_from_entropy, thrust_coefficient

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
