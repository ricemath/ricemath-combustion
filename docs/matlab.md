# ricemath.combustion, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#vb)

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

### `area_ratio_from_mach`

**In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

- **Call:** `ricemath.combustion.area_ratio_from_mach(gamma, mach)`, or `[result, err] = ricemath.combustion.area_ratio_from_mach(gamma, mach)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local area divided by the throat area.

**Errors:** `gamma` or `mach` is not finite or not in its range.

**Method:** It uses the closed-form area-Mach relation.

### `arrhenius_rate`

**In plain words:** Tells you how fast a reaction goes at a given temperature.

- **Call:** `ricemath.combustion.arrhenius_rate(a, b, ea_r, t)`, or `[result, err] = ricemath.combustion.arrhenius_rate(a, b, ea_r, t)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `a`, the rate factor, above 0. `b`, the temperature exponent. `ea_r`, the activation energy divided by R in K. `t`, the temperature in K, above 0.

**Result:** The rate constant, in logarithmic form.

**Errors:** an input is not valid or the result is not finite.

**Method:** It uses the Arrhenius formula in logarithmic form.

### `characteristic_velocity`

**In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

- **Call:** `ricemath.combustion.characteristic_velocity(gamma, r_specific, t_c)`, or `[result, err] = ricemath.combustion.characteristic_velocity(gamma, r_specific, t_c)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `gamma`, above 1. `r_specific`, the gas constant for one kilogram, in J/(kg K), above 0. `t_c`, the chamber temperature in K, above 0.

**Result:** The characteristic velocity in m/s.

**Errors:** an input is not finite or not in its range.

**Method:** It uses the closed-form relation for a gas with constant gamma.

### `cj_detonation`

**In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

- **Call:** `ricemath.combustion.cj_detonation(gamma, q_rt)`, or `[result, err] = ricemath.combustion.cj_detonation(gamma, q_rt)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `gamma`, above 1, no unit. `q_rt`, the heat released divided by R times the start temperature, 0 or more, no unit.

**Result:** Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave.

**Errors:** `gamma` or `q_rt` is not valid, or the result is not finite.

**Method:** It uses the closed-form Chapman-Jouguet relations for a gas with one constant gamma.

## Equilibrium

### `element_totals`

**In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

- **Call:** `ricemath.combustion.element_totals(formula, n, b_len)`, or `[result, err] = ricemath.combustion.element_totals(formula, n, b_len)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `formula`, the atoms of each element in each species (one row for each element, one column for each species). `n`, the moles of each species (0 or more). `b`, the output list for the totals.

**Result:** The moles of atoms of each element, written into `b`.

**Errors:** `b` is empty, `n` has a bad number or the wrong size for `formula`, or a formula number is not finite.

**Method:** It multiplies the formula matrix by the moles.

### `equilibrium_hp`

**In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

- **Call:** `ricemath.combustion.equilibrium_hp(system, h_r, p_ratio, options, n)`, or `[result, err] = ricemath.combustion.equilibrium_hp(system, h_r, p_ratio, options, n)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `system`. `h_r`, the enthalpy divided by R in mole kelvin. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** The temperature, the total moles and the iterations. The moles are in `n`.

**Errors:** an input is not valid, `h_r` is outside the range of the data, or the inner solve fails.

**Method:** It searches the temperature at which the equilibrium mixture holds the given enthalpy.

### `equilibrium_sp`

**In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

- **Call:** `ricemath.combustion.equilibrium_sp(system, s_r, p_ratio, options, n)`, or `[result, err] = ricemath.combustion.equilibrium_sp(system, s_r, p_ratio, options, n)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `system`. `s_r`, the entropy divided by R. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** The temperature, the total moles and the iterations. The moles are in `n`.

**Errors:** an input is not valid, `s_r` is outside the range of the data, or the inner solve fails.

**Method:** It searches the temperature at which the equilibrium mixture has the given entropy.

### `equilibrium_tp`

**In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

- **Call:** `ricemath.combustion.equilibrium_tp(system, t, p_ratio, options, n)`, or `[result, err] = ricemath.combustion.equilibrium_tp(system, t, p_ratio, options, n)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `system`, the species and the atom totals. `t`, the temperature in K, inside every species range. `p_ratio`, the pressure divided by the data pressure, above 0. `options`, the iteration settings. `n`, the list that receives the moles of each species. `work`, the work list.

**Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`.

**Errors:** an input or a list size is not valid, the temperature ranges do not overlap, the iteration does not settle in the limit, or the matrix cannot be solved.

**Method:** It minimizes the free energy of the gas with Newton steps, and keeps the atom totals fixed.

### `equilibrium_work_len`

**In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

- **Call:** `ricemath.combustion.equilibrium_work_len(elements, species)`, or `[result, err] = ricemath.combustion.equilibrium_work_len(elements, species)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `elements`, the number of elements. `species`, the number of species.

**Result:** The length that the `work` list must have.

**Errors:** it does not fail.

**Method:** It computes the size of the matrix and the vectors that the solver uses.

### `equivalence_ratio`

**In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

- **Call:** `ricemath.combustion.equivalence_ratio(valence, fuel, oxidizer, ratio)`, or `[result, err] = ricemath.combustion.equivalence_ratio(valence, fuel, oxidizer, ratio)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `valence`, `fuel` and `oxidizer` as for `stoichiometric_ratio`. `ratio`, the units of oxidizer for each unit of fuel in your mixture, above 0.

**Result:** The equivalence ratio, with no unit.

**Errors:** the lists differ in length, a number is not finite, the fuel and oxidizer sums have the wrong sign, or `ratio` is not above 0.

**Method:** It divides the stoichiometric ratio by your ratio.

### `exhaust_velocity`

**In plain words:** Tells you how fast the gas leaves the nozzle.

- **Call:** `ricemath.combustion.exhaust_velocity(gamma, r_specific, t_c, pe_pc)`, or `[result, err] = ricemath.combustion.exhaust_velocity(gamma, r_specific, t_c, pe_pc)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `gamma`, above 1. `r_specific` in J/(kg K), above 0. `t_c` in K, above 0. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1.

**Result:** The exit speed in m/s.

**Errors:** an input is not finite or not in its range.

**Method:** It uses the closed-form relation for an ideal, smooth expansion.

### `explosion_pressure_ratio`

**In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

- **Call:** `ricemath.combustion.explosion_pressure_ratio(reactants, t_reactants, products, t_products)`, or `[result, err] = ricemath.combustion.explosion_pressure_ratio(reactants, t_reactants, products, t_products)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `reactants` and `products`, the moles (equal lengths, totals above 0). `t_reactants` and `t_products`, the temperatures in K, above 0.

**Result:** The final pressure divided by the start pressure, with no unit.

**Errors:** a list or a temperature is not valid, or the lists differ in length.

**Method:** It uses the ideal gas law for the total moles and the temperatures.

### `flame_temperature_hp`

**In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

- **Call:** `ricemath.combustion.flame_temperature_hp(thermo, reactants, t_reactants, products)`, or `[result, err] = ricemath.combustion.flame_temperature_hp(thermo, reactants, t_reactants, products)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles of each species (0 or more, totals above 0). `t_reactants`, the start temperature in K, inside the common range.

**Result:** The flame temperature in K.

**Errors:** an input is not valid, the species ranges do not overlap, the heat target is not reached in the range, or the search does not finish.

**Method:** It finds the temperature at which the products hold the heat energy of the reactants.

### `flame_temperature_hp_loss`

**In plain words:** Tells you how hot a flame gets at constant pressure when some heat leaves the flame.

- **Call:** `ricemath.combustion.flame_temperature_hp_loss(thermo, reactants, t_reactants, products, heat_loss_r)`, or `[result, err] = ricemath.combustion.flame_temperature_hp_loss(thermo, reactants, t_reactants, products, heat_loss_r)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** As `flame_temperature_hp`, plus `heat_loss_r`, the heat removed divided by R in mole kelvin. A negative number adds heat.

**Result:** The flame temperature in K.

**Errors:** an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps.

**Method:** It finds the temperature at which the products hold the heat of the reactants minus the loss.

### `flame_temperature_uv`

**In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

- **Call:** `ricemath.combustion.flame_temperature_uv(thermo, reactants, t_reactants, products)`, or `[result, err] = ricemath.combustion.flame_temperature_uv(thermo, reactants, t_reactants, products)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles. `t_reactants`, the start temperature in K, inside the common range.

**Result:** The flame temperature in K.

**Errors:** an input is not valid, the species ranges do not overlap, the energy target is not reached in the range, or the search does not finish.

**Method:** It finds the temperature at which the products hold the internal energy of the reactants.

### `frozen_gamma`

**In plain words:** Tells you the gamma of a mixture at one temperature when its make-up stays fixed.

