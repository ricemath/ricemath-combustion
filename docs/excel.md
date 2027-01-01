# COMBUSTION, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-combustion/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-combustion/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-combustion/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-combustion/blob/main/vb/README.md)

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle. Engineers who design engines, burners and rockets use it. Students and researchers use it too. For example, you can ask: "If I burn hydrogen in oxygen at a set pressure, how hot is the flame, and how much water is in it?" You give the library the data of each gas. The library does the sums and gives you the answer.

## Install

Install the Office add-in with `npm install @ricemath/combustion`. If the registry does not have this version, build it from the source using the steps below.

- **Office add-in (Office.js):** choose it for Excel on the web, Excel on Mac and Excel for Microsoft 365. It runs the WebAssembly module of the library. It needs no Windows. See the steps below.
- **XLL (native add-in):** choose it for desktop Excel on Windows when you want a native file. See [excel-xll.md](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel-xll.md) for its install and technical text.

Both give the same functions with the same names, `COMBUSTION.NAME`. Excel has double precision only.

## Quick start

The sheet holds the cells that the examples use. Each line gives a first cell, then the values of that row from left to right.

<!-- example sheet -->
```text
A3 | 200,1000,6000,3.5,0,0,0,0,0,0,3.5,0,0,0,0,0,0
A4 | 200,1000,6000,4.5,0,0,0,0,-3000,2,4.5,0,0,0,0,-3000,2
A6 | 1,1
A7 | 1,0
A8 | 0,1
A10 | 1,2
A11 | 0,1
A12 | 0,0
A14 | 4,1,-2
A15 | 1,4,0
A16 | 0,0,2
A18 | -1,1
A19 | 2,1
A20 | 0.016,0.044
A22 | 2,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0
A23 | 200,1000,6000,3.5,0,0,0,0,0,0,3.5,0,0,0,0,0,0,1
A24 | 200,1000,6000,4.5,0,0,0,0,-3000,2,4.5,0,0,0,0,-3000,2,2
A26 | 1e-8,200
A27 | 1,1
A28 | 0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0
A30 | 2,0,0,4
A31 | 6,8
A32 | 0
A33 | 1
```

A formula that gets a result:

```text
=COMBUSTION.AREA_RATIO_FROM_MACH(1.4, 2) | 1.68750000000
```

A formula that shows an error:

```text
=COMBUSTION.AREA_RATIO_FROM_MACH(1, 2) | #NUM!: invalid_input (gamma): must be finite and above the lower bound
```

## Functions

Type `=COMBUSTION.NAME(arguments)` in a cell. Use commas, or the separator of your Excel locale. A cell argument holds one number. A range argument is read row by row. A result with many values spills into the cells next to the formula: keep that area empty.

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

A `thermo` range has one NASA7 species in each row: `t_low, t_mid, t_high`, then 7 low and 7 high coefficients (17 columns). Temperatures are in K and must lie in the range of every species. A `system` range has a first row with the element totals (padded to the width of the species rows), then one row for each species: the 17 numbers and one count for each element. `options` is one row `[tol, max_iter]`. `work` is a range with at least `EQUILIBRIUM_WORK_LEN(elements, species)` cells. Values with `_r` are divided by R = 8.31446261815324 J/(mol K).

