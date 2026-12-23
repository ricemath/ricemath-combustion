# ricemath-combustion

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#vb)

## In plain words

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens.

You give it the data of each gas. It does the sums and gives you the answer.

**What you can do with it**

- Find how hot a flame gets in a burner with [`flame_temperature_hp`](#flame_temperature_hp). Use [`flame_temperature_uv`](#flame_temperature_uv) for a closed vessel.
- Find which gases are in the hot mixture with [`equilibrium_tp`](#equilibrium_tp). It tells you, for example, how much water is in the flame when hydrogen burns in oxygen at a set pressure.
- Find how much the pressure rises when a gas explodes in a closed vessel with [`explosion_pressure_ratio`](#explosion_pressure_ratio).
- Find how fast the gas leaves a rocket <abbr title="a shaped tube that speeds up a hot gas">nozzle</abbr> with [`exhaust_velocity`](#exhaust_velocity).
- Find how wide a nozzle must be to reach a given <abbr title="the speed of a flow divided by the speed of sound in that gas">Mach number</abbr> with [`area_ratio_from_mach`](#area_ratio_from_mach).
- Check if a fuel mixture has too much or too little fuel with [`equivalence_ratio`](#equivalence_ratio). The <abbr title="a number that says if a fuel mixture has more fuel than it needs (above 1) or less (below 1)">equivalence ratio</abbr> names the kind of mixture.
- Find the state behind a <abbr title="a flame that moves faster than sound and pushes a shock wave in front of it">detonation</abbr> with [`cj_detonation`](#cj_detonation).

**Who uses it**

- Rocket engineers use it to size a nozzle for a wanted exhaust speed.
- Burner and engine designers use it to learn the flame temperature of a fuel mixture.
- Safety engineers use it to find the pressure after a gas explosion in a closed vessel.
- Researchers and students use it to check a <abbr title="burning fuel to release heat">combustion</abbr> model against a trusted calculation.

**Main topics**

- Flame temperature: how hot a burning mixture gets. Read about the [adiabatic flame temperature](https://en.wikipedia.org/wiki/Adiabatic_flame_temperature).
- <abbr title="the final state of a mixture when its reactions have stopped changing it">Equilibrium</abbr> of gases: which gases are in the hot mixture. Read about [chemical equilibrium](https://en.wikipedia.org/wiki/Chemical_equilibrium).
- Rocket flow: how a nozzle speeds up the gas. Read about the [rocket engine nozzle](https://en.wikipedia.org/wiki/Rocket_engine_nozzle).
- Heat properties: how much heat a mixture holds and needs. Read about [<abbr title="the heat that you add to warm a gas by one degree">heat capacity</abbr>](https://en.wikipedia.org/wiki/Heat_capacity).
- Reaction speed: how fast a reaction runs. Read about the [Arrhenius equation](https://en.wikipedia.org/wiki/Arrhenius_equation).
- <abbr title="sudden jumps in pressure that travel through a gas">Shock waves</abbr>: how a sudden jump in pressure moves through a gas. Read about the [shock wave](https://en.wikipedia.org/wiki/Shock_wave).

**A short worked example**

Methane (CH4) burns with oxygen (O2). Each CH4 needs 2 <abbr title="a fixed, very large count of molecules">mol</abbr> of O2 to burn completely, so [`stoichiometric_ratio`](#stoichiometric_ratio) returns 2. Now give the mixture 4 mol of O2 for each mol of CH4. That is twice the oxygen it needs. [`equivalence_ratio`](#equivalence_ratio) returns 0.5, so the mixture has less fuel than it needs. The test `tests/overview_page.rs` runs this example against the library.

## Words to know

- **[Species](https://en.wikipedia.org/wiki/Chemical_species):** one kind of molecule in a mixture, for example water or carbon dioxide.
- **[Mole](https://en.wikipedia.org/wiki/Mole_(unit)):** a fixed, very large count of molecules. Chemists use it to state an amount.
- **[Enthalpy](https://en.wikipedia.org/wiki/Enthalpy):** the heat energy in a gas at constant pressure.
- **[Internal energy](https://en.wikipedia.org/wiki/Internal_energy):** the heat energy in a gas that is in a closed box of fixed size.
- **[Entropy](https://en.wikipedia.org/wiki/Entropy):** a measure of how spread out the energy of a gas is. It stays the same in an ideal, smooth expansion.
- **[Heat capacity](https://en.wikipedia.org/wiki/Heat_capacity):** the heat that you add to warm a gas by one degree.
- **[Gas constant](https://en.wikipedia.org/wiki/Gas_constant) (R):** a fixed number that links the energy, the temperature and the amount of a gas. Many results in this library are divided by it, so they have no heat units.
- **[Equilibrium](https://en.wikipedia.org/wiki/Chemical_equilibrium):** the final state of a mixture when its reactions have stopped changing it.
- **<abbr title="a flow in which the mixture keeps the same make-up while it cools">Frozen flow</abbr>:** a flow in which the mixture keeps the same make-up while it cools.
- **<abbr title="a flow in which the mixture changes its make-up all the time to stay in equilibrium">Shifting flow</abbr>:** a flow in which the mixture changes its make-up all the time to stay in equilibrium.
- **[Equivalence ratio](https://en.wikipedia.org/wiki/Equivalence_ratio):** a number that says if a fuel mixture has more fuel than it needs (above 1) or less (below 1).
- **[Mach number](https://en.wikipedia.org/wiki/Mach_number):** the speed of a flow divided by the speed of sound in that gas.
- **[Nozzle](https://en.wikipedia.org/wiki/Rocket_engine_nozzle):** a shaped tube that speeds up a hot gas.
- **<abbr title="the narrowest part of a nozzle">Throat</abbr>:** the narrowest part of a nozzle.
- **[Gamma](https://en.wikipedia.org/wiki/Heat_capacity_ratio):** the heat capacity of a gas at constant pressure divided by its heat capacity at constant volume.
- **<abbr title="a short formula with fixed numbers that gives the heat properties of a species at a given temperature">NASA polynomial</abbr>:** a short formula with fixed numbers that gives the heat properties of a species at a given temperature. The "7-term" and "9-term" forms differ in how many numbers they use.
- **<abbr title="a flame that moves faster than sound and pushes a shock wave in front of it">Detonation</abbr>:** a flame that moves faster than sound and pushes a shock wave in front of it.
- **<abbr title="one pressure divided by another pressure">Pressure ratio</abbr>:** a pressure divided by another pressure. It has no unit.

## Species data and setup

### equilibrium_condensed_work_len

**In plain words:** Tells you how much work memory to reserve for phase equilibrium.

**Inputs:** Element and species counts; the size expression must fit `usize`.
**Result:** Number of float values, not bytes. No error is returned.
**Example:** `equilibrium_condensed::equilibrium_condensed_work_len(2, 3)` returns 68.

### equilibrium_condensed_tp

**In plain words:** Finds the gas and solid or liquid amounts at a given temperature and pressure.

**Inputs:** A Rust `System`, number of gas species, temperature in K, positive pressure
ratio, options, output moles and work memory. Gas species come first; each remaining
species is a pure condensed phase. Temperature must be inside every species data range.
**Result:** Equilibrium temperature, gas mole total and iteration count; `n` receives mol amounts.
**Errors:** Invalid counts, pressure, options or slice sizes; temperature outside data;
singular constraints or failure to converge. See the Rust API for ordered checks.
**Example:** `equilibrium_condensed::equilibrium_condensed_tp(&system, gas_count, 1200.0,
1.0, &Options::default(), &mut n, &mut work)`.
Use the default options first, then change tolerance or iteration limit as needed.

### equilibrium_ions_work_len

**In plain words:** Tells you how much work memory to reserve for ion equilibrium.

**Inputs:** Element and species counts; the size expression must fit `usize`.
**Result:** Number of float values. No error is returned.
**Example:** `equilibrium_ions::equilibrium_ions_work_len(1, 3)` returns 54.

### equilibrium_ions_tp

**In plain words:** Finds charged gas amounts while keeping total charge zero.

**Inputs:** A Rust `System`, integer charges per species (positive for cations), electron
index, temperature in K, positive pressure ratio, options, output moles and work memory.
The electron is atomless with charge -1; all species data come from the caller.
**Result:** Gas total including electrons, temperature, iteration count and mol amounts in `n`.
**Errors:** Invalid charges or electron, invalid temperature, pressure, options or slices,
singular constraints or failure to converge. Temperature must fit all species data.
**Example:** `equilibrium_ions::equilibrium_ions_tp(&system, &[0.0, 1.0, -1.0], 2, 1500.0,
1.0, &Options::default(), &mut n, &mut work)`.
Start with default options; adjust tolerance or the iteration limit afterwards.

### Nasa7::new

**In plain words:** Builds the heat data of one species from the 7-term NASA numbers. You need it before you can use any mixture function with that species. The library holds no species data. You supply the numbers.

**Inputs:** `t_low`, `t_mid`, `t_high` in kelvin (K), with 0 < `t_low` < `t_mid` < `t_high`. `low` and `high` are two lists of 7 finite numbers, with no unit.

**Result:** A species object that you can use in all mixture, reaction, flame and equilibrium functions.

**It fails when:** a temperature is not finite or not in rising order, or a number is not finite.

**Method:** It stores the numbers for two temperature intervals; it does not check that the two intervals join smoothly.

### Nasa9::new

**In plain words:** Builds the heat data of one species from the 9-term NASA numbers. Use it when your data has 9 numbers for each temperature interval and not 7.

**Inputs:** `bounds`, a rising list of temperatures in K, all above 0. `coefficients`, one list of 9 finite numbers for each interval. You can use 1 to 3 intervals.

**Result:** A species object with the same use as the one from `Nasa7::new`.

**It fails when:** a bound is not finite, not above 0 or not rising, the number of intervals is not 1 to 3, or a number is not finite.

**Method:** It stores the intervals and picks the interval of the temperature when you ask for a value.

### System::new

**In plain words:** Groups the species, their atoms and the total amount of each atom. You need it for the equilibrium and rocket functions.

**Inputs:** `thermo`, the list of species, not empty. `formula`, the number of atoms of each element in each species, row by row for each element. `b`, the total moles of each element, not empty and not negative.

**Result:** A system object that the equilibrium functions read.

**It fails when:** a list is empty, a size does not match, or a number is not valid.

**Method:** It checks the sizes and the numbers and then keeps views of your lists.

### Options::validate

**In plain words:** Checks the settings of an iterative function before you run it. Use it to find a wrong setting early.

**Inputs:** `tol`, the step size at which the iteration stops. It has no unit and must be above 0 and below 1. `max_iter`, the most iterations allowed, at least 1 (the default is 200).

**Result:** Nothing when the settings are good.

**It fails when:** `tol` is not finite or not between 0 and 1, or `max_iter` is 0.

**Method:** It tests each setting against its limit.

## Mixture properties

### mixture_cp_r

**In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

**Inputs:** `thermo`, the species. `n`, the moles of each species (0 or more, total above 0). `t`, the temperature in K, above 0 and inside the range of each species.

**Result:** The heat capacity divided by R, in the unit of `n` (moles).

**It fails when:** `n` has the wrong length or a bad number, `t` is not valid, or `t` is outside the range of a species.

**Method:** It adds the heat capacity of each species, weighted by its moles.

### mixture_h_r

**In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species.

**Result:** The enthalpy divided by R, in mole kelvin.

**It fails when:** `n` is not valid, `t` is not valid, or `t` is outside a species range.

**Method:** It adds the enthalpy of each species, weighted by its moles.

### mixture_s_r

**In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K. `p_ratio`, the pressure divided by the pressure of the species data, above 0, no unit.

**Result:** The entropy divided by R, with the term for the mixing of the species.

**It fails when:** `n`, `t` or `p_ratio` is not valid, or `t` is outside a species range.

**Method:** It adds the entropy of each species, the mixing term and the pressure term.

### temperature_from_enthalpy

**In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `h_r`, the enthalpy divided by R in mole kelvin. It must lie between the values at the two ends of the common temperature range.

**Result:** The temperature in K.

**It fails when:** `n` or `h_r` is not valid, the species ranges do not overlap, `h_r` is outside the range, or the search does not finish in 200 steps.

**Method:** It searches the temperature range with a bracketing root search.

### temperature_from_entropy

**In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

**Inputs:** `thermo`, the species. `n`, the moles. `s_r`, the entropy divided by R. `p_ratio`, the new pressure divided by the data pressure, above 0, no unit.

**Result:** The temperature in K.

**It fails when:** an input is not valid, the species ranges do not overlap, `s_r` is outside the range, or the search does not finish in 200 steps.

**Method:** It searches the temperature range with a bracketing root search.

## Reactions and mixing ratios

### element_totals

**In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

**Inputs:** `formula`, the atoms of each element in each species (one row for each element, one column for each species). `n`, the moles of each species (0 or more). `b`, the output list for the totals.

**Result:** The moles of atoms of each element, written into `b`.

**It fails when:** `b` is empty, `n` has a bad number or the wrong size for `formula`, or a formula number is not finite.

**Method:** It multiplies the formula matrix by the moles.

### stoichiometric_ratio

**In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

**Inputs:** `valence`, the signed charge number of each element. `fuel` and `oxidizer`, the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass).

**Result:** The units of oxidizer for each unit of fuel.

**It fails when:** the lists differ in length, a number is not finite, or the fuel and oxidizer sums have the wrong sign.

**Method:** It divides the valence sum of the fuel by the valence sum of the oxidizer.

### equivalence_ratio

**In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

**Inputs:** `valence`, `fuel` and `oxidizer` as for `stoichiometric_ratio`. `ratio`, the units of oxidizer for each unit of fuel in your mixture, above 0.

**Result:** The equivalence ratio, with no unit.

**It fails when:** the lists differ in length, a number is not finite, the fuel and oxidizer sums have the wrong sign, or `ratio` is not above 0.

**Method:** It divides the stoichiometric ratio by your ratio.

### reaction_h_r

**In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

**Inputs:** `thermo`, the species. `nu`, the coefficient of each species (negative for reactants, positive for products). `t`, the temperature in K, inside the range of every species.

**Result:** The reaction enthalpy divided by R, in K.

**It fails when:** `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range.

**Method:** It adds the enthalpy of each species, weighted by its coefficient.

### reaction_ln_kp

**In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

**Inputs:** `thermo`, the species. `nu`, the coefficient of each species (negative for reactants). `t`, the temperature in K, inside the range of every species.

**Result:** The natural logarithm of the equilibrium constant, with no unit.

**It fails when:** `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range.

**Method:** It adds the free energy of each species, weighted by its coefficient, and changes the sign.

## Flames and closed vessels

### mixture_u_r

**In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species.

**Result:** The internal energy divided by R, in mole kelvin.

**It fails when:** `n` or `t` is not valid, or `t` is outside a species range.

**Method:** It takes the enthalpy and subtracts the moles times the temperature.

### flame_temperature_hp

**In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles of each species (0 or more, totals above 0). `t_reactants`, the start temperature in K, inside the common range.

**Result:** The flame temperature in K.

**It fails when:** an input is not valid, the species ranges do not overlap, the heat target is not reached in the range, or the search does not finish.

**Method:** It finds the temperature at which the products hold the heat energy of the reactants.

### flame_temperature_uv

**In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles. `t_reactants`, the start temperature in K, inside the common range.

**Result:** The flame temperature in K.

**It fails when:** an input is not valid, the species ranges do not overlap, the energy target is not reached in the range, or the search does not finish.

**Method:** It finds the temperature at which the products hold the internal energy of the reactants.

### explosion_pressure_ratio

**In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

**Inputs:** `reactants` and `products`, the moles (equal lengths, totals above 0). `t_reactants` and `t_products`, the temperatures in K, above 0.

**Result:** The final pressure divided by the start pressure, with no unit.

**It fails when:** a list or a temperature is not valid, or the lists differ in length.

**Method:** It uses the ideal gas law for the total moles and the temperatures.

### flame_temperature_hp_loss

**In plain words:** Tells you how hot a flame gets at constant pressure when some heat leaves the flame.

**Inputs:** As `flame_temperature_hp`, plus `heat_loss_r`, the heat removed divided by R in mole kelvin. A negative number adds heat.

**Result:** The flame temperature in K.

**It fails when:** an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps.

**Method:** It finds the temperature at which the products hold the heat of the reactants minus the loss.

### preheat_temperature_hp

**In plain words:** Tells you how warm you must heat the reactants to reach a flame temperature that you want.

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles. `t_flame`, the wanted flame temperature in K, inside every species range.

**Result:** The start temperature of the reactants in K.

**It fails when:** an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps.

**Method:** It computes the heat of the products and searches for the reactant temperature with that heat.

### cj_detonation

**In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

**Inputs:** `gamma`, above 1, no unit. `q_rt`, the heat released divided by R times the start temperature, 0 or more, no unit.

**Result:** Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave.

**It fails when:** `gamma` or `q_rt` is not valid, or the result is not finite.

**Method:** It uses the closed-form Chapman-Jouguet relations for a gas with one constant gamma.

## Equilibrium
Go also provides combined Newton TP/HP/SP, condensed TP, ion TP, equilibrium derivatives and sound speed, with four workspace helpers. See the calls, units, errors and checked outputs in [the Go page](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md#additional-equilibrium-functions).

### equilibrium_work_len

**In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

**Inputs:** `elements`, the number of elements. `species`, the number of species.

**Result:** The length that the `work` list must have.

**It fails when:** it does not fail.

**Method:** It computes the size of the matrix and the vectors that the solver uses.

### equilibrium_tp

**In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

**Inputs:** `system`, the species and the atom totals. `t`, the temperature in K, inside every species range. `p_ratio`, the pressure divided by the data pressure, above 0. `options`, the iteration settings. `n`, the list that receives the moles of each species. `work`, the work list.

**Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`.

**It fails when:** an input or a list size is not valid, the temperature ranges do not overlap, the iteration does not settle in the limit, or the matrix cannot be solved.

**Method:** It minimizes the free energy of the gas with Newton steps, and keeps the atom totals fixed.

### equilibrium_hp

**In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

**Inputs:** `system`. `h_r`, the enthalpy divided by R in mole kelvin. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** The temperature, the total moles and the iterations. The moles are in `n`.

**It fails when:** an input is not valid, `h_r` is outside the range of the data, or the inner solve fails.

**Method:** It searches the temperature at which the equilibrium mixture holds the given enthalpy.

### equilibrium_sp

**In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

**Inputs:** `system`. `s_r`, the entropy divided by R. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** The temperature, the total moles and the iterations. The moles are in `n`.

**It fails when:** an input is not valid, `s_r` is outside the range of the data, or the inner solve fails.

**Method:** It searches the temperature at which the equilibrium mixture has the given entropy.

### solve_dense

**In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

**Inputs:** `n`, the number of equations, at least 1. `a`, the `n` by `n` numbers, row by row. `b`, the `n` right-hand numbers.

**Result:** Nothing. The answer replaces `b`.

**It fails when:** a size is wrong, a number is not finite, or the matrix is singular (has no single answer).

**Method:** Gaussian elimination with partial pivoting.

## Rockets with constant gamma

### characteristic_velocity

**In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

**Inputs:** `gamma`, above 1. `r_specific`, the gas constant for one kilogram, in J/(kg K), above 0. `t_c`, the chamber temperature in K, above 0.

**Result:** The characteristic velocity in m/s.

**It fails when:** an input is not finite or not in its range.

**Method:** It uses the closed-form relation for a gas with constant gamma.

### thrust_coefficient

**In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

**Inputs:** `gamma`, above 1. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. `ambient_pc`, the outside pressure divided by the chamber pressure, 0 or more. `area_ratio`, the exit area divided by the throat area, at least 1.

**Result:** The thrust coefficient, with no unit.

**It fails when:** an input is not finite or not in its range.

**Method:** It uses the closed-form relation, with a term for the outside pressure.

### exhaust_velocity

**In plain words:** Tells you how fast the gas leaves the nozzle.

**Inputs:** `gamma`, above 1. `r_specific` in J/(kg K), above 0. `t_c` in K, above 0. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1.

**Result:** The exit speed in m/s.

**It fails when:** an input is not finite or not in its range.

**Method:** It uses the closed-form relation for an ideal, smooth expansion.

### area_ratio_from_mach

**In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local area divided by the throat area.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

**Method:** It uses the closed-form area-Mach relation.

### pressure_ratio_from_mach

**In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local pressure divided by the chamber pressure.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

**Method:** It uses the closed-form smooth-flow pressure relation.

### mach_from_area_ratio

**In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

**Inputs:** `gamma`, above 1. `area_ratio`, at least 1. `supersonic`, true for the faster answer and false for the slower one.

**Result:** The Mach number. At area ratio 1 it is 1.

**It fails when:** an input is not valid, the search has no answer in its range, or the search does not finish.

**Method:** It solves the area-Mach relation for the branch that you choose.

### normal_shock

**In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

**Inputs:** `gamma`, above 1. `mach`, the Mach number in front of the shock, at least 1.

**Result:** Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

**Method:** It uses the closed-form shock relations.

### mach_from_shock_pressure_ratio

**In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

**Inputs:** `gamma`, above 1. `p2_p1`, the pressure behind the shock divided by the pressure in front, at least 1.

**Result:** The Mach number in front of the shock.

**It fails when:** `gamma` or `p2_p1` is not finite or not in its range.

**Method:** It inverts the closed-form shock relation.

## Rockets with changing heat capacity

### frozen_gamma

**In plain words:** Tells you the gamma of a mixture at one temperature when its make-up stays fixed.

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside every species range.

**Result:** Gamma, with no unit.

**It fails when:** `n` or `t` is not valid, or `t` is outside a species range.

**Method:** It divides the heat capacity by the heat capacity minus the total moles.

### frozen_sound_speed

**In plain words:** Tells you how fast sound moves in a mixture whose make-up stays fixed.

**Inputs:** `thermo`, the species. `n`, the moles. `molar_mass`, the mass of one mole of each species in kg/mol, above 0. `t`, the temperature in K.

**Result:** The speed of sound in m/s.

**It fails when:** `n`, `molar_mass` or `t` is not valid, or `t` is outside a species range.

**Method:** It uses gamma, the gas constant, the temperature and the mean molar mass.

### rocket_frozen

**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.

**Inputs:** `thermo`, the species. `n`, the moles in the chamber. `molar_mass` in kg/mol. `t_c`, the chamber temperature in K. `pc_pe`, the chamber pressure divided by the exit pressure, above 1.

**Result:** A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s).

**It fails when:** an input is not valid, a temperature is outside a species range, or an inner search fails.

**Method:** It follows a smooth expansion with the heat capacity that changes with temperature, and finds the throat where the mass flow peaks.

### rocket_shifting

**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.

**Inputs:** `system`. `molar_mass` in kg/mol. `h_r`, the reactant enthalpy divided by R in mole kelvin. `pc_ratio`, the chamber pressure divided by the data pressure. `pc_pe`, the chamber pressure divided by the exit pressure, above 1. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** A rocket result, as for `rocket_frozen`. The exit moles are in `n`.

**It fails when:** an input is not valid, an equilibrium solve fails, or the throat search fails.

**Method:** It solves the chamber equilibrium and then solves equilibrium at the same entropy at each point of the expansion.

## More functions in the reaction module

### reaction_s_r

**In plain words:** Tells you how much the disorder of the energy changes in a reaction.

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K.

**Result:** The reaction entropy divided by R.

**It fails when:** `nu` or `t` is not valid, or `t` is outside a species range.

**Method:** It adds the entropy of each species, weighted by its coefficient.

### reaction_cp_r

**In plain words:** Tells you how the heat of a reaction changes when the temperature rises.

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K.

**Result:** The reaction heat capacity divided by R.

**It fails when:** `nu` or `t` is not valid, or `t` is outside a species range.

**Method:** It adds the heat capacity of each species, weighted by its coefficient.

### reaction_ln_kc

**In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K. `p_ref`, the reference pressure in Pa, above 0.

**Result:** The natural logarithm of the concentration equilibrium constant.

**It fails when:** `nu`, `p_ref` or `t` is not valid, or `t` is outside a species range.

**Method:** It takes the logarithm of the pressure constant and adds a term for the change in moles.

### arrhenius_rate

**In plain words:** Tells you how fast a reaction goes at a given temperature.

**Inputs:** `a`, the rate factor, above 0. `b`, the temperature exponent. `ea_r`, the activation energy divided by R in K. `t`, the temperature in K, above 0.

**Result:** The rate constant, in logarithmic form.

**It fails when:** an input is not valid or the result is not finite.

**Method:** It uses the Arrhenius formula in logarithmic form.

### reverse_rate_constant

**In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

**Inputs:** `kf`, the forward rate constant, 0 or more. `ln_kc`, the natural logarithm of the concentration equilibrium constant.

**Result:** The reverse rate constant.

**It fails when:** an input is not valid or the result is not finite.

**Method:** It divides the forward rate constant by the equilibrium constant.

### rate_of_progress

**In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

**Inputs:** `kf` and `kr`, the forward and reverse rate constants. `conc`, the concentrations (0 or more). `nu`, the signed coefficients, one for each concentration.

**Result:** The net rate.

**It fails when:** an input is not valid, the lists differ in length, or the result is not finite.

**Method:** It uses the law of mass action for the forward and the reverse step.

### reflected_shock

**In plain words:** Find the shock that returns from a closed wall. The gas starts and ends at rest at the wall.

### rocket_finite_area

**In plain words:** Find the gas states and nozzle performance when the combustion chamber has a finite area.

### rocket_finite_area_with_options

**In plain words:** Find the finite-area chamber and nozzle result with your chosen solve limits.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Extended gas equilibrium

### equilibrium_newton_work_len

**In plain words:** Count Newton work values.

**Inputs:** Element and species counts.

**Result and example:** A count of float values; (1, 1) gives 14.

**Errors:** Invalid inputs, temperature outside species data, singular constraints or nonconvergence. Work-count functions only check that the count expression fits.

### equilibrium_derivatives_work_len

**In plain words:** Count derivative work values.

**Inputs:** Element and species counts.

**Result and example:** A count of float values; (1, 1) gives 14.

**Errors:** Invalid inputs, temperature outside species data, singular constraints or nonconvergence. Work-count functions only check that the count expression fits.

### equilibrium_newton_tp

**In plain words:** Solve at fixed temperature and pressure.

**Inputs:** A system, temperature in K, positive reference-pressure ratio, options, output moles and workspace.

**Result and example:** Equilibrium temperature, mole total and iterations. A one-mole gas with cp/R = 3.5 at 1500 K gives t = 1500 K.

**Errors:** Invalid inputs, temperature outside species data, singular constraints or nonconvergence. Work-count functions only check that the count expression fits.

### equilibrium_newton_hp

**In plain words:** Solve at fixed enthalpy and pressure.

**Inputs:** A system, enthalpy/R in mol K, positive reference-pressure ratio, starting temperature in K, options, output moles and workspace.

**Result and example:** Equilibrium state. For one mole with constant cp/R = h/(R T) = 3.5, h/R = 5250 mol K gives t = 1500 K.

**Errors:** Invalid inputs, temperature outside species data, singular constraints or nonconvergence. Work-count functions only check that the count expression fits.

### equilibrium_newton_sp

**In plain words:** Solve at fixed entropy and pressure.

**Inputs:** A system, entropy/R in mol, positive reference-pressure ratio, starting temperature in K, options, output moles and workspace.

**Result and example:** Equilibrium state. For one mole with s/R = 3.5 ln(T) at pressure ratio 1, s/R = 3.5 ln(1500) gives t = 1500 K.

**Errors:** Invalid inputs, temperature outside species data, singular constraints or nonconvergence. Work-count functions only check that the count expression fits.

### equilibrium_derivatives

**In plain words:** Find heat capacity and sound gamma at equilibrium.

**Inputs:** A system, temperature in K, positive reference-pressure ratio, options, output moles and workspace.

**Result and example:** Equilibrium, cp_r and cv_r in mol, log-volume derivatives, gamma and gamma_s without units. One mole of fixed gas with cp/R = 3.5 gives cv/R = 2.5 and gamma_s = 1.4.

**Errors:** Invalid inputs, temperature outside species data, singular constraints or nonconvergence. Work-count functions only check that the count expression fits.

### equilibrium_sound_speed

**In plain words:** Find sound speed at equilibrium.

**Inputs:** A system, temperature in K, positive reference-pressure ratio, species masses in kg/mol, options, output moles and derivative workspace.

**Result and example:** Sound speed in m/s. The one-mole gas with cp/R = 3.5, mass .028 kg/mol and T = 1500 K gives 789.6738 m/s.

**Errors:** Invalid inputs, temperature outside species data, singular constraints or nonconvergence. Work-count functions only check that the count expression fits.