- **Call:** `ricemath.combustion.frozen_gamma(thermo, n, t)`, or `[result, err] = ricemath.combustion.frozen_gamma(thermo, n, t)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside every species range.

**Result:** Gamma, with no unit.

**Errors:** `n` or `t` is not valid, or `t` is outside a species range.

**Method:** It divides the heat capacity by the heat capacity minus the total moles.

### `frozen_sound_speed`

**In plain words:** Tells you how fast sound moves in a mixture whose make-up stays fixed.

- **Call:** `ricemath.combustion.frozen_sound_speed(thermo, n, molar_mass, t)`, or `[result, err] = ricemath.combustion.frozen_sound_speed(thermo, n, molar_mass, t)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `thermo`, the species. `n`, the moles. `molar_mass`, the mass of one mole of each species in kg/mol, above 0. `t`, the temperature in K.

**Result:** The speed of sound in m/s.

**Errors:** `n`, `molar_mass` or `t` is not valid, or `t` is outside a species range.

**Method:** It uses gamma, the gas constant, the temperature and the mean molar mass.

### `mach_from_area_ratio`

**In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

- **Call:** `ricemath.combustion.mach_from_area_ratio(gamma, area_ratio, supersonic)`, or `[result, err] = ricemath.combustion.mach_from_area_ratio(gamma, area_ratio, supersonic)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `gamma`, above 1. `area_ratio`, at least 1. `supersonic`, true for the faster answer and false for the slower one.

**Result:** The Mach number. At area ratio 1 it is 1.

**Errors:** an input is not valid, the search has no answer in its range, or the search does not finish.

**Method:** It solves the area-Mach relation for the branch that you choose.

### `mach_from_shock_pressure_ratio`

**In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

- **Call:** `ricemath.combustion.mach_from_shock_pressure_ratio(gamma, p2_p1)`, or `[result, err] = ricemath.combustion.mach_from_shock_pressure_ratio(gamma, p2_p1)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `gamma`, above 1. `p2_p1`, the pressure behind the shock divided by the pressure in front, at least 1.

**Result:** The Mach number in front of the shock.

**Errors:** `gamma` or `p2_p1` is not finite or not in its range.

**Method:** It inverts the closed-form shock relation.

## Rockets with changing heat capacity

### `mixture_cp_r`

**In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

- **Call:** `ricemath.combustion.mixture_cp_r(thermo, n, t)`, or `[result, err] = ricemath.combustion.mixture_cp_r(thermo, n, t)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `thermo`, the species. `n`, the moles of each species (0 or more, total above 0). `t`, the temperature in K, above 0 and inside the range of each species.

**Result:** The heat capacity divided by R, in the unit of `n` (moles).

**Errors:** `n` has the wrong length or a bad number, `t` is not valid, or `t` is outside the range of a species.

**Method:** It adds the heat capacity of each species, weighted by its moles.

### `mixture_h_r`

**In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

- **Call:** `ricemath.combustion.mixture_h_r(thermo, n, t)`, or `[result, err] = ricemath.combustion.mixture_h_r(thermo, n, t)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species.

**Result:** The enthalpy divided by R, in mole kelvin.

**Errors:** `n` is not valid, `t` is not valid, or `t` is outside a species range.

**Method:** It adds the enthalpy of each species, weighted by its moles.

### `mixture_s_r`

**In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

- **Call:** `ricemath.combustion.mixture_s_r(thermo, n, t, p_ratio)`, or `[result, err] = ricemath.combustion.mixture_s_r(thermo, n, t, p_ratio)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K. `p_ratio`, the pressure divided by the pressure of the species data, above 0, no unit.

**Result:** The entropy divided by R, with the term for the mixing of the species.

**Errors:** `n`, `t` or `p_ratio` is not valid, or `t` is outside a species range.

**Method:** It adds the entropy of each species, the mixing term and the pressure term.

### `mixture_u_r`

**In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

- **Call:** `ricemath.combustion.mixture_u_r(thermo, n, t)`, or `[result, err] = ricemath.combustion.mixture_u_r(thermo, n, t)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species.

**Result:** The internal energy divided by R, in mole kelvin.

**Errors:** `n` or `t` is not valid, or `t` is outside a species range.

**Method:** It takes the enthalpy and subtracts the moles times the temperature.

### `normal_shock`

**In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