| Function | Call |
|---|---|
| [`MIXTURE_CP_R`](#mixture_cp_r) | `=COMBUSTION.MIXTURE_CP_R(thermo, n, t)` |
| [`MIXTURE_H_R`](#mixture_h_r) | `=COMBUSTION.MIXTURE_H_R(thermo, n, t)` |
| [`MIXTURE_S_R`](#mixture_s_r) | `=COMBUSTION.MIXTURE_S_R(thermo, n, t, p_ratio)` |
| [`TEMPERATURE_FROM_ENTHALPY`](#temperature_from_enthalpy) | `=COMBUSTION.TEMPERATURE_FROM_ENTHALPY(thermo, n, h_r)` |
| [`TEMPERATURE_FROM_ENTROPY`](#temperature_from_entropy) | `=COMBUSTION.TEMPERATURE_FROM_ENTROPY(thermo, n, s_r, p_ratio)` |
| [`ELEMENT_TOTALS`](#element_totals) | `=COMBUSTION.ELEMENT_TOTALS(formula, n, b)` |
| [`STOICHIOMETRIC_RATIO`](#stoichiometric_ratio) | `=COMBUSTION.STOICHIOMETRIC_RATIO(valence, fuel, oxidizer)` |
| [`EQUIVALENCE_RATIO`](#equivalence_ratio) | `=COMBUSTION.EQUIVALENCE_RATIO(valence, fuel, oxidizer, ratio)` |
| [`REACTION_H_R`](#reaction_h_r) | `=COMBUSTION.REACTION_H_R(thermo, nu, t)` |
| [`REACTION_LN_KP`](#reaction_ln_kp) | `=COMBUSTION.REACTION_LN_KP(thermo, nu, t)` |
| [`MIXTURE_U_R`](#mixture_u_r) | `=COMBUSTION.MIXTURE_U_R(thermo, n, t)` |
| [`FLAME_TEMPERATURE_HP`](#flame_temperature_hp) | `=COMBUSTION.FLAME_TEMPERATURE_HP(thermo, reactants, t_reactants, products)` |
| [`FLAME_TEMPERATURE_UV`](#flame_temperature_uv) | `=COMBUSTION.FLAME_TEMPERATURE_UV(thermo, reactants, t_reactants, products)` |
| [`EXPLOSION_PRESSURE_RATIO`](#explosion_pressure_ratio) | `=COMBUSTION.EXPLOSION_PRESSURE_RATIO(reactants, t_reactants, products, t_products)` |
| [`FLAME_TEMPERATURE_HP_LOSS`](#flame_temperature_hp_loss) | `=COMBUSTION.FLAME_TEMPERATURE_HP_LOSS(thermo, reactants, t_reactants, products, heat_loss_r)` |
| [`PREHEAT_TEMPERATURE_HP`](#preheat_temperature_hp) | `=COMBUSTION.PREHEAT_TEMPERATURE_HP(thermo, reactants, products, t_flame)` |
| [`CJ_DETONATION`](#cj_detonation) | `=COMBUSTION.CJ_DETONATION(gamma, q_rt)` |
| [`EQUILIBRIUM_WORK_LEN`](#equilibrium_work_len) | `=COMBUSTION.EQUILIBRIUM_WORK_LEN(elements, species)` |
| [`EQUILIBRIUM_TP`](#equilibrium_tp) | `=COMBUSTION.EQUILIBRIUM_TP(system, t, p_ratio, options, n, work)` |
| [`EQUILIBRIUM_HP`](#equilibrium_hp) | `=COMBUSTION.EQUILIBRIUM_HP(system, h_r, p_ratio, options, n, work)` |
| [`EQUILIBRIUM_SP`](#equilibrium_sp) | `=COMBUSTION.EQUILIBRIUM_SP(system, s_r, p_ratio, options, n, work)` |
| [`SOLVE_DENSE`](#solve_dense) | `=COMBUSTION.SOLVE_DENSE(n, a, b)` |
| [`CHARACTERISTIC_VELOCITY`](#characteristic_velocity) | `=COMBUSTION.CHARACTERISTIC_VELOCITY(gamma, r_specific, t_c)` |
| [`THRUST_COEFFICIENT`](#thrust_coefficient) | `=COMBUSTION.THRUST_COEFFICIENT(gamma, pe_pc, ambient_pc, area_ratio)` |
| [`EXHAUST_VELOCITY`](#exhaust_velocity) | `=COMBUSTION.EXHAUST_VELOCITY(gamma, r_specific, t_c, pe_pc)` |
| [`AREA_RATIO_FROM_MACH`](#area_ratio_from_mach) | `=COMBUSTION.AREA_RATIO_FROM_MACH(gamma, mach)` |
| [`PRESSURE_RATIO_FROM_MACH`](#pressure_ratio_from_mach) | `=COMBUSTION.PRESSURE_RATIO_FROM_MACH(gamma, mach)` |
| [`MACH_FROM_AREA_RATIO`](#mach_from_area_ratio) | `=COMBUSTION.MACH_FROM_AREA_RATIO(gamma, area_ratio, supersonic)` |
| [`EQUILIBRIUM_CONDENSED_TP`](#equilibrium_condensed_tp) | `=COMBUSTION.EQUILIBRIUM_CONDENSED_TP(system, gas_species, t, p_ratio, options, n, work)` |
| [`EQUILIBRIUM_DERIVATIVES`](#equilibrium_derivatives) | `=COMBUSTION.EQUILIBRIUM_DERIVATIVES(system, t, p_ratio, options, n, work)` |
| [`EQUILIBRIUM_IONS_TP`](#equilibrium_ions_tp) | `=COMBUSTION.EQUILIBRIUM_IONS_TP(system, charges, electron, t, p_ratio, options, n, work)` |
| [`EQUILIBRIUM_NEWTON_TP`](#equilibrium_newton_tp) | `=COMBUSTION.EQUILIBRIUM_NEWTON_TP(system, t, p_ratio, options, n, work)` |
| [`EQUILIBRIUM_NEWTON_HP`](#equilibrium_newton_hp) | `=COMBUSTION.EQUILIBRIUM_NEWTON_HP(system, h_r, p_ratio, t_start, options, n, work)` |
| [`EQUILIBRIUM_NEWTON_SP`](#equilibrium_newton_sp) | `=COMBUSTION.EQUILIBRIUM_NEWTON_SP(system, s_r, p_ratio, t_start, options, n, work)` |
| [`EQUILIBRIUM_SOUND_SPEED`](#equilibrium_sound_speed) | `=COMBUSTION.EQUILIBRIUM_SOUND_SPEED(system, t, p_ratio, molar_mass, options, n, work)` |
| [`REFLECTED_SHOCK`](#reflected_shock) | `=COMBUSTION.REFLECTED_SHOCK(gamma, mach)` |
| [`ROCKET_FINITE_AREA`](#rocket_finite_area) | `=COMBUSTION.ROCKET_FINITE_AREA(system, molar_mass, input, n_injector, n_combustor, n_exit, work)` |
| [`ROCKET_FINITE_AREA_WITH_OPTIONS`](#rocket_finite_area_with_options) | `=COMBUSTION.ROCKET_FINITE_AREA_WITH_OPTIONS(system, molar_mass, input, options, n_injector, n_combustor, n_exit, work)` |
| [`NORMAL_SHOCK`](#normal_shock) | `=COMBUSTION.NORMAL_SHOCK(gamma, mach)` |
| [`MACH_FROM_SHOCK_PRESSURE_RATIO`](#mach_from_shock_pressure_ratio) | `=COMBUSTION.MACH_FROM_SHOCK_PRESSURE_RATIO(gamma, p2_p1)` |
| [`FROZEN_GAMMA`](#frozen_gamma) | `=COMBUSTION.FROZEN_GAMMA(thermo, n, t)` |
| [`FROZEN_SOUND_SPEED`](#frozen_sound_speed) | `=COMBUSTION.FROZEN_SOUND_SPEED(thermo, n, molar_mass, t)` |
| [`ROCKET_FROZEN`](#rocket_frozen) | `=COMBUSTION.ROCKET_FROZEN(thermo, n, molar_mass, t_c, pc_pe)` |
| [`ROCKET_SHIFTING`](#rocket_shifting) | `=COMBUSTION.ROCKET_SHIFTING(system, molar_mass, h_r, pc_ratio, pc_pe, options, n, work)` |
| [`REACTION_S_R`](#reaction_s_r) | `=COMBUSTION.REACTION_S_R(thermo, nu, t)` |
| [`REACTION_CP_R`](#reaction_cp_r) | `=COMBUSTION.REACTION_CP_R(thermo, nu, t)` |
| [`REACTION_LN_KC`](#reaction_ln_kc) | `=COMBUSTION.REACTION_LN_KC(thermo, nu, t, p_ref)` |
| [`ARRHENIUS_RATE`](#arrhenius_rate) | `=COMBUSTION.ARRHENIUS_RATE(a, b, ea_r, t)` |
| [`FALLOFF_RATE_LINDEMANN`](#falloff_rate_lindemann) | `=COMBUSTION.FALLOFF_RATE_LINDEMANN(k0, kinf, m)` |
| [`FALLOFF_RATE_TROE`](#falloff_rate_troe) | `=COMBUSTION.FALLOFF_RATE_TROE(k0, kinf, m, t, a, t3, t1, t2, has_t2)` |
| [`FALLOFF_RATE_SRI`](#falloff_rate_sri) | `=COMBUSTION.FALLOFF_RATE_SRI(k0, kinf, m, t, a, b, c, d, e)` |
| [`REVERSE_RATE_CONSTANT`](#reverse_rate_constant) | `=COMBUSTION.REVERSE_RATE_CONSTANT(kf, ln_kc)` |
| [`RATE_OF_PROGRESS`](#rate_of_progress) | `=COMBUSTION.RATE_OF_PROGRESS(kf, kr, conc, nu)` |

### `MIXTURE_CP_R`

- **In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

- **Call:** `=COMBUSTION.MIXTURE_CP_R(thermo, n, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | the species | One row per NASA7 species: t_low, t_mid, t_high (K), low[7], high[7] coefficients; ordered positive bounds. |
| `n` | range of cells | mol | the moles of each species | Moles, one finite nonnegative value per species, positive sum; read row by row. |
| `t` | number in one cell | K | the temperature in K | Temperature in K, finite, positive, within every species range. |

- **Result:** The heat capacity divided by R, in the unit of `n` (moles). A result with many values spills into the cells next to the formula.
- **Errors:** `n` has the wrong length or a bad number, `t` is not valid, or `t` is outside the range of a species. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.MIXTURE_CP_R(A3:Q4, A6:B6, 500) | 8.00000000000
```

- **Method:** It adds the heat capacity of each species, weighted by its moles.

### `MIXTURE_H_R`

- **In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

- **Call:** `=COMBUSTION.MIXTURE_H_R(thermo, n, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | the species | NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7]. |
| `n` | range of cells | mol | the moles | Moles, one finite nonnegative entry per species, positive sum; read row by row. |
| `t` | number in one cell | K | the temperature in K | Temperature in K, finite, positive, within every species range. |

- **Result:** The enthalpy divided by R, in mole kelvin. A result with many values spills into the cells next to the formula.
- **Errors:** `n` is not valid, `t` is not valid, or `t` is outside a species range. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.MIXTURE_H_R(A3:Q4, A6:B6, 500) | 1000.00000000
```

- **Method:** It adds the enthalpy of each species, weighted by its moles.

### `MIXTURE_S_R`

- **In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

- **Call:** `=COMBUSTION.MIXTURE_S_R(thermo, n, t, p_ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | the species | NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7]. |
| `n` | range of cells | mol | the moles | Moles, one finite nonnegative entry per species, positive sum; read row by row. |
| `t` | number in one cell | K | the temperature in K | Temperature in K, finite, positive, within every species range. |
| `p_ratio` | number in one cell | none | the pressure divided by the pressure of the species data | Pressure divided by reference pressure, finite and positive, no unit. |

- **Result:** The entropy divided by R, with the term for the mixing of the species. A result with many values spills into the cells next to the formula.
- **Errors:** `n`, `t` or `p_ratio` is not valid, or `t` is outside a species range. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.MIXTURE_S_R(A3:Q4, A6:B6, 500, 1) | 53.1031591485
```

- **Method:** It adds the entropy of each species, the mixing term and the pressure term.

### `TEMPERATURE_FROM_ENTHALPY`

- **In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

- **Call:** `=COMBUSTION.TEMPERATURE_FROM_ENTHALPY(thermo, n, h_r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | the species | NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7]. |
| `n` | range of cells | mol | the moles | Moles, one finite nonnegative entry per species, positive sum; read row by row. |
| `h_r` | number in one cell | mol K | the enthalpy divided by R in mole kelvin. It | Finite enthalpy H/R in mol K, reachable in the common species range. |

- **Result:** The temperature in K. A result with many values spills into the cells next to the formula.
- **Errors:** `n` or `h_r` is not valid, the species ranges do not overlap, `h_r` is outside the range, or the search does not finish in 200 steps. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.TEMPERATURE_FROM_ENTHALPY(A3:Q4, A6:B6, 4000) | 875.000000000
```

- **Method:** It searches the temperature range with a bracketing root search.

### `TEMPERATURE_FROM_ENTROPY`

- **In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

- **Call:** `=COMBUSTION.TEMPERATURE_FROM_ENTROPY(thermo, n, s_r, p_ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | the species | NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7]. |
| `n` | range of cells | mol | the moles | Moles, one finite nonnegative entry per species, positive sum; read row by row. |
| `s_r` | number in one cell | none | the entropy divided by R | Finite entropy S/R in mol, reachable in the common species range. |
| `p_ratio` | number in one cell | none | the new pressure divided by the data pressure | Pressure divided by reference pressure, finite and positive, no unit. |

- **Result:** The temperature in K. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, the species ranges do not overlap, `s_r` is outside the range, or the search does not finish in 200 steps. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.TEMPERATURE_FROM_ENTROPY(A3:Q4, A6:B6, 55, 1) | 633.787170499
```

- **Method:** It searches the temperature range with a bracketing root search.

### `ELEMENT_TOTALS`

- **In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

- **Call:** `=COMBUSTION.ELEMENT_TOTALS(formula, n, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `formula` | range of cells | none | the atoms of each element in each species | Finite element counts, one row per element and column per species, no unit. |
| `n` | range of cells | mol | the moles of each species | Finite nonnegative species moles, one per formula column; read row by row. |
| `b` | range of cells | none | the output list for the totals | Nonempty element totals workspace in mol of atoms; read row by row. |

- **Result:** The moles of atoms of each element, written into `b`. A result with many values spills into the cells next to the formula.
- **Errors:** `b` is empty, `n` has a bad number or the wrong size for `formula`, or a formula number is not finite. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.ELEMENT_TOTALS(A10:B11, A6:B6, A12:B12) | 3.00000000000; 1.00000000000
```

- **Method:** It multiplies the formula matrix by the moles.

### `STOICHIOMETRIC_RATIO`

- **In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

- **Call:** `=COMBUSTION.STOICHIOMETRIC_RATIO(valence, fuel, oxidizer)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `valence` | range of cells | none | the signed charge number of each element | Finite signed valences, one per element, no unit; read row by row. |
| `fuel` | range of cells | none | the atoms of each element in one unit of fuel and of oxidizer, on the same basis | Finite atoms per fuel unit, one per valence, positive valence sum; read row by row. |
| `oxidizer` | range of cells | none | the atoms of each element in one unit of fuel and of oxidizer, on the same basis | Finite atoms per oxidizer unit, one per valence, negative valence sum; read row by row. |

- **Result:** The units of oxidizer for each unit of fuel. A result with many values spills into the cells next to the formula.
- **Errors:** The lists differ in length, a number is not finite, or the fuel and oxidizer sums have the wrong sign. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.STOICHIOMETRIC_RATIO(A14:C14, A15:C15, A16:C16) | 2.00000000000
```

- **Method:** It divides the valence sum of the fuel by the valence sum of the oxidizer.

### `EQUIVALENCE_RATIO`

- **In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

- **Call:** `=COMBUSTION.EQUIVALENCE_RATIO(valence, fuel, oxidizer, ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `valence` | range of cells | none | as for `stoichiometric_ratio` | Finite signed valences, one per element, no unit; read row by row. |
| `fuel` | range of cells | none | as for `stoichiometric_ratio` | Finite atoms per fuel unit, one per valence, positive valence sum; read row by row. |
| `oxidizer` | range of cells | none | as for `stoichiometric_ratio` | Finite atoms per oxidizer unit, one per valence, negative valence sum; read row by row. |
| `ratio` | number in one cell | mol | the units of oxidizer for each unit of fuel in your mixture | Oxidizer units per fuel unit, same mole or mass basis, finite and positive. |

- **Result:** The equivalence ratio, with no unit. A result with many values spills into the cells next to the formula.
- **Errors:** The lists differ in length, a number is not finite, the fuel and oxidizer sums have the wrong sign, or `ratio` is not above 0. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.EQUIVALENCE_RATIO(A14:C14, A15:C15, A16:C16, 0.5) | 4.00000000000
```

- **Method:** It divides the stoichiometric ratio by your ratio.

### `REACTION_H_R`

- **In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

- **Call:** `=COMBUSTION.REACTION_H_R(thermo, nu, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | the species | NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7]. |
| `nu` | range of cells | none | the coefficient of each species | Finite signed reaction coefficients, one per species, negative for reactants; read row by row. |
| `t` | number in one cell | K | the temperature in K | Temperature in K, finite, positive, within every species range. |

- **Result:** The reaction enthalpy divided by R, in K. A result with many values spills into the cells next to the formula.
- **Errors:** `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.REACTION_H_R(A3:Q4, A18:B18, 500) | -2500.00000000
```

- **Method:** It adds the enthalpy of each species, weighted by its coefficient.

### `REACTION_LN_KP`

- **In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

- **Call:** `=COMBUSTION.REACTION_LN_KP(thermo, nu, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | the species | NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7]. |
| `nu` | range of cells | none | the coefficient of each species | Finite signed reaction coefficients, one per species, negative for reactants; read row by row. |
| `t` | number in one cell | K | the temperature in K | Temperature in K, finite, positive, within every species range. |

- **Result:** The natural logarithm of the equilibrium constant, with no unit. A result with many values spills into the cells next to the formula.
- **Errors:** `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.REACTION_LN_KP(A3:Q4, A18:B18, 500) | 13.2146080984
```

- **Method:** It adds the free energy of each species, weighted by its coefficient, and changes the sign.

### `MIXTURE_U_R`

- **In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

- **Call:** `=COMBUSTION.MIXTURE_U_R(thermo, n, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | the species | NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7]. |
| `n` | range of cells | mol | the moles | Moles, one finite nonnegative entry per species, positive sum; read row by row. |
| `t` | number in one cell | K | the temperature in K | Temperature in K, finite, positive, within every species range. |

- **Result:** The internal energy divided by R, in mole kelvin. A result with many values spills into the cells next to the formula.
- **Errors:** `n` or `t` is not valid, or `t` is outside a species range. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.MIXTURE_U_R(A3:Q4, A6:B6, 500) | 0.00000000000
```

- **Method:** It takes the enthalpy and subtracts the moles times the temperature.

### `FLAME_TEMPERATURE_HP`

- **In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

- **Call:** `=COMBUSTION.FLAME_TEMPERATURE_HP(thermo, reactants, t_reactants, products)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | the species | NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7]. |
| `reactants` | range of cells | mol | the moles of each species | Reactant moles in species order, finite and nonnegative, positive sum; read row by row. |
| `t_reactants` | number in one cell | K | the start temperature in K | Reactant temperature in K, finite, positive, within the common species range. |
| `products` | range of cells | mol | the moles of each species | Product moles in species order, finite and nonnegative, positive sum; read row by row. |

- **Result:** The flame temperature in K. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, the species ranges do not overlap, the heat target is not reached in the range, or the search does not finish. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.FLAME_TEMPERATURE_HP(A3:Q4, A7:B7, 300, A8:B8) | 900.000000000
```

- **Method:** It finds the temperature at which the products hold the heat energy of the reactants.

### `FLAME_TEMPERATURE_UV`

- **In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

- **Call:** `=COMBUSTION.FLAME_TEMPERATURE_UV(thermo, reactants, t_reactants, products)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | the species | NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7]. |
| `reactants` | range of cells | mol | the moles | Reactant moles in species order, finite and nonnegative, positive sum; read row by row. |
| `t_reactants` | number in one cell | K | the start temperature in K | Reactant temperature in K, finite, positive, within the common species range. |
| `products` | range of cells | mol | the moles | Product moles in species order, finite and nonnegative, positive sum; read row by row. |

- **Result:** The flame temperature in K. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, the species ranges do not overlap, the energy target is not reached in the range, or the search does not finish. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.FLAME_TEMPERATURE_UV(A3:Q4, A7:B7, 300, A8:B8) | 1071.42857143
```

- **Method:** It finds the temperature at which the products hold the internal energy of the reactants.

### `EXPLOSION_PRESSURE_RATIO`

- **In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

- **Call:** `=COMBUSTION.EXPLOSION_PRESSURE_RATIO(reactants, t_reactants, products, t_products)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `reactants` | range of cells | mol | the moles | Reactant moles in species order, finite and nonnegative, positive sum; read row by row. |
| `t_reactants` | number in one cell | K | the temperatures in K | Reactant temperature in K, finite and positive. |
| `products` | range of cells | mol | the moles | Product moles in species order, finite and nonnegative, positive sum; read row by row. |
| `t_products` | number in one cell | K | the temperatures in K | Product temperature in K, finite and positive. |

- **Result:** The final pressure divided by the start pressure, with no unit. A result with many values spills into the cells next to the formula.
- **Errors:** A list or a temperature is not valid, or the lists differ in length. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.EXPLOSION_PRESSURE_RATIO(A7:B7, 300, A8:B8, 900) | 3.00000000000
```

- **Method:** It uses the ideal gas law for the total moles and the temperatures.

### `FLAME_TEMPERATURE_HP_LOSS`

- **In plain words:** Tells you how hot a flame gets at constant pressure when some heat leaves the flame.

- **Call:** `=COMBUSTION.FLAME_TEMPERATURE_HP_LOSS(thermo, reactants, t_reactants, products, heat_loss_r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | same as for `equilibrium_tp` | NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7]. |
| `reactants` | range of cells | mol | same as for `equilibrium_tp` | Reactant moles in species order, finite and nonnegative, positive sum; read row by row. |
| `t_reactants` | number in one cell | K | same as for `equilibrium_tp` | Reactant temperature in K, finite, positive, within the common species range. |
| `products` | range of cells | mol | same as for `equilibrium_tp` | Product moles in species order, finite and nonnegative, positive sum; read row by row. |
| `heat_loss_r` | number in one cell | none | same as for `equilibrium_tp` | Finite heat removed divided by R in mol K; negative adds heat. |

- **Result:** The flame temperature in K. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.FLAME_TEMPERATURE_HP_LOSS(A3:Q4, A7:B7, 300, A8:B8, 500) | 788.888888889
```

- **Method:** It finds the temperature at which the products hold the heat of the reactants minus the loss.

### `PREHEAT_TEMPERATURE_HP`

- **In plain words:** Tells you how warm you must heat the reactants to reach a flame temperature that you want.

- **Call:** `=COMBUSTION.PREHEAT_TEMPERATURE_HP(thermo, reactants, products, t_flame)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | the species | NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7]. |
| `reactants` | range of cells | mol | the moles | Reactant moles in species order, finite and nonnegative, positive sum; read row by row. |
| `products` | range of cells | mol | the moles | Product moles in species order, finite and nonnegative, positive sum; read row by row. |
| `t_flame` | number in one cell | K | the wanted flame temperature in K | Flame temperature in K, finite, positive, within every species range. |

- **Result:** The start temperature of the reactants in K. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.PREHEAT_TEMPERATURE_HP(A3:Q4, A7:B7, A8:B8, 900) | 300.000000000
```

- **Method:** It computes the heat of the products and searches for the reactant temperature with that heat.

### `CJ_DETONATION`

- **In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

- **Call:** `=COMBUSTION.CJ_DETONATION(gamma, q_rt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | number in one cell | none |  | Heat capacity ratio, finite and greater than 1, no unit. |
| `q_rt` | number in one cell | none | the heat released divided by R times the start temperature | Heat release q/(R_specific T1), finite and nonnegative, no unit. |

- **Result:** Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave. A result with many values spills into the cells next to the formula.
- **Errors:** `gamma` or `q_rt` is not valid, or the result is not finite. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.CJ_DETONATION(1.4, 10) | 3.95605732278, 9.54606056566, 1.63946053280, 5.82268397114
```

- **Method:** It uses the closed-form Chapman-Jouguet relations for a gas with one constant gamma.

### `EQUILIBRIUM_CONDENSED_WORK_LEN`

**In plain words:** Tells you how much work memory to reserve for phase equilibrium.

`COMBUSTION.EQUILIBRIUM_CONDENSED_WORK_LEN(elements, species)` returns the floating workspace count, saturated at the wasm32 size limit (4294967295). Both arguments are dimensionless integers from 0 through 4294967295. Invalid inputs produce `#NUM!`.

### `EQUILIBRIUM_DERIVATIVES_WORK_LEN`

**In plain words:** Count derivative work values.

`COMBUSTION.EQUILIBRIUM_DERIVATIVES_WORK_LEN(elements, species)` returns the floating workspace count, saturated at the wasm32 size limit (4294967295). Both arguments are dimensionless integers from 0 through 4294967295. Invalid inputs produce `#NUM!`.

### `EQUILIBRIUM_IONS_WORK_LEN`

**In plain words:** Tells you how much work memory to reserve for ion equilibrium.

`COMBUSTION.EQUILIBRIUM_IONS_WORK_LEN(elements, species)` returns the floating workspace count, saturated at the wasm32 size limit (4294967295). Both arguments are dimensionless integers from 0 through 4294967295. Invalid inputs produce `#NUM!`.

### `EQUILIBRIUM_NEWTON_WORK_LEN`

**In plain words:** Count Newton work values.

`COMBUSTION.EQUILIBRIUM_NEWTON_WORK_LEN(elements, species)` returns the floating workspace count, saturated at the wasm32 size limit (4294967295). Both arguments are dimensionless integers from 0 through 4294967295. Invalid inputs produce `#NUM!`.

### `EQUILIBRIUM_WORK_LEN`

- **In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

- **Call:** `=COMBUSTION.EQUILIBRIUM_WORK_LEN(elements, species)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | number in one cell | none | the number of elements | Element count, integer 0..4294967295, no unit. |
| `species` | number in one cell | none | the number of species | Species count, integer 0..4294967295, no unit. |

- **Result:** The length that the `work` list must have. A result with many values spills into the cells next to the formula.
- **Errors:** It does not fail. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.EQUILIBRIUM_WORK_LEN(2, 3) | 18.0000000000
```

- **Method:** It computes the size of the matrix and the vectors that the solver uses.

### `EQUILIBRIUM_TP`

- **In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

- **Call:** `=COMBUSTION.EQUILIBRIUM_TP(system, t, p_ratio, options, n, work)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | range of cells | none | the species and the atom totals | First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species. |
| `t` | number in one cell | K | the temperature in K | Temperature in K, finite, positive, within every species range. |
| `p_ratio` | number in one cell | none | the pressure divided by the data pressure | Pressure divided by data pressure, finite and positive, no unit. |
| `options` | range of cells | none | the iteration settings | One row: positive finite tolerance, integer max_iter 1..4294967295, no unit. |
| `n` | range of cells | mol | the list that receives the moles of each species | Moles, one per species; positive finite starts are warm; read row by row. |
| `work` | range of cells | none | the work list | Workspace, at least equilibrium_work_len values; read row by row. |

- **Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`. A result with many values spills into the cells next to the formula.
- **Errors:** An input or a list size is not valid, the temperature ranges do not overlap, the iteration does not settle in the limit, or the matrix cannot be solved. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.EQUILIBRIUM_TP(A22:R24, 1500, 1, A26:B26, A27:B27, A28:AN28) | 1500.00000000, 1.99998473468, 11.0000000000, 1.99996946935, 0.0000152653243301, 2.00003053065, 2.00000000000, 0.00000000000, -1.99996946982, -22.0962789876, -3.55276791213e-15, 0.693131915119, -11.0899266854, -22.0962713548, -32.4094917419, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It minimizes the free energy of the gas with Newton steps, and keeps the atom totals fixed.

### `EQUILIBRIUM_HP`

- **In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

- **Call:** `=COMBUSTION.EQUILIBRIUM_HP(system, h_r, p_ratio, options, n, work)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | range of cells | none |  | First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species. |
| `h_r` | number in one cell | mol K | the enthalpy divided by R in mole kelvin | Finite enthalpy H/R in mol K, in the moles of system element totals. |
| `p_ratio` | number in one cell | none | the pressure ratio | Pressure divided by data pressure, finite and positive, no unit. |
| `options` | range of cells | none |  | One row: positive finite tolerance, integer max_iter 1..4294967295, no unit. |
| `n` | range of cells | none | as for `equilibrium_tp` | Moles, one per species; positive finite starts are warm; read row by row. |
| `work` | range of cells | none | as for `equilibrium_tp` | Workspace, at least equilibrium_work_len values; read row by row. |

- **Result:** The temperature, the total moles and the iterations. The moles are in `n`. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, `h_r` is outside the range of the data, or the inner solve fails. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.EQUILIBRIUM_HP(A22:R24, 4000, 1, A26:B26, A27:B27, A28:AN28) | 574.097907488, 1.99578707526, 61.0000000000, 1.99157415052, 0.00421292474072, 2.00842584948, 2.00000000000, 0.00000000000, -1.99160949907, -18.7369129731, 0.00000000000, 0.688925356448, -5.46959815973, -18.7347998331, -31.3131892900, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It searches the temperature at which the equilibrium mixture holds the given enthalpy.

### `EQUILIBRIUM_SP`

- **In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

- **Call:** `=COMBUSTION.EQUILIBRIUM_SP(system, s_r, p_ratio, options, n, work)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | range of cells | none |  | First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species. |
| `s_r` | number in one cell | mol | the entropy divided by R | Finite entropy S/R in mol, in the moles of system element totals. |
| `p_ratio` | number in one cell | none | the pressure ratio | Pressure divided by data pressure, finite and positive, no unit. |
| `options` | range of cells | none |  | One row: positive finite tolerance, integer max_iter 1..4294967295, no unit. |
| `n` | range of cells | none | as for `equilibrium_tp` | Moles, one per species; positive finite starts are warm; read row by row. |
| `work` | range of cells | none | as for `equilibrium_tp` | Workspace, at least equilibrium_work_len values; read row by row. |

- **Result:** The temperature, the total moles and the iterations. The moles are in `n`. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, `s_r` is outside the range of the data, or the inner solve fails. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.EQUILIBRIUM_SP(A22:R24, 30, 1, A26:B26, A27:B27, A28:AN28) | 263.126024009, 1.18356531628, 97.0000000000, 0.367130632558, 0.816434683721, 3.63286936744, 2.00000000000, 0.00000000000, -1.10105803304, -17.1747847213, 0.00000000000, -1.00203754724, -0.202808365214, -16.0042158365, -33.9782297398, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It searches the temperature at which the equilibrium mixture has the given entropy.

### `SOLVE_DENSE`

- **In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

- **Call:** `=COMBUSTION.SOLVE_DENSE(n, a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number in one cell | none | the number of equations | Matrix order, integer 1..4294967295, no unit. |
| `a` | range of cells | none | the `n` by `n` numbers, row by row | Finite n by n matrix, no unit; read row by row. |
| `b` | range of cells | none | the `n` right-hand numbers | Finite right side of length n, no unit; read row by row. |

- **Result:** Nothing. The answer replaces `b`. A result with many values spills into the cells next to the formula.
- **Errors:** A size is wrong, a number is not finite, or the matrix is singular (has no single answer). The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.SOLVE_DENSE(2, A30:D30, A31:B31) | 2.00000000000, 0.00000000000, 0.00000000000, 4.00000000000, 3.00000000000, 2.00000000000
```

- **Method:** Gaussian elimination with partial pivoting.

### `CHARACTERISTIC_VELOCITY`

- **In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

- **Call:** `=COMBUSTION.CHARACTERISTIC_VELOCITY(gamma, r_specific, t_c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | number in one cell | none |  | Finite heat capacity ratio greater than 1, no unit. |
| `r_specific` | number in one cell | J/(kg K) | the gas constant for one kilogram, in J/ | Finite positive specific gas constant in J/(kg K). |
| `t_c` | number in one cell | K | the chamber temperature in K | Finite positive chamber temperature in K. |

- **Result:** The characteristic velocity in m/s. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not finite or not in its range. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.CHARACTERISTIC_VELOCITY(1.4, 287, 3000) | 1355.13104901
```

- **Method:** It uses the closed-form relation for a gas with constant gamma.

### `THRUST_COEFFICIENT`

- **In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

- **Call:** `=COMBUSTION.THRUST_COEFFICIENT(gamma, pe_pc, ambient_pc, area_ratio)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | number in one cell | none |  | Finite heat capacity ratio greater than 1, no unit. |
| `pe_pc` | number in one cell | none | the exit pressure divided by the chamber pressure | Exit/chamber pressure ratio in (0, 1], finite, no unit. |
| `ambient_pc` | number in one cell | none | the outside pressure divided by the chamber pressure | Finite nonnegative ambient/chamber pressure ratio, no unit. |
| `area_ratio` | number in one cell | none | the exit area divided by the throat area | Finite exit/throat area ratio at least 1, no unit. |

- **Result:** The thrust coefficient, with no unit. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not finite or not in its range. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.THRUST_COEFFICIENT(1.4, 0.05, 0.01, 8) | 1.69386647174
```

- **Method:** It uses the closed-form relation, with a term for the outside pressure.

### `EXHAUST_VELOCITY`

- **In plain words:** Tells you how fast the gas leaves the nozzle.

- **Call:** `=COMBUSTION.EXHAUST_VELOCITY(gamma, r_specific, t_c, pe_pc)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | number in one cell | none |  | Finite heat capacity ratio greater than 1, no unit. |
| `r_specific` | number in one cell | J/(kg K) | in J/ | Finite positive specific gas constant in J/(kg K). |
| `t_c` | number in one cell | K | in K | Finite positive chamber temperature in K. |
| `pe_pc` | number in one cell | none | the exit pressure divided by the chamber pressure | Exit/chamber pressure ratio in (0, 1], finite, no unit. |

- **Result:** The exit speed in m/s. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not finite or not in its range. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.EXHAUST_VELOCITY(1.4, 287, 3000, 0.05) | 1861.76911305
```

- **Method:** It uses the closed-form relation for an ideal, smooth expansion.

### `AREA_RATIO_FROM_MACH`

- **In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

- **Call:** `=COMBUSTION.AREA_RATIO_FROM_MACH(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | number in one cell | none |  | Finite heat capacity ratio greater than 1, no unit. |
| `mach` | number in one cell | none |  | Finite Mach number greater than 0, no unit. |

- **Result:** The local area divided by the throat area. A result with many values spills into the cells next to the formula.
- **Errors:** `gamma` or `mach` is not finite or not in its range. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.AREA_RATIO_FROM_MACH(1.4, 2) | 1.68750000000
```

- **Method:** It uses the closed-form area-Mach relation.

### `PRESSURE_RATIO_FROM_MACH`

- **In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

- **Call:** `=COMBUSTION.PRESSURE_RATIO_FROM_MACH(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | number in one cell | none |  | Finite heat capacity ratio greater than 1, no unit. |
| `mach` | number in one cell | none |  | Finite Mach number greater than 0, no unit. |

- **Result:** The local pressure divided by the chamber pressure. A result with many values spills into the cells next to the formula.
- **Errors:** `gamma` or `mach` is not finite or not in its range. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.PRESSURE_RATIO_FROM_MACH(1.4, 2) | 0.127804525463
```

- **Method:** It uses the closed-form smooth-flow pressure relation.

### `MACH_FROM_AREA_RATIO`

- **In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

- **Call:** `=COMBUSTION.MACH_FROM_AREA_RATIO(gamma, area_ratio, supersonic)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | number in one cell | none |  | Finite heat capacity ratio greater than 1, no unit. |
| `area_ratio` | number in one cell | none |  | Finite area/throat area ratio at least 1, no unit. |
| `supersonic` | number in one cell | none | true for the faster answer and false for the slower one | TRUE selects the supersonic branch; FALSE selects subsonic, no unit. |

- **Result:** The Mach number. At area ratio 1 it is 1. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, the search has no answer in its range, or the search does not finish. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.MACH_FROM_AREA_RATIO(1.4, 1.6875, 1) | 2.00000000000
```

- **Method:** It solves the area-Mach relation for the branch that you choose.

### `NORMAL_SHOCK`

- **In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

- **Call:** `=COMBUSTION.NORMAL_SHOCK(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | number in one cell | none |  | Finite heat capacity ratio greater than 1, no unit. |
| `mach` | number in one cell | none | the Mach number in front of the shock | Finite Mach number at least 1, no unit. |

- **Result:** Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure. A result with many values spills into the cells next to the formula.
- **Errors:** `gamma` or `mach` is not finite or not in its range. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.NORMAL_SHOCK(1.4, 2) | 0.577350269190, 4.50000000000, 2.66666666667, 1.68750000000, 0.720873861485
```

- **Method:** It uses the closed-form shock relations.

### `EQUILIBRIUM_CONDENSED_TP`

- **In plain words:** Finds the gas and solid or liquid amounts at a given temperature and pressure.

- **Call:** `=COMBUSTION.EQUILIBRIUM_CONDENSED_TP(system, gas_species, t, p_ratio, options, n, work)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | range of cells | none |  | First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species. |
| `gas_species` | number in one cell | none |  | Count of gas species, which come first in system; integer, no unit. |
| `t` | number in one cell | none |  | Temperature in K, finite and positive. |
| `p_ratio` | number in one cell | none |  | Pressure divided by data pressure, finite and positive, no unit. |
| `options` | range of cells | none |  | One row: positive finite tolerance, integer max_iter 1..4294967295, no unit. |
| `n` | range of cells | none |  | Moles, one per species; read row by row. |
| `work` | range of cells | none |  | Workspace, at least equilibrium_work_len values; read row by row. |

- **Result:** The temperature, the total moles, the iterations and the moles of each species. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, or the solve fails. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.EQUILIBRIUM_CONDENSED_TP(A22:R24, 2, 1500, 1, A26:B26, A27:B27, A28:AN28) | 1500.00000000, 1.99998473468, 10.0000000000, 1.99996946935, 0.0000152653243301, 2.00003053086, 2.00000000022, 0.00000000000, -1.99996946982, -22.0962789876, 7.10553582425e-15, -22.0962713548, -32.4094917419, 0.693131915119, -11.0899266854, -1.08013153868e-10, -2.16040518699e-10, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It solves the equilibrium with the condensed species held at unit activity.

### `EQUILIBRIUM_DERIVATIVES`

- **In plain words:** Find heat capacity and sound gamma at equilibrium.

- **Call:** `=COMBUSTION.EQUILIBRIUM_DERIVATIVES(system, t, p_ratio, options, n, work)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | range of cells | none |  | First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species. |
| `t` | number in one cell | none |  | Temperature in K, finite and positive. |
| `p_ratio` | number in one cell | none |  | Pressure divided by data pressure, finite and positive, no unit. |
| `options` | range of cells | none |  | One row: positive finite tolerance, integer max_iter 1..4294967295, no unit. |
| `n` | range of cells | none |  | Moles, one per species; read row by row. |
| `work` | range of cells | none |  | Workspace, at least equilibrium_work_len values; read row by row. |

- **Result:** The state and its derivatives, then the moles. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, or the solve fails. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.EQUILIBRIUM_DERIVATIVES(A22:R24, 1500, 1, A26:B26, A27:B27, A28:AN28) | 1500.00000000, 1.99998473468, 11.0000000000, 7.00027095243, 5.00016409653, 1.00003434646, -1.00000763255, 1.40000824319, 1.39999755764, 1.99996946935, 0.0000152653243301, 2.00003053065, 2.00000000000, 0.00000000000, -1.99996946982, 2.00003053065, 2.00000000000, 0.00000000000, -1.99996946982, -3.49996565302, 0.0000343464554245, 0.999992367338, -0.00000763254564999, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It solves the equilibrium, then solves the linear system of the derivatives.

### `EQUILIBRIUM_IONS_TP`

- **In plain words:** Finds charged gas amounts while keeping total charge zero.

- **Call:** `=COMBUSTION.EQUILIBRIUM_IONS_TP(system, charges, electron, t, p_ratio, options, n, work)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | range of cells | none |  | First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species. |
| `charges` | range of cells | none |  | Charge of each species, finite, one per species; read row by row. |
| `electron` | number in one cell | none |  | Index of the electron species, integer from 0, no unit. |
| `t` | number in one cell | none |  | Temperature in K, finite and positive. |
| `p_ratio` | number in one cell | none |  | Pressure divided by data pressure, finite and positive, no unit. |
| `options` | range of cells | none |  | One row: positive finite tolerance, integer max_iter 1..4294967295, no unit. |
| `n` | range of cells | none |  | Moles, one per species; read row by row. |
| `work` | range of cells | none |  | Workspace, at least equilibrium_work_len values; read row by row. |

- **Result:** The temperature, the total moles, the iterations and the moles of each species. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, or the solve fails. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.EQUILIBRIUM_IONS_TP(A22:R24, A18:B18, 0, 1500, 1, A26:B26, A27:B27, A28:AN28) | #NUM!: invalid_input (electron): must index an atomless species of charge -1
```

- **Method:** It adds a charge balance to the element balance. The example sheet has no electron species, so the example shows the error.

### `EQUILIBRIUM_NEWTON_TP`

- **In plain words:** Solve at fixed temperature and pressure.

- **Call:** `=COMBUSTION.EQUILIBRIUM_NEWTON_TP(system, t, p_ratio, options, n, work)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | range of cells | none |  | First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species. |
| `t` | number in one cell | none |  | Temperature in K, finite and positive. |
| `p_ratio` | number in one cell | none |  | Pressure divided by data pressure, finite and positive, no unit. |
| `options` | range of cells | none |  | One row: positive finite tolerance, integer max_iter 1..4294967295, no unit. |
| `n` | range of cells | none |  | Moles, one per species; read row by row. |
| `work` | range of cells | none |  | Workspace, at least equilibrium_work_len values; read row by row. |

- **Result:** The temperature, the total moles, the iterations and the moles of each species. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, or the solve fails. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.EQUILIBRIUM_NEWTON_TP(A22:R24, 1500, 1, A26:B26, A27:B27, A28:AN28) | 1500.00000000, 1.99998473468, 11.0000000000, 1.99996946935, 0.0000152653243301, 2.00003053065, 2.00000000000, 6.99996946935, 0.00000000000, -1.99996946982, 0.0000686918622455, 0.00000000000, 0.00000000000, 1.00000000000, -22.0962789876, -3.55276791213e-15, 0.00000000000, 0.693131915119, -11.0899266854, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It uses Newton steps on the element and species balances.

### `EQUILIBRIUM_NEWTON_HP`

- **In plain words:** Solve at fixed enthalpy and pressure.

- **Call:** `=COMBUSTION.EQUILIBRIUM_NEWTON_HP(system, h_r, p_ratio, t_start, options, n, work)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | range of cells | none |  | First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species. |
| `h_r` | number in one cell | none |  | Finite enthalpy H/R in mol K, in the moles of system element totals. |
| `p_ratio` | number in one cell | none |  | Pressure divided by data pressure, finite and positive, no unit. |
| `t_start` | number in one cell | none |  | Start temperature in K, finite and positive. |
| `options` | range of cells | none |  | One row: positive finite tolerance, integer max_iter 1..4294967295, no unit. |
| `n` | range of cells | none |  | Moles, one per species; read row by row. |
| `work` | range of cells | none |  | Workspace, at least equilibrium_work_len values; read row by row. |

- **Result:** The temperature, the total moles, the iterations and the moles of each species. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, or the solve fails. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.EQUILIBRIUM_NEWTON_HP(A22:R24, 4000, 1, 1000, A26:B26, A27:B27, A28:AN28) | 574.097907488, 1.99578707526, 8.00000000000, 1.99157415052, 0.00421292474072, 6.96439581886, 6.96745267284, 31.3884690532, -2.22044604925e-16, -2.00087785188, -2.04652926315, 0.00000000000, 0.00000000000, -2.07804159020, -18.7369129731, -3.63754276689e-15, -3.38747951593e-15, 0.688925356448, -5.46959815973, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It uses Newton steps on the temperature and the species.

### `EQUILIBRIUM_NEWTON_SP`

- **In plain words:** Solve at fixed entropy and pressure.

- **Call:** `=COMBUSTION.EQUILIBRIUM_NEWTON_SP(system, s_r, p_ratio, t_start, options, n, work)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | range of cells | none |  | First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species. |
| `s_r` | number in one cell | none |  | Finite entropy S/R in mol, in the moles of system element totals. |
| `p_ratio` | number in one cell | none |  | Pressure divided by data pressure, finite and positive, no unit. |
| `t_start` | number in one cell | none |  | Start temperature in K, finite and positive. |
| `options` | range of cells | none |  | One row: positive finite tolerance, integer max_iter 1..4294967295, no unit. |
| `n` | range of cells | none |  | Moles, one per species; read row by row. |
| `work` | range of cells | none |  | Workspace, at least equilibrium_work_len values; read row by row. |

- **Result:** The temperature, the total moles, the iterations and the moles of each species. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, or the solve fails. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.EQUILIBRIUM_NEWTON_SP(A22:R24, 30, 1, 1000, A26:B26, A27:B27, A28:AN28) | 263.126024009, 1.18356531628, 11.0000000000, 0.367130632558, 0.816434683721, 52.4096532073, 30.0000000000, -123.132423475, 0.00000000000, -1.14482726613, 0.349275748690, 0.00000000000, 0.00000000000, -1.47320660894, -17.1747847213, -2.94296440160e-15, -9.64620619333e-15, -1.00203754724, -0.202808365214, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It uses Newton steps on the temperature and the species.

### `EQUILIBRIUM_SOUND_SPEED`

- **In plain words:** Find sound speed at equilibrium.

- **Call:** `=COMBUSTION.EQUILIBRIUM_SOUND_SPEED(system, t, p_ratio, molar_mass, options, n, work)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | range of cells | none |  | First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species. |
| `t` | number in one cell | none |  | Temperature in K, finite and positive. |
| `p_ratio` | number in one cell | none |  | Pressure divided by data pressure, finite and positive, no unit. |
| `molar_mass` | range of cells | none |  | Molar mass of each species in kg/mol, finite and positive; read row by row. |
| `options` | range of cells | none |  | One row: positive finite tolerance, integer max_iter 1..4294967295, no unit. |
| `n` | range of cells | none |  | Moles, one per species; read row by row. |
| `work` | range of cells | none |  | Workspace, at least equilibrium_work_len values; read row by row. |

- **Result:** The sound speed in m/s, then the state and its derivatives. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, or the solve fails. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.EQUILIBRIUM_SOUND_SPEED(A22:R24, 1500, 1, A20:B20, A26:B26, A27:B27, A28:AN28) | 1044.63234617, 1.99996946935, 0.0000152653243301, 2.00003053065, 2.00000000000, 0.00000000000, -1.99996946982, 2.00003053065, 2.00000000000, 0.00000000000, -1.99996946982, -3.49996565302, 0.0000343464554245, 0.999992367338, -0.00000763254564999, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It uses the equilibrium derivatives.

### `REFLECTED_SHOCK`

- **In plain words:** Find the shock that returns from a closed wall. The gas starts and ends at rest at the wall.

- **Call:** `=COMBUSTION.REFLECTED_SHOCK(gamma, mach)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | number in one cell | none |  | Finite heat capacity ratio greater than 1, no unit. |
| `mach` | number in one cell | none |  | Finite Mach number at least 1, no unit. |

- **Result:** The reflected Mach number and the ratios of the states. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, or the solve fails. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.REFLECTED_SHOCK(1.4, 2) | 1.73205080757, 3.33333333333, 2.25000000000, 1.48148148148
```

- **Method:** It uses the closed-form shock relations.

### `ROCKET_FINITE_AREA`

- **In plain words:** Find the gas states and nozzle performance when the combustion chamber has a finite area.

- **Call:** `=COMBUSTION.ROCKET_FINITE_AREA(system, molar_mass, input, n_injector, n_combustor, n_exit, work)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | range of cells | none |  | First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species. |
| `molar_mass` | range of cells | none |  | Molar mass of each species in kg/mol, finite and positive; read row by row. |
| `input` | range of cells | none |  | One row: h_r (mol K), pinj_ratio, pinj_pe, ac_at; finite, no unit except h_r. |
| `n_injector` | range of cells | none |  | Moles at the injector, one per species; read row by row. |
| `n_combustor` | range of cells | none |  | Moles at the combustor, one per species; read row by row. |
| `n_exit` | range of cells | none |  | Moles at the exit, one per species; read row by row. |
| `work` | range of cells | none |  | Workspace of at least equilibrium_work_len values; read row by row. |

- **Result:** The performance values of the rocket. A result with many values spills into the cells next to the formula. The example sheet gives masses that do not keep the reaction mass, so the example shows the error.
- **Errors:** An input is not valid, or the solve fails. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.ROCKET_FINITE_AREA(A22:R24, A20:B20, A30:D30, A27:B27, A27:B27, A27:B27, A28:AN28) | #NUM!: invalid_input (pinj_ratio): must be finite and greater than 0
```

- **Method:** It solves the injector, the combustor and the exit in turn.

### `ROCKET_FINITE_AREA_WITH_OPTIONS`

- **In plain words:** Find the finite-area chamber and nozzle result with your chosen solve limits.

- **Call:** `=COMBUSTION.ROCKET_FINITE_AREA_WITH_OPTIONS(system, molar_mass, input, options, n_injector, n_combustor, n_exit, work)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | range of cells | none |  | First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species. |
| `molar_mass` | range of cells | none |  | Molar mass of each species in kg/mol, finite and positive; read row by row. |
| `input` | range of cells | none |  | One row: h_r (mol K), pinj_ratio, pinj_pe, ac_at; finite, no unit except h_r. |
| `options` | range of cells | none |  | One row: positive finite tolerance, integer max_iter 1..4294967295, no unit. |
| `n_injector` | range of cells | none |  | Moles at the injector, one per species; read row by row. |
| `n_combustor` | range of cells | none |  | Moles at the combustor, one per species; read row by row. |
| `n_exit` | range of cells | none |  | Moles at the exit, one per species; read row by row. |
| `work` | range of cells | none |  | Workspace of at least equilibrium_work_len values; read row by row. |

- **Result:** The performance values of the rocket. A result with many values spills into the cells next to the formula. The example sheet gives masses that do not keep the reaction mass, so the example shows the error.
- **Errors:** An input is not valid, or the solve fails. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.ROCKET_FINITE_AREA_WITH_OPTIONS(A22:R24, A20:B20, A30:D30, A26:B26, A27:B27, A27:B27, A27:B27, A28:AN28) | #NUM!: invalid_input (pinj_ratio): must be finite and greater than 0
```

- **Method:** It solves the injector, the combustor and the exit in turn.

### `MACH_FROM_SHOCK_PRESSURE_RATIO`

- **In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

- **Call:** `=COMBUSTION.MACH_FROM_SHOCK_PRESSURE_RATIO(gamma, p2_p1)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `gamma` | number in one cell | none |  | Finite heat capacity ratio greater than 1, no unit. |
| `p2_p1` | number in one cell | none | the pressure behind the shock divided by the pressure in front | Finite downstream/upstream pressure ratio at least 1, no unit. |

- **Result:** The Mach number in front of the shock. A result with many values spills into the cells next to the formula.
- **Errors:** `gamma` or `p2_p1` is not finite or not in its range. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.MACH_FROM_SHOCK_PRESSURE_RATIO(1.4, 4.5) | 2.00000000000
```

- **Method:** It inverts the closed-form shock relation.

### `FROZEN_GAMMA`

- **In plain words:** Tells you the gamma of a mixture at one temperature when its make-up stays fixed.

- **Call:** `=COMBUSTION.FROZEN_GAMMA(thermo, n, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | the species | NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7]. |
| `n` | range of cells | mol | the moles | Finite nonnegative moles, one per species, positive finite sum; read row by row. |
| `t` | number in one cell | K | the temperature in K | Temperature in K, finite, positive, within every species range. |

- **Result:** Gamma, with no unit. A result with many values spills into the cells next to the formula.
- **Errors:** `n` or `t` is not valid, or `t` is outside a species range. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.FROZEN_GAMMA(A3:Q4, A6:B6, 500) | 1.33333333333
```

- **Method:** It divides the heat capacity by the heat capacity minus the total moles.

### `FROZEN_SOUND_SPEED`

- **In plain words:** Tells you how fast sound moves in a mixture whose make-up stays fixed.

- **Call:** `=COMBUSTION.FROZEN_SOUND_SPEED(thermo, n, molar_mass, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | the species | NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7]. |
| `n` | range of cells | mol | the moles | Finite nonnegative moles, one per species, positive finite sum; read row by row. |
| `molar_mass` | range of cells | kg/mol | the mass of one mole of each species in kg/mol | Finite positive molar masses in kg/mol, one per species; read row by row. |
| `t` | number in one cell | K | the temperature in K | Temperature in K, finite, positive, within every species range. |

- **Result:** The speed of sound in m/s. A result with many values spills into the cells next to the formula.
- **Errors:** `n`, `molar_mass` or `t` is not valid, or `t` is outside a species range. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.FROZEN_SOUND_SPEED(A3:Q4, A6:B6, A20:B20, 500) | 429.843966991
```

- **Method:** It uses gamma, the gas constant, the temperature and the mean molar mass.

### `ROCKET_FROZEN`

- **In plain words:** Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.

- **Call:** `=COMBUSTION.ROCKET_FROZEN(thermo, n, molar_mass, t_c, pc_pe)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | the species | NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7]. |
| `n` | range of cells | mol | the moles in the chamber | Finite nonnegative moles, one per species, positive finite sum; read row by row. |
| `molar_mass` | range of cells | kg/mol | in kg/mol | Finite positive molar masses in kg/mol, one per species; read row by row. |
| `t_c` | number in one cell | K | the chamber temperature in K | Finite positive chamber temperature in K. Within every species range. |
| `pc_pe` | number in one cell | none | the chamber pressure divided by the exit pressure | Finite chamber/exit pressure ratio greater than 1, exit below throat, no unit. |

- **Result:** A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s). A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, a temperature is outside a species range, or an inner search fails. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.ROCKET_FROZEN(A3:Q4, A6:B6, A20:B20, 900, 20) | 900.000000000, 771.428577475, 0.539775110635, 425.583724051, 1025.60764321, 3.10044886145, 741.860273485, 1.38248087931, 1140.61263523
```

- **Method:** It follows a smooth expansion with the heat capacity that changes with temperature, and finds the throat where the mass flow peaks.

### `ROCKET_SHIFTING`

- **In plain words:** Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.

- **Call:** `=COMBUSTION.ROCKET_SHIFTING(system, molar_mass, h_r, pc_ratio, pc_pe, options, n, work)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `system` | range of cells | none |  | First row: element totals (mol), padded; species rows: NASA7's 17 fields then finite element counts; nonempty species and totals. |
| `molar_mass` | range of cells | kg/mol | in kg/mol | Finite positive molar masses in kg/mol, one per species; read row by row. |
| `h_r` | number in one cell | mol K | the reactant enthalpy divided by R in mole kelvin | Finite reactant enthalpy H/R in mol K, reachable in the common species range. |
| `pc_ratio` | number in one cell | none | the chamber pressure divided by the data pressure | Finite positive chamber/reference pressure ratio, no unit. |
| `pc_pe` | number in one cell | none | the chamber pressure divided by the exit pressure | Finite chamber/exit pressure ratio greater than 1, exit below throat, no unit. |
| `options` | range of cells | none |  | One row: positive finite tolerance, integer max_iter 1..4294967295, no unit. |
| `n` | range of cells | none | as for `equilibrium_tp` | Moles workspace, one per species; positive finite starts are warm; read row by row. |
| `work` | range of cells | none | as for `equilibrium_tp` | Workspace of at least equilibrium_work_len values; read row by row. |

- **Result:** A rocket result, as for `rocket_frozen`. The exit moles are in `n`. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, an equilibrium solve fails, or the throat search fails. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.ROCKET_SHIFTING(A22:R24, A20:B20, 4000, 1, 20, A26:B26, A27:B27, A28:AN28) | 574.097907488, 482.283733896, 0.531730612424, 296.515232582, 1110.64546665, 3.25902928790, 798.569528374, 1.39079369696, 1240.77354072, 1.75777530319, 0.121112348406, 2.24222469681, 2.00000000000, 0.00000000000, -1.78394253069, -19.4847082946, 3.98299117566e-15, 0.564048977207, -2.11103666495, -16.4223450712, -33.2319677236, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000, 0.00000000000
```

- **Method:** It solves the chamber equilibrium and then solves equilibrium at the same entropy at each point of the expansion.

### `REACTION_S_R`

- **In plain words:** Tells you how much the disorder of the energy changes in a reaction.

- **Call:** `=COMBUSTION.REACTION_S_R(thermo, nu, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | the species | NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7]. |
| `nu` | range of cells | none | the signed coefficients | Finite signed coefficients, one per species; negative for reactants; read row by row. |
| `t` | number in one cell | K | the temperature in K | Temperature in K, finite, positive, within every species range. |

- **Result:** The reaction entropy divided by R. A result with many values spills into the cells next to the formula.
- **Errors:** `nu` or `t` is not valid, or `t` is outside a species range. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.REACTION_S_R(A3:Q4, A18:B18, 500) | 8.21460809842
```

- **Method:** It adds the entropy of each species, weighted by its coefficient.

### `REACTION_CP_R`

- **In plain words:** Tells you how the heat of a reaction changes when the temperature rises.

- **Call:** `=COMBUSTION.REACTION_CP_R(thermo, nu, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | the species | NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7]. |
| `nu` | range of cells | none | the signed coefficients | Finite signed coefficients, one per species; negative for reactants; read row by row. |
| `t` | number in one cell | K | the temperature in K | Temperature in K, finite, positive, within every species range. |

- **Result:** The reaction heat capacity divided by R. A result with many values spills into the cells next to the formula.
- **Errors:** `nu` or `t` is not valid, or `t` is outside a species range. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.REACTION_CP_R(A3:Q4, A18:B18, 500) | 1.00000000000
```

- **Method:** It adds the heat capacity of each species, weighted by its coefficient.

### `REACTION_LN_KC`

- **In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

- **Call:** `=COMBUSTION.REACTION_LN_KC(thermo, nu, t, p_ref)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `thermo` | range of cells | none | the species | NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7]. |
| `nu` | range of cells | none | the signed coefficients | Finite signed coefficients, one per species; negative for reactants; read row by row. |
| `t` | number in one cell | K | the temperature in K | Temperature in K, finite, positive, within every species range. |
| `p_ref` | number in one cell | none | the reference pressure in Pa | Finite positive species reference pressure in Pa. |

- **Result:** The natural logarithm of the concentration equilibrium constant. A result with many values spills into the cells next to the formula.
- **Errors:** `nu`, `p_ref` or `t` is not valid, or `t` is outside a species range. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.REACTION_LN_KC(A3:Q4, A18:B18, 500, 1) | 13.2146080984
```

- **Method:** It takes the logarithm of the pressure constant and adds a term for the change in moles.

### `ARRHENIUS_RATE`

- **In plain words:** Tells you how fast a reaction goes at a given temperature.

- **Call:** `=COMBUSTION.ARRHENIUS_RATE(a, b, ea_r, t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number in one cell | none | the rate factor | Finite positive prefactor; rate units divided by K^b. |
| `b` | number in one cell | none | the temperature exponent | Finite temperature exponent, no unit. |
| `ea_r` | number in one cell | K | the activation energy divided by R in K | Finite activation energy divided by R in K. |
| `t` | number in one cell | K | the temperature in K | Finite positive temperature in K. |

- **Result:** The rate constant, in logarithmic form. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid or the result is not finite. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.ARRHENIUS_RATE(1e7, 0.5, 5000, 1200) | 5370692.42932
```

- **Method:** It uses the Arrhenius formula in logarithmic form.

### `FALLOFF_RATE_LINDEMANN`

- **In plain words:** Tells you the speed of a reaction that depends on pressure, with the simplest blending rule.
- **Call:** `=COMBUSTION.FALLOFF_RATE_LINDEMANN(k0, kinf, m)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k0` | number in one cell | set by you | the low-pressure rate constant | Finite, nonnegative. |
| `kinf` | number in one cell | set by you | the high-pressure rate constant | Finite, positive. |
| `m` | number in one cell | set by you | the third-body concentration | Finite, nonnegative, units consistent with k0 and kinf. |

- **Result:** The rate constant, in the units of kinf.
- **Errors:** An input is not valid or the result is not finite. The cell shows `#NUM!` for a bad value. Point at the cell to read the message, then correct the input.
- **Example:**

```text
=COMBUSTION.FALLOFF_RATE_LINDEMANN(1500, 2000000, 40) | 58252.4271845
```

- **Method:** It uses the Lindemann falloff form.

### `FALLOFF_RATE_TROE`

- **In plain words:** Tells you the speed of a pressure-dependent reaction with the Troe correction.
- **Call:** `=COMBUSTION.FALLOFF_RATE_TROE(k0, kinf, m, t, a, t3, t1, t2, has_t2)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k0` | number in one cell | set by you | the low-pressure rate constant | Finite, nonnegative. |
| `kinf` | number in one cell | set by you | the high-pressure rate constant | Finite, positive. |
| `m` | number in one cell | set by you | the third-body concentration | Finite, nonnegative, units consistent with k0 and kinf. |
| `t` | number in one cell | K | the temperature | Finite, positive. |
| `a` | number in one cell | none | Troe parameter a | Finite. |
| `t3` | number in one cell | K | Troe parameter T*** | Finite. |
| `t1` | number in one cell | K | Troe parameter T* | Finite. |
| `t2` | number in one cell | K | Troe parameter T** | Read only when has_t2 is true. |
| `has_t2` | true or false | none | whether to use t2 | 1 or 0. |

- **Result:** The rate constant, in the units of kinf.
- **Errors:** An input is not valid or the result is not finite. The cell shows `#NUM!` for a bad value. Point at the cell to read the message, then correct the input.
- **Example:**

```text
=COMBUSTION.FALLOFF_RATE_TROE(1500, 2000000, 40, 1000, 0.6, 100, 2000, 5000, 1) | 36687.3076846
```

- **Method:** It uses the Troe falloff form.

### `FALLOFF_RATE_SRI`

- **In plain words:** Tells you the speed of a pressure-dependent reaction with the SRI correction.
- **Call:** `=COMBUSTION.FALLOFF_RATE_SRI(k0, kinf, m, t, a, b, c, d, e)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k0` | number in one cell | set by you | the low-pressure rate constant | Finite, nonnegative. |
| `kinf` | number in one cell | set by you | the high-pressure rate constant | Finite, positive. |
| `m` | number in one cell | set by you | the third-body concentration | Finite, nonnegative, units consistent with k0 and kinf. |
| `t` | number in one cell | K | the temperature | Finite, positive. |
| `a` | number in one cell | none | SRI parameter a | Finite. |
| `b` | number in one cell | K | SRI parameter b | Finite. |
| `c` | number in one cell | K | SRI parameter c | Finite. |
| `d` | number in one cell | none | SRI parameter d | Finite. |
| `e` | number in one cell | none | SRI parameter e | Finite. |

- **Result:** The rate constant, in the units of kinf.
- **Errors:** An input is not valid or the result is not finite. The cell shows `#NUM!` for a bad value. Point at the cell to read the message, then correct the input.
- **Example:**

```text
=COMBUSTION.FALLOFF_RATE_SRI(1500, 2000000, 40, 1000, 0.54, 201, 1024, 1, 0) | 54836.8391787
```

- **Method:** It uses the SRI falloff form.

### `REVERSE_RATE_CONSTANT`

- **In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

- **Call:** `=COMBUSTION.REVERSE_RATE_CONSTANT(kf, ln_kc)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kf` | number in one cell | none | the forward rate constant | Finite nonnegative forward rate constant, reaction-dependent units. |
| `ln_kc` | number in one cell | none | the natural logarithm of the concentration equilibrium constant | Finite logarithm of Kc in concentration units, no unit. |

- **Result:** The reverse rate constant. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid or the result is not finite. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.REVERSE_RATE_CONSTANT(3, 1.5) | 0.669390480445
```

- **Method:** It divides the forward rate constant by the equilibrium constant.

### `RATE_OF_PROGRESS`

- **In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

- **Call:** `=COMBUSTION.RATE_OF_PROGRESS(kf, kr, conc, nu)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kf` | number in one cell | none | the forward and reverse rate constants | Finite nonnegative forward constant, units consistent with conc and nu. |
| `kr` | number in one cell | none | the forward and reverse rate constants | Finite nonnegative reverse constant, units consistent with conc and nu. |
| `conc` | range of cells | none | the concentrations | Finite nonnegative concentrations in a consistent concentration unit; read row by row. |
| `nu` | range of cells | none | the signed coefficients, one for each concentration | Finite signed coefficients, one per concentration, negative for reactants; read row by row. |

- **Result:** The net rate. A result with many values spills into the cells next to the formula.
- **Errors:** An input is not valid, the lists differ in length, or the result is not finite. The cell shows `#NUM!` for a bad value or no answer, and `#VALUE!` for no convergence or a singular matrix. Point at the cell to read the message, then correct the input.
- **Example:** the cells are in the sheet of Quick start.

```text
=COMBUSTION.RATE_OF_PROGRESS(3, 0.5, A19:B19, A18:B18) | 5.50000000000
```

- **Method:** It uses the law of mass action for the forward and the reverse step.

## Numbers with an uncertainty

More in the [guide](https://github.com/ricemath/ricemath-combustion/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Each function in the table below has a twin with `_U` at the end. The twin takes the same inputs in the same order, then one standard deviation for each input in the same order (`s_gamma`, `s_q_rt`, and so on). The `supersonic` flag of `MACH_FROM_AREA_RATIO_U` has no standard deviation. Existing formulas do not change: the plain function keeps its name, its arguments and its result.

The same name cannot work for both calls, because a cell holds one number. A plain function returns one number. The `_U` function returns a row of three cells for each output: the value, the standard deviation (in the unit of the value) and a note. A function with many outputs returns one row for each output, in the order of the plain function.

- The value is the same number as the plain function gives.
- A standard deviation of 0, or an empty cell, means the input is exact. If all inputs are exact, the standard deviation of the result is 0.
- The note cell is empty, or it holds the warning `near_limit: <input>`. The warning means that the input plus or minus 2 standard deviations leaves its range. The result is complete; the warning is never hidden.
- An output that is not available at that point shows `#N/A` in the first two cells and the reason in the note cell. The other outputs are normal. If no output is left, the formula shows an error.
- A standard deviation that is negative, infinite or not a number gives `#NUM!`, and the message names `std_dev`. Point at the cell to read it.

Each function below shows the plain formula and the `_U` formula side by side. The plain formula has one cell (or one row) of results; the `_U` formula spills into three cells for each output.

A warning, and a refused call:

```text
=COMBUSTION.REVERSE_RATE_CONSTANT_U(2, 1, 1.5, 0) | 0.735758882343, 0.551819161757, near_limit: kf
=COMBUSTION.REVERSE_RATE_CONSTANT_U(2, 1, -1, 0) | #NUM!: bad_std_dev (std_dev): std_dev of input `kf` is negative, infinite or NaN
```

### `ARRHENIUS_RATE_U`

- **Call:** `=COMBUSTION.ARRHENIUS_RATE_U(a, b, ea_r, t, s_a, s_b, s_ea_r, s_t)`
- **Result:** the rate constant as one row for each output: value, std_dev, note.

```text
=COMBUSTION.ARRHENIUS_RATE(1e10, 0.5, 8000, 1000) | 106082597.404
=COMBUSTION.ARRHENIUS_RATE_U(1e10, 0.5, 8000, 1000, 0, 0, 0, 10) | 106082597.404, 9017020.77932, ""
```

### `REVERSE_RATE_CONSTANT_U`

- **Call:** `=COMBUSTION.REVERSE_RATE_CONSTANT_U(kf, ln_kc, s_kf, s_ln_kc)`
- **Result:** the reverse rate constant as one row for each output: value, std_dev, note.

```text
=COMBUSTION.REVERSE_RATE_CONSTANT(2, 1) | 0.735758882343
=COMBUSTION.REVERSE_RATE_CONSTANT_U(2, 1, 0.1, 0.05) | 0.735758882343, 0.0520260095023, ""
```

### `FALLOFF_RATE_LINDEMANN_U`

- **Call:** `=COMBUSTION.FALLOFF_RATE_LINDEMANN_U(k0, kinf, m, s_k0, s_kinf, s_m)`
- **Result:** the Lindemann falloff rate constant as one row for each output: value, std_dev, note.

```text
=COMBUSTION.FALLOFF_RATE_LINDEMANN(1000, 1e9, 40) | 39998.4000640
=COMBUSTION.FALLOFF_RATE_LINDEMANN_U(1000, 1e9, 40, 10, 1e7, 1) | 39998.4000640, 1076.94680408, ""
```

### `CHARACTERISTIC_VELOCITY_U`

- **Call:** `=COMBUSTION.CHARACTERISTIC_VELOCITY_U(gamma, r_specific, t_c, s_gamma, s_r_specific, s_t_c)`
- **Result:** the characteristic velocity c* as one row for each output: value, std_dev, note.

```text
=COMBUSTION.CHARACTERISTIC_VELOCITY(1.2, 300, 3500) | 1580.02440419
=COMBUSTION.CHARACTERISTIC_VELOCITY_U(1.2, 300, 3500, 0.01, 3, 35) | 1580.02440419, 12.1328286156, ""
```

### `THRUST_COEFFICIENT_U`

- **Call:** `=COMBUSTION.THRUST_COEFFICIENT_U(gamma, pe_pc, ambient_pc, area_ratio, s_gamma, s_pe_pc, s_ambient_pc, s_area_ratio)`
- **Result:** the thrust coefficient as one row for each output: value, std_dev, note.

```text
=COMBUSTION.THRUST_COEFFICIENT(1.2, 0.02, 0.01, 10) | 1.65485145009
=COMBUSTION.THRUST_COEFFICIENT_U(1.2, 0.02, 0.01, 10, 0.01, 0.001, 0.001, 0.1) | 1.65485145009, 0.0115077431143, ""
```

### `EXHAUST_VELOCITY_U`

- **Call:** `=COMBUSTION.EXHAUST_VELOCITY_U(gamma, r_specific, t_c, pe_pc, s_gamma, s_r_specific, s_t_c, s_pe_pc)`
- **Result:** the exhaust velocity as one row for each output: value, std_dev, note.

```text
=COMBUSTION.EXHAUST_VELOCITY(1.2, 300, 3500, 0.02) | 2456.70323603
=COMBUSTION.EXHAUST_VELOCITY_U(1.2, 300, 3500, 0.02, 0.01, 3, 35, 0.001) | 2456.70323603, 25.4418719156, ""
```

### `AREA_RATIO_FROM_MACH_U`

- **Call:** `=COMBUSTION.AREA_RATIO_FROM_MACH_U(gamma, mach, s_gamma, s_mach)`
- **Result:** the isentropic area ratio as one row for each output: value, std_dev, note.

```text
=COMBUSTION.AREA_RATIO_FROM_MACH(1.4, 2) | 1.68750000000
=COMBUSTION.AREA_RATIO_FROM_MACH_U(1.4, 2, 0.01, 0.05) | 1.68750000000, 0.0707228673498, ""
```

### `PRESSURE_RATIO_FROM_MACH_U`

- **Call:** `=COMBUSTION.PRESSURE_RATIO_FROM_MACH_U(gamma, mach, s_gamma, s_mach)`
- **Result:** the isentropic pressure ratio as one row for each output: value, std_dev, note.

```text
=COMBUSTION.PRESSURE_RATIO_FROM_MACH(1.4, 2) | 0.127804525463
=COMBUSTION.PRESSURE_RATIO_FROM_MACH_U(1.4, 2, 0.01, 0.05) | 0.127804525463, 0.00994415695592, ""
```

### `MACH_FROM_AREA_RATIO_U`

- **Call:** `=COMBUSTION.MACH_FROM_AREA_RATIO_U(gamma, area_ratio, supersonic, s_gamma, s_area_ratio)`
- **Result:** the Mach number at an area ratio as one row for each output: value, std_dev, note.

```text
=COMBUSTION.MACH_FROM_AREA_RATIO(1.2, 5, 1) | 2.78504458453
=COMBUSTION.MACH_FROM_AREA_RATIO_U(1.2, 5, 1, 0.01, 0.1) | 2.78504458453, 0.0231977699592, ""
```

### `MACH_FROM_SHOCK_PRESSURE_RATIO_U`

- **Call:** `=COMBUSTION.MACH_FROM_SHOCK_PRESSURE_RATIO_U(gamma, p2_p1, s_gamma, s_p2_p1)`
- **Result:** the Mach number of a shock as one row for each output: value, std_dev, note.

```text
=COMBUSTION.MACH_FROM_SHOCK_PRESSURE_RATIO(1.4, 4) | 1.88982236505
=COMBUSTION.MACH_FROM_SHOCK_PRESSURE_RATIO_U(1.4, 4, 0.01, 0.1) | 1.88982236505, 0.0227680822318, ""
```

### `CJ_DETONATION_U`

- **Call:** `=COMBUSTION.CJ_DETONATION_U(gamma, q_rt, s_gamma, s_q_rt)`
- **Result:** the Chapman-Jouguet detonation ratios as one row for each output: value, std_dev, note.

```text
=COMBUSTION.CJ_DETONATION(1.4, 10) | 3.95605732278, 9.54606056566, 1.63946053280, 5.82268397114
=COMBUSTION.CJ_DETONATION_U(1.4, 10, 0.02, 0.5) | 3.95605732278, 0.115973366863, ""; 9.54606056566, 0.570168837188, ""; 1.63946053280, 0.00674304471126, ""; 5.82268397114, 0.355669045654, ""
```

### `REFLECTED_SHOCK_U`

- **Call:** `=COMBUSTION.REFLECTED_SHOCK_U(gamma, mach, s_gamma, s_mach)`
- **Result:** the reflected shock ratios as one row for each output: value, std_dev, note.

```text
=COMBUSTION.REFLECTED_SHOCK(1.4, 2) | 1.73205080757, 3.33333333333, 2.25000000000, 1.48148148148
=COMBUSTION.REFLECTED_SHOCK_U(1.4, 2, 0.01, 0.05) | 1.73205080757, 0.0259713556995, ""; 3.33333333333, 0.104116242940, ""; 2.25000000000, 0.0454798156161, ""; 1.48148148148, 0.0202545747417, ""
```

### `NORMAL_SHOCK_U`

- **Call:** `=COMBUSTION.NORMAL_SHOCK_U(gamma, mach, s_gamma, s_mach)`
- **Result:** the normal shock ratios as one row for each output: value, std_dev, note.

```text
=COMBUSTION.NORMAL_SHOCK(1.4, 2) | 0.577350269190, 4.50000000000, 2.66666666667, 1.68750000000, 0.720873861485
=COMBUSTION.NORMAL_SHOCK_U(1.4, 2, 0.01, 0.05) | 0.577350269190, 0.00865711856652, ""; 4.50000000000, 0.233565732480, ""; 2.66666666667, 0.0763538078818, ""; 1.68750000000, 0.0435262133662, ""; 0.720873861485, 0.0234373191003, ""
```

Functions that Excel does not have today are not in this list. `FALLOFF_RATE_TROE` and `FALLOFF_RATE_SRI` are in Excel, but the library has no uncertain form of them yet, so they have no `_U` twin. The other functions of this page take arrays or species data, and are not in the scope of uncertain numbers (see `docs/uncertainty-scope.md`).

## Errors

| Library error | Cell | Cause |
|---|---|---|
| `invalid_input` | `#NUM!` | An argument is not valid (for example `gamma` is 1 or less). |
| `out_of_range` | `#NUM!` | A value is outside the range of the data. |
| `no_solution` | `#NUM!` | The problem has no answer. |
| `no_convergence` | `#VALUE!` | The iteration did not settle. |
| `singular` | `#VALUE!` | The matrix has no single answer. |
| other | `#VALUE!` | Any other library error. |

Point at the error cell to read the message. It names the error, the argument and the reason.

## Number types

Excel uses double precision only (Rust `f64`). Every argument is a finite number. There is no single precision in Excel.

## Accuracy

The tests compare the library with independent calculations (mpmath at 40 digits, and numpy and scipy). The validation report records 1,258 rows for `f64` and 1,245 rows for `f32`. The largest error is 1.736 times the unit `u * scale` of the row for `f64`, and 2.562 times for `f32`. Both come from Mach inversion. The tests use synthetic species, not measured data for real substances. See the [validation report](https://github.com/ricemath/ricemath-combustion/blob/main/docs/validation-report.json).

## Release notes

Newest first. This page lists only what a user of this language can see.

- **Install:** `npm install @ricemath/combustion`. If the registry does not have this version, follow the build steps below from a checkout.
- **Rust 0.1.1 (2026-12-08)** and **Rust 0.1.0 (2026-12-07)** on crates.io hold the same core functions.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-combustion/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-combustion/issues).

## Technical notes
### Status

Install the add-in with `npm install @ricemath/combustion`. If the registry does not have this version, use the build and sideload steps in the Install section.
The Excel chain supplies the functions, generated metadata, shared runtime,
manifest, build, tests, and this guide. The native XLL chain follows this work.
Only double precision is exposed (`f64`); there is no Excel `f32` interface.
The caller supplies thermodynamic coefficients; no species database is included.

### How it works

`excel/src/functions.html` loads Office.js and the compiled `register.js` in a
shared runtime page. After `Office.onReady`, registration fetches the adjacent
`combustion.wasm`, loads it through `wasm/js/combustion.js`, calls `setEngine`,
installs the Office error factory, and associates every ID with its function.
The adapters flatten Excel ranges and call the double precision wasm wrapper.
Rust provides the numeric algorithms; the numbered wasm ABI and the JavaScript
wrapper are described in [wasm.md](wasm.md). The core uses `libm`, and the wasm
module has no imports.

`excel/tools/addin.mjs functions-json` generates
`excel/generated/functions.json` from the JSDoc in `excel/src/`. Do not edit
the JSON by hand. `functions-json --check` checks it without writing it.
The manifest declares namespace `COMBUSTION`, the shared runtime page, and the
metadata URL. The build compiles erasable TypeScript and copies the runtime,
metadata, manifest, wasm wrapper, and built wasm module with their relative
paths preserved. It reports a skip if the module has not been built.

### Lint and tests

Install host tools once as an owner step (outside the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The private add-in has no runtime npm dependency. The tool prefix defaults to
`~/.local/share/ricemath-js-tools` and can be set with `RICEMATH_JS_TOOLS`.
Use Node 22 with `--experimental-strip-types` for the erasable TypeScript tests
and example. The gate never runs `npm install`.

Run the project checks from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The Excel steps check generated metadata against JSDoc; run strict `tsc
--noEmit` for adapters and tests; check lint exception syntax and run ESLint
with typescript-eslint strict rules; run Prettier over `excel/`; check the
manifest; run every `excel/tests/*.test.ts` with `node:test` against the built
wasm module; and build the add-in into `target/excel/dist`. The final line of a
successful gate is `GATE GREEN`. Missing optional tools or the wasm target
produce explicit `SKIPPED:` messages. `@types/node` is needed to type-check tests.

Lint exceptions use only this syntax, with a named rule and a concrete reason:

```text
// eslint-disable-next-line <rule> -- <reason>
```

Fixture replay compares result bits and errors with the independent fixture
records through the existing wrapper tests. Dispatch tests cover range layout,
workspace, warm starts and error conversion; build tests cover metadata,
registration and runtime file layout. No Excel installation is needed.
`excel/tests/docs.test.ts` runs the example with `RICEMATH_COMBUSTION_WASM`,
compares its output with the block below, checks the embedded source byte for
byte, and verifies the sections and all generated IDs. Output mismatches name
the differing line. To run these document checks alone after building:

```sh
RICEMATH_COMBUSTION_WASM="$PWD/target/wasm/combustion.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

### Checked example

Run the checked example from the repository root, passing a built module:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/combustion.wasm
```

The five successful formulas exercise workspace sizing, flame pressure rise,
kinetics, ideal rocket flow, and normal shock inversion. Each scalar is printed
with 12 significant digits. The last two cells deliberately show `#NUM!` and
`#VALUE!`, followed by their hover messages. Array constants such as `{2}`
represent one-cell ranges. This is a Node rendering of the formulas and cells;
it loads the same adapters and engine used by Excel.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell value (12 significant digits) or error and hover message
=COMBUSTION.EQUILIBRIUM_WORK_LEN(2,3) | 18.0000000000
=COMBUSTION.EXPLOSION_PRESSURE_RATIO({2},300,{1},1200) | 2.00000000000
=COMBUSTION.ARRHENIUS_RATE(1E7,0,1000,1500) | 5134171.19033
=COMBUSTION.AREA_RATIO_FROM_MACH(1.4,2) | 1.68750000000
=COMBUSTION.MACH_FROM_SHOCK_PRESSURE_RATIO(1.4,4.5) | 2.00000000000
=COMBUSTION.AREA_RATIO_FROM_MACH(1,2) | #NUM!: invalid_input (gamma): must be finite and above the lower bound
=COMBUSTION.SOLVE_DENSE(1,{0},{1}) | #VALUE!: singular: the linear system is singular
```

Source ([excel/examples/example.ts](../excel/examples/example.ts)):

```ts
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/combustion.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

export async function example(path: string): Promise<string> {
  setEngine(await load(await readFile(path)));
  const rows: [string, () => number][] = [
    ["=COMBUSTION.EQUILIBRIUM_WORK_LEN(2,3)", (): number => functions.equilibrium_work_len(2, 3)],
    [
      "=COMBUSTION.EXPLOSION_PRESSURE_RATIO({2},300,{1},1200)",
      (): number => functions.explosion_pressure_ratio([[2]], 300, [[1]], 1200),
    ],
    [
      "=COMBUSTION.ARRHENIUS_RATE(1E7,0,1000,1500)",
      (): number => functions.arrhenius_rate(1e7, 0, 1000, 1500),
    ],
    [
      "=COMBUSTION.AREA_RATIO_FROM_MACH(1.4,2)",
      (): number => functions.area_ratio_from_mach(1.4, 2),
    ],
    [
      "=COMBUSTION.MACH_FROM_SHOCK_PRESSURE_RATIO(1.4,4.5)",
      (): number => functions.mach_from_shock_pressure_ratio(1.4, 4.5),
    ],
    ["=COMBUSTION.AREA_RATIO_FROM_MACH(1,2)", (): number => functions.area_ratio_from_mach(1, 2)],
    [
      "=COMBUSTION.SOLVE_DENSE(1,{0},{1})",
      (): number => {
        functions.solve_dense(1, [[0]], [[1]]);
        throw new Error("Expected singular matrix error");
      },
    ],
  ];
  return (
    "Formula | Cell value (12 significant digits) or error and hover message\n" +
    rows
      .map(([formula, evaluate]): string => {
        try {
          return `${formula} | ${evaluate().toPrecision(12)}`;
        } catch (error) {
          if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!):/.test(error.message)) throw error;
          return `${formula} | ${error.message}`;
        }
      })
      .join("\n") +
    "\n"
  );
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const path = process.argv[2];
  if (!path)
    throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <wasm>");
  process.stdout.write(await example(path));
}
```

The build and sideload steps in the Install section are owner steps.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