- **Call:** `ricemath.combustion.normal_shock(gamma, mach)`, or `[result, err] = ricemath.combustion.normal_shock(gamma, mach)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `gamma`, above 1. `mach`, the Mach number in front of the shock, at least 1.

**Result:** Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure.

**Errors:** `gamma` or `mach` is not finite or not in its range.

**Method:** It uses the closed-form shock relations.

### `preheat_temperature_hp`

**In plain words:** Tells you how warm you must heat the reactants to reach a flame temperature that you want.

- **Call:** `ricemath.combustion.preheat_temperature_hp(thermo, reactants, products, t_flame)`, or `[result, err] = ricemath.combustion.preheat_temperature_hp(thermo, reactants, products, t_flame)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles. `t_flame`, the wanted flame temperature in K, inside every species range.

**Result:** The start temperature of the reactants in K.

**Errors:** an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps.

**Method:** It computes the heat of the products and searches for the reactant temperature with that heat.

### `pressure_ratio_from_mach`

**In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

- **Call:** `ricemath.combustion.pressure_ratio_from_mach(gamma, mach)`, or `[result, err] = ricemath.combustion.pressure_ratio_from_mach(gamma, mach)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local pressure divided by the chamber pressure.

**Errors:** `gamma` or `mach` is not finite or not in its range.

**Method:** It uses the closed-form smooth-flow pressure relation.

### `rate_of_progress`

**In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

- **Call:** `ricemath.combustion.rate_of_progress(kf, kr, conc, nu)`, or `[result, err] = ricemath.combustion.rate_of_progress(kf, kr, conc, nu)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `kf` and `kr`, the forward and reverse rate constants. `conc`, the concentrations (0 or more). `nu`, the signed coefficients, one for each concentration.

**Result:** The net rate.

**Errors:** an input is not valid, the lists differ in length, or the result is not finite.

**Method:** It uses the law of mass action for the forward and the reverse step.

## Reflected shock and finite-area chamber

### reflected_shock

**In plain words:** Find the shock that returns from a closed wall. The gas starts and ends at rest at the wall.

Call `ricemath.combustion.reflected_shock(gamma, mach)`.
Give dimensionless finite gamma above one and incident Mach at least one.
The result holds reflected Mach relative to region 2 and the pressure, density and
temperature ratios of region 3 over region 2. Invalid inputs raise an input error.
Pass `single` inputs for single precision.

```matlab
r = ricemath.combustion.reflected_shock(1.4, 1);
fprintf('reflected Mach = %.0f\n', r.mach);
```

<!-- output -->
```text
reflected Mach = 1
```

### rocket_finite_area

**In plain words:** Find the gas states and nozzle performance when the combustion chamber has a finite area.

Call `ricemath.combustion.rocket_finite_area(system, mass, h_r, pinj_ratio, pinj_pe, ac_at, ni, nc, ne)`.
Mass is kg/mol; enthalpy divided by R is mol K. Pressure inputs are ratios:
`pinj_ratio > 0`, `pinj_pe > 1`; chamber/throat area `ac_at >= 1`.
Each output composition starts as a vector with one slot per species. Workspace is automatic.
The result has nested injector and combustor states (K, static/reference pressure, m/s, mol),
fictitious stagnation/reference pressure and a nozzle record. Updated compositions
are `n_injector`, `n_combustor` and `n_exit`. Invalid inputs raise input errors;
species range, no-solution and convergence errors propagate.

```matlab
callback = @(kind, t) (kind < 2) * 3.5 + (kind == 2) * 3.5 * log(t) + (kind == 3) * (3.5 - 3.5 * log(t));
sp = struct('t_low', 100, 't_high', 6000, 'eval', callback);
sys = struct('thermo', sp, 'formula', 1, 'b', 1);
r = ricemath.combustion.rocket_finite_area(sys, 0.028, 10500, 10, 10, 2, 0, 0, 0);
fprintf('injector temperature = %.0f K\n', r.injector.t);
```

<!-- output -->
```text
injector temperature = 3000 K
```

### rocket_finite_area_with_options

**In plain words:** Find the finite-area chamber and nozzle result with your chosen solve limits.

Call `ricemath.combustion.rocket_finite_area_with_options(system, mass, h_r, pinj_ratio, pinj_pe, ac_at, options, ni, nc, ne)`.
Inputs, result and errors are the same as the plain call. Options hold `tol` and `max_iter`.
The following continues the preceding example and checks the same output.

```matlab
options = struct('tol', sqrt(eps), 'max_iter', 200);
r = ricemath.combustion.rocket_finite_area_with_options(sys, 0.028, 10500, 10, 10, 2, options, 0, 0, 0);
fprintf('injector temperature = %.0f K\n', r.injector.t);
```

<!-- output -->
```text
injector temperature = 3000 K
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `reaction_cp_r`

**In plain words:** Tells you how the heat of a reaction changes when the temperature rises.

- **Call:** `ricemath.combustion.reaction_cp_r(thermo, nu, t)`, or `[result, err] = ricemath.combustion.reaction_cp_r(thermo, nu, t)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K.

**Result:** The reaction heat capacity divided by R.

**Errors:** `nu` or `t` is not valid, or `t` is outside a species range.

**Method:** It adds the heat capacity of each species, weighted by its coefficient.

### `reaction_h_r`

**In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

- **Call:** `ricemath.combustion.reaction_h_r(thermo, nu, t)`, or `[result, err] = ricemath.combustion.reaction_h_r(thermo, nu, t)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `thermo`, the species. `nu`, the coefficient of each species (negative for reactants, positive for products). `t`, the temperature in K, inside the range of every species.

**Result:** The reaction enthalpy divided by R, in K.

**Errors:** `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range.

**Method:** It adds the enthalpy of each species, weighted by its coefficient.

### `reaction_ln_kc`

**In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

- **Call:** `ricemath.combustion.reaction_ln_kc(thermo, nu, t, p_ref)`, or `[result, err] = ricemath.combustion.reaction_ln_kc(thermo, nu, t, p_ref)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K. `p_ref`, the reference pressure in Pa, above 0.

**Result:** The natural logarithm of the concentration equilibrium constant.

**Errors:** `nu`, `p_ref` or `t` is not valid, or `t` is outside a species range.

**Method:** It takes the logarithm of the pressure constant and adds a term for the change in moles.

### `reaction_ln_kp`

**In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

- **Call:** `ricemath.combustion.reaction_ln_kp(thermo, nu, t)`, or `[result, err] = ricemath.combustion.reaction_ln_kp(thermo, nu, t)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `thermo`, the species. `nu`, the coefficient of each species (negative for reactants). `t`, the temperature in K, inside the range of every species.

**Result:** The natural logarithm of the equilibrium constant, with no unit.

**Errors:** `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range.

**Method:** It adds the free energy of each species, weighted by its coefficient, and changes the sign.

## Flames and closed vessels

### `reaction_s_r`

**In plain words:** Tells you how much the disorder of the energy changes in a reaction.

- **Call:** `ricemath.combustion.reaction_s_r(thermo, nu, t)`, or `[result, err] = ricemath.combustion.reaction_s_r(thermo, nu, t)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K.

**Result:** The reaction entropy divided by R.

**Errors:** `nu` or `t` is not valid, or `t` is outside a species range.

**Method:** It adds the entropy of each species, weighted by its coefficient.

### `reverse_rate_constant`

**In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

- **Call:** `ricemath.combustion.reverse_rate_constant(kf, ln_kc)`, or `[result, err] = ricemath.combustion.reverse_rate_constant(kf, ln_kc)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `kf`, the forward rate constant, 0 or more. `ln_kc`, the natural logarithm of the concentration equilibrium constant.

**Result:** The reverse rate constant.

**Errors:** an input is not valid or the result is not finite.

**Method:** It divides the forward rate constant by the equilibrium constant.

### `rocket_frozen`

**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.

- **Call:** `ricemath.combustion.rocket_frozen(thermo, n, molar_mass, t_c, pc_pe)`, or `[result, err] = ricemath.combustion.rocket_frozen(thermo, n, molar_mass, t_c, pc_pe)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `thermo`, the species. `n`, the moles in the chamber. `molar_mass` in kg/mol. `t_c`, the chamber temperature in K. `pc_pe`, the chamber pressure divided by the exit pressure, above 1.

**Result:** A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s).

**Errors:** an input is not valid, a temperature is outside a species range, or an inner search fails.

**Method:** It follows a smooth expansion with the heat capacity that changes with temperature, and finds the throat where the mass flow peaks.

### `rocket_shifting`

**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.

- **Call:** `ricemath.combustion.rocket_shifting(system, molar_mass, h_r, pc_ratio, pc_pe, options, n)`, or `[result, err] = ricemath.combustion.rocket_shifting(system, molar_mass, h_r, pc_ratio, pc_pe, options, n)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `system`. `molar_mass` in kg/mol. `h_r`, the reactant enthalpy divided by R in mole kelvin. `pc_ratio`, the chamber pressure divided by the data pressure. `pc_pe`, the chamber pressure divided by the exit pressure, above 1. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** A rocket result, as for `rocket_frozen`. The exit moles are in `n`.

**Errors:** an input is not valid, an equilibrium solve fails, or the throat search fails.

**Method:** It solves the chamber equilibrium and then solves equilibrium at the same entropy at each point of the expansion.

## More functions in the reaction module

### `solve_dense`

**In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

- **Call:** `ricemath.combustion.solve_dense(n, a, b)`, or `[result, err] = ricemath.combustion.solve_dense(n, a, b)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `n`, the number of equations, at least 1. `a`, the `n` by `n` numbers, row by row. `b`, the `n` right-hand numbers.

**Result:** Nothing. The answer replaces `b`.

**Errors:** a size is wrong, a number is not finite, or the matrix is singular (has no single answer).

**Method:** Gaussian elimination with partial pivoting.

## Rockets with constant gamma

### `stoichiometric_ratio`

**In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

- **Call:** `ricemath.combustion.stoichiometric_ratio(valence, fuel, oxidizer)`, or `[result, err] = ricemath.combustion.stoichiometric_ratio(valence, fuel, oxidizer)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `valence`, the signed charge number of each element. `fuel` and `oxidizer`, the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass).

**Result:** The units of oxidizer for each unit of fuel.

**Errors:** the lists differ in length, a number is not finite, or the fuel and oxidizer sums have the wrong sign.

**Method:** It divides the valence sum of the fuel by the valence sum of the oxidizer.

### `temperature_from_enthalpy`

**In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

- **Call:** `ricemath.combustion.temperature_from_enthalpy(thermo, n, h_r)`, or `[result, err] = ricemath.combustion.temperature_from_enthalpy(thermo, n, h_r)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `h_r`, the enthalpy divided by R in mole kelvin. It must lie between the values at the two ends of the common temperature range.

**Result:** The temperature in K.

**Errors:** `n` or `h_r` is not valid, the species ranges do not overlap, `h_r` is outside the range, or the search does not finish in 200 steps.

**Method:** It searches the temperature range with a bracketing root search.

### `temperature_from_entropy`

**In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

- **Call:** `ricemath.combustion.temperature_from_entropy(thermo, n, s_r, p_ratio)`, or `[result, err] = ricemath.combustion.temperature_from_entropy(thermo, n, s_r, p_ratio)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `thermo`, the species. `n`, the moles. `s_r`, the entropy divided by R. `p_ratio`, the new pressure divided by the data pressure, above 0, no unit.

**Result:** The temperature in K.

**Errors:** an input is not valid, the species ranges do not overlap, `s_r` is outside the range, or the search does not finish in 200 steps.

**Method:** It searches the temperature range with a bracketing root search.

## Reactions and mixing ratios

### `thrust_coefficient`

**In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

- **Call:** `ricemath.combustion.thrust_coefficient(gamma, pe_pc, pa_pc, area_ratio)`, or `[result, err] = ricemath.combustion.thrust_coefficient(gamma, pe_pc, pa_pc, area_ratio)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `gamma`, above 1. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. `ambient_pc`, the outside pressure divided by the chamber pressure, 0 or more. `area_ratio`, the exit area divided by the throat area, at least 1.

**Result:** The thrust coefficient, with no unit.

**Errors:** an input is not finite or not in its range.

**Method:** It uses the closed-form relation, with a term for the outside pressure.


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
0.1.2
```

- **Method:** It returns the version text of the C library.

### `falloff_rate_lindemann`

**In plain words:** Gives the rate constant of a reaction whose speed depends on pressure, with the Lindemann form.

- **Call:** `ricemath.combustion.falloff_rate_lindemann(k0, kinf, m)`, or `[result, err] = ricemath.combustion.falloff_rate_lindemann(k0, kinf, m)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `k0`, the low-pressure rate constant. `kinf`, the high-pressure rate constant. `m`, the third-body concentration.

**Result:** The rate constant.

**Errors:** k0 and kinf and m must be finite and positive.

**Method:** It follows the published falloff formula; the Rust function has the same name.

### `falloff_rate_troe`

**In plain words:** Gives the rate constant of a pressure-dependent reaction with the Troe form.

- **Call:** `ricemath.combustion.falloff_rate_troe(k0, kinf, m, t, a, t3, t1, t2, has_t2)`, or `[result, err] = ricemath.combustion.falloff_rate_troe(k0, kinf, m, t, a, t3, t1, t2, has_t2)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `k0`, `kinf` and `m` as for `falloff_rate_lindemann`. `t` in K. `a`, `t3`, `t1` and `t2` are the Troe parameters. `has_t2` is 0 or 1; `t2` is read only when it is 1.

**Result:** The rate constant.

**Errors:** an input is not valid.

**Method:** It follows the published falloff formula; the Rust function has the same name.

### `falloff_rate_sri`

**In plain words:** Gives the rate constant of a pressure-dependent reaction with the SRI form.

- **Call:** `ricemath.combustion.falloff_rate_sri(k0, kinf, m, t, a, b, c, d, e)`, or `[result, err] = ricemath.combustion.falloff_rate_sri(k0, kinf, m, t, a, b, c, d, e)` to get the error as a value. In MATLAB and Octave the function returns the error in `err` and an empty `result`; the page section Errors shows how to raise it as an exception.

**Inputs:** `k0`, `kinf` and `m` as for `falloff_rate_lindemann`. `t` in K. `a`, `b`, `c`, `d` and `e` are the SRI parameters.

**Result:** The rate constant.

**Errors:** an input is not valid.

**Method:** It follows the published falloff formula; the Rust function has the same name.

## Errors

A call `result = ricemath.combustion.f(...)` throws an error on failure. Catch it with `try ... catch caught`, and read `caught.identifier`. A call `[result, err] = ricemath.combustion.f(...)` does not throw for a library error. It gives `err = []` on success, or `result = []` and an error struct on failure. Conversion errors (for example a complex input) may still throw.

The identifier is `ricemath:combustion:<kind>`. The kinds are `invalid_input` (a bad value), `out_of_range`, `no_solution`, `no_convergence`, `singular` (the matrix has no single answer), `null_pointer`, `panic`, `unknown_error` and `unknown`. The struct `err` has `status`, `kind_name` and `message`. It may have `field`, `reason`, `expected`, `found`, `index`, `expected_value` and `found_value`. Check them with `isfield`.

MATLAB and Octave differ here: Octave needs `pkg load ricemath-combustion` or the checkout paths; MATLAB uses the source paths and its own MEX file; `build_pkg` needs Octave; the package needs Octave 8.0.0 or newer; the automatic checks run Octave only.
## Numbers with an uncertainty

More in the [guide](https://github.com/ricemath/ricemath-combustion/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Plain calls do not change: same signature, same return type, same result bits, no new argument.

A caller who has a measured number can pass `(value, std_dev)` for any input instead of a plain number. The two calls side by side:

```matlab
k = ricemath.combustion.arrhenius_rate(1e10, 0.5, 8000, 1000);
```

```matlab
k = ricemath.combustion.arrhenius_rate(1e10, 0.5, 8000, struct('value', 1000, 'std_dev', 10));
disp([k.value, k.std_dev]);
```

The result has the fields `value`, `std_dev` and `gradient` (one partial derivative for each input, in the order of the plain function). The value has the same bits as the plain result. A plain number mixed into the call counts as exact (`std_dev` 0).

The inputs count as independent. If they are not, use the `gradient` and your own correlation matrix: variance = sum over i and j of g[i] g[j] u[i] u[j] r[i][j].

A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`. A nominal value outside the range of the input is an error, as in the plain call.

Near a limit (nominal +/- 2 standard deviations leaves the range of an input) the call gives the full result and a `near_limit` warning that names the input. The call runs `warning` with the identifier `ricemath:combustion:near_limit`.

An output with no correct `std_dev` (a jump of the function) is `NaN`; the result has `unavailable`, which maps the output name to the reason. An `Uncertain` object of the RiceMath uncertain library is a handle inside a plain double. The library cannot recognize it, so it gives no error and its correlations are lost. An array of structs is not supported and gives an error.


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

## Extended equilibrium

Plain calls are listed below. Each takes a struct `sys` with `thermo`, a row-major
`formula` and atom totals `b` in mol. Temperatures and starting temperatures are in
K; pressure is a positive reference ratio. Enthalpy/R is in mol K and entropy/R in
mol. Molar masses are in kg/mol. Gas species precede pure phases, charges are
integers, and the electron index starts at zero. The final numeric argument is the
initial mole vector; returned structs hold updated moles in `n`.

| Plain call | Result |
|---|---|
| `ricemath.combustion.equilibrium_newton_work_len(1, 1)` | 14 float values |
| `ricemath.combustion.equilibrium_derivatives_work_len(1, 1)` | 14 float values |
| `ricemath.combustion.equilibrium_condensed_work_len(2, 3)` | 68 float values |
| `ricemath.combustion.equilibrium_ions_work_len(1, 3)` | 54 float values |
| `ricemath.combustion.equilibrium_newton_tp(sys, 1500, 1, options, 0)` | t = 1500 K |
| `ricemath.combustion.equilibrium_newton_hp(sys, 5250, 1, 1000, options, 0)` | t = 1500 K |
| `ricemath.combustion.equilibrium_newton_sp(sys, 3.5 * log(1500), 1, 1000, options, 0)` | t = 1500 K |
| `ricemath.combustion.equilibrium_derivatives(sys, 1500, 1, options, 0)` | cp_r = 3.5 mol, cv_r = 2.5 mol, gamma_s = 1.4 |
| `ricemath.combustion.equilibrium_sound_speed(sys, 1500, 1, .028, options, 0)` | value = 789.6738 m/s and n = 1 mol |
| `ricemath.combustion.equilibrium_condensed_tp(phases, 2, 1000, 1, options, zeros(3, 1))` | n(3) = 1.418023 mol |
| `ricemath.combustion.equilibrium_ions_tp(ions, [0, 1, -1], 2, 1000, 1, options, zeros(3, 1))` | n(2) = 1.037191 mol |

After the plain call, change `options.tol` or `options.max_iter` if needed. A single
input selects single precision. Workspace is automatic. Invalid inputs, short mole
vectors, temperature ranges, singular constraints and nonconvergence use the usual
`ricemath:combustion` error identifiers. Callback errors stay inside the gateway.
Derivative structs contain `equilibrium`, `cp_r`, `cv_r`, `dlnv_dlnt`, `dlnv_dlnp`,
`gamma` and `gamma_s`; log derivatives and gamma values have no units.

This synthetic gas and phase example is run by `matlab/tests/test_docs.m`.

```matlab
th = struct('t_low', 200, 't_high', 6000, 'eval', ...
    @(kind, t) 3.5 * ((kind < 2) + (kind == 2) * log(t) + (kind == 3) * (1 - log(t))));
sys = struct('thermo', th, 'formula', 1, 'b', 1);
options = struct('tol', sqrt(eps), 'max_iter', 200);
fprintf('workspaces = %d %d %d %d\n', ...
    ricemath.combustion.equilibrium_newton_work_len(1, 1), ...
    ricemath.combustion.equilibrium_derivatives_work_len(1, 1), ...
    ricemath.combustion.equilibrium_condensed_work_len(2, 3), ...
    ricemath.combustion.equilibrium_ions_work_len(1, 3));
a = ricemath.combustion.equilibrium_newton_tp(sys, 1500, 1, options, 0);
b = ricemath.combustion.equilibrium_newton_hp(sys, 5250, 1, 1000, options, 0);
c = ricemath.combustion.equilibrium_newton_sp(sys, 3.5 * log(1500), 1, 1000, options, 0);
fprintf('temperatures = %.0f %.0f %.0f K\n', a.t, b.t, c.t);
d = ricemath.combustion.equilibrium_derivatives(sys, 1500, 1, options, 0);
fprintf('cp/R = %.1f; cv/R = %.1f; gamma_s = %.1f\n', d.cp_r, d.cv_r, d.gamma_s);
a = ricemath.combustion.equilibrium_sound_speed(sys, 1500, 1, .028, options, 0);
fprintf('sound speed = %.4f m/s\n', a.value);
zero = struct('t_low', 200, 't_high', 6000, 'eval', @(kind, t) 0);
thermo = repmat(zero, 1, 3);
thermo(3).eval = @(kind, t) (kind == 2) - (kind == 3);
phases = struct('thermo', thermo, 'formula', [1, 0, 1, 0, 1, 0], 'b', [2, 1]);
a = ricemath.combustion.equilibrium_condensed_tp(phases, 2, 1000, 1, options, zeros(3, 1));
fprintf('condensed amount = %.6f mol\n', a.n(3));
thermo = repmat(zero, 1, 3);
thermo(2).eval = @(kind, t) (kind == 3) - (kind == 2);
ions = struct('thermo', thermo, 'formula', [1, 1, 0], 'b', 2);
a = ricemath.combustion.equilibrium_ions_tp(ions, [0, 1, -1], 2, 1000, 1, options, zeros(3, 1));
fprintf('ion amount = %.6f mol\n', a.n(2));
```

<!-- output -->
```text
workspaces = 14 14 68 54
temperatures = 1500 1500 1500 K
cp/R = 3.5; cv/R = 2.5; gamma_s = 1.4
sound speed = 789.6738 m/s
condensed amount = 1.418023 mol
ion amount = 1.037191 mol
```
