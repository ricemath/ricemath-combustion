# ricemath-combustion

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-combustion/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-combustion/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-combustion/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-combustion/blob/main/vb/README.md)

## In plain words

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens.

You give it the data of each gas. It does the sums and gives you the answer.

Each API name `name` takes `f64`; `name_f32` takes `f32` and rounds once; `name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. A ratio result is exact when its formula uses integer arithmetic and its intermediate values fit. A 64-bit integer that `f64` cannot hold is an error. The full list is in `docs/number-forms.tsv`. For example, `exhaust_velocity(1.5_f64, 288.0, 3000.0, 0.125)` returns about `1609.97`; its `_f32` form returns an `f32`, `_u` accepts measured inputs, and `_ratio((3, 2), 288, 3000, (1, 8))` returns about `1609.97`.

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
- <abbr title="how quickly reactants turn into products">Reaction speed</abbr>: how fast a reaction runs. Read about the [<abbr title="a formula relating a reaction rate coefficient to temperature and activation energy">Arrhenius equation</abbr>](https://en.wikipedia.org/wiki/Arrhenius_equation).
- <abbr title="sudden jumps in pressure that travel through a gas">Shock waves</abbr>: how a sudden jump in pressure moves through a gas. Read about the [shock wave](https://en.wikipedia.org/wiki/Shock_wave).

**A short worked example**

Methane (CH4) burns with <abbr title="the gaseous element used here as the oxidizer, which supplies oxygen for burning">oxygen</abbr> (O2). Each CH4 needs 2 <abbr title="a fixed, very large count of molecules">mol</abbr> of O2 to burn completely, so [`stoichiometric_ratio`](#stoichiometric_ratio) returns 2. Now give the mixture 4 mol of O2 for each mol of CH4. That is twice the oxygen it needs. [`equivalence_ratio`](#equivalence_ratio) returns 0.5, so the mixture has less fuel than it needs. The test `tests/overview_page.rs` runs this example against the library.

## Words to know

- **[Species](https://en.wikipedia.org/wiki/Chemical_species):** one kind of molecule in a mixture, for example water or carbon dioxide.
- **[Mole](https://en.wikipedia.org/wiki/Mole_(unit)):** a fixed, very large count of molecules. Chemists use it to state an amount.
- **[Enthalpy](https://en.wikipedia.org/wiki/Enthalpy):** the heat energy in a gas at constant pressure.
- **[Internal energy](https://en.wikipedia.org/wiki/Internal_energy):** the heat energy in a gas that is in a closed box of fixed size.
- **[Entropy](https://en.wikipedia.org/wiki/Entropy):** a measure of how spread out the energy of a gas is. It stays the same in an ideal, smooth expansion.
- **[Heat capacity](https://en.wikipedia.org/wiki/Heat_capacity):** the heat that you add to warm a gas by one degree.
- **[Gas constant](https://en.wikipedia.org/wiki/Gas_constant) (R):** a fixed number that links the energy, the temperature and the amount of a gas. Many results in this library are divided by it, so they have no heat units.
- **[Equilibrium](https://en.wikipedia.org/wiki/Chemical_equilibrium):** the final state of a mixture when its reactions have stopped changing it.
- **<abbr title="a flow in which the mixture keeps the same make-up while it cools">Frozen flow</abbr>:** a flow in which the mixture keeps the same make-up while it cools. Compare [chemical equilibrium](https://en.wikipedia.org/wiki/Chemical_equilibrium).
- **<abbr title="a flow in which the mixture changes its make-up all the time to stay in equilibrium">Shifting flow</abbr>:** a flow in which the mixture changes its make-up all the time to stay in equilibrium. See [chemical equilibrium](https://en.wikipedia.org/wiki/Chemical_equilibrium).
- **[Equivalence ratio](https://en.wikipedia.org/wiki/Equivalence_ratio):** a number that says if a fuel mixture has more fuel than it needs (above 1) or less (below 1).
- **[Mach number](https://en.wikipedia.org/wiki/Mach_number):** the speed of a flow divided by the speed of sound in that gas.
- **[Nozzle](https://en.wikipedia.org/wiki/Rocket_engine_nozzle):** a shaped tube that speeds up a hot gas.
- **<abbr title="the narrowest part of a nozzle">Throat</abbr>:** the narrowest part of a nozzle. See the [rocket nozzle](https://en.wikipedia.org/wiki/Rocket_engine_nozzle).
- **[Gamma](https://en.wikipedia.org/wiki/Heat_capacity_ratio):** the heat capacity of a gas at constant pressure divided by its heat capacity at constant volume.
- **<abbr title="a short formula with fixed numbers that gives the heat properties of a species at a given temperature">NASA polynomial</abbr>:** a short formula with fixed numbers that gives the heat properties of a species at a given temperature. The "7-term" and "9-term" forms differ in how many numbers they use.
- **<abbr title="a flame that moves faster than sound and pushes a shock wave in front of it">Detonation</abbr>:** a flame that moves faster than sound and pushes a shock wave in front of it. Read about [detonation](https://en.wikipedia.org/wiki/Detonation).
- **<abbr title="one pressure divided by another pressure">Pressure ratio</abbr>:** a pressure divided by another pressure. It has no unit. See [pressure](https://en.wikipedia.org/wiki/Pressure).

- **[Gibbs energy](https://en.wikipedia.org/wiki/Gibbs_free_energy):** the energy measure minimized when a reacting mixture settles at fixed temperature and pressure.
- **[Newton method](https://en.wikipedia.org/wiki/Newton%27s_method):** repeated small corrections from [linear equations](https://en.wikipedia.org/wiki/Linear_equation) that bring a trial answer closer to satisfying the original equations. Gordon–McBride is the gas-equilibrium [iteration](https://en.wikipedia.org/wiki/Iterative_method) used here.
- **[Illinois method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm):** a [root search](https://en.wikipedia.org/wiki/Root-finding_algorithms) that keeps two bounds around an answer and adjusts a straight-line estimate to avoid getting stuck at one end.
- **[Golden-section search](https://en.wikipedia.org/wiki/Golden-section_search):** a search that repeatedly shortens an interval to locate a peak or a minimum.
- **[Mass action](https://en.wikipedia.org/wiki/Law_of_mass_action):** a rule that multiplies reaction [rate coefficients](https://en.wikipedia.org/wiki/Reaction_rate_constant) by powers of reactant or product [concentrations](https://en.wikipedia.org/wiki/Amount_concentration).
- **[Concentration](https://en.wikipedia.org/wiki/Amount_concentration):** the amount of a species per volume. Rate coefficients must use matching concentration units.
- **[Derivative](https://en.wikipedia.org/wiki/Derivative):** how fast one quantity changes when another changes by a small amount. [Implicit differentiation](https://en.wikipedia.org/wiki/Implicit_function#Implicit_differentiation) finds that change from equations rather than an explicit formula.
- **[Condensed phase](https://en.wikipedia.org/wiki/Phase_(matter)):** a solid or liquid treated here as a pure substance with negligible volume; its activity, or effective concentration in equilibrium equations, is one.
- **[Ion](https://en.wikipedia.org/wiki/Ion):** a particle with electric charge. A cation is positive; an [electron](https://en.wikipedia.org/wiki/Electron) has negative [elementary charge](https://en.wikipedia.org/wiki/Elementary_charge) and no atoms.
- **[Stagnation](https://en.wikipedia.org/wiki/Stagnation_pressure):** the state obtained by ideally slowing a flow to rest. A fictitious stagnation state is an equivalent reference used to calculate the finite-area nozzle flow.
- **[Logarithm](https://en.wikipedia.org/wiki/Natural_logarithm):** the inverse of an exponential. Here `ln` is the natural logarithm; a returned logarithm must be exponentiated before it is used as an ordinary value.
- **[Matrix](https://en.wikipedia.org/wiki/Matrix_(mathematics)):** a rectangular table of numbers. A vector is a single list; a singular square matrix has no unique solution for the associated linear equations.
- **[Valence](https://en.wikipedia.org/wiki/Valence_(chemistry)):** an element's signed combining capacity used here to balance fuel and oxidizer demand.
- **[Isentropic](https://en.wikipedia.org/wiki/Isentropic_process):** at unchanged entropy, as in the ideal smooth nozzle expansions considered here.
- **[Characteristic velocity](https://en.wikipedia.org/wiki/Characteristic_velocity):** chamber pressure times throat area divided by mass flow, in m/s; written `cstar` or c*.
- **[Thrust coefficient](https://en.wikipedia.org/wiki/Thrust_coefficient):** thrust divided by chamber pressure times throat area; written `cf` or Cf.
- **[Specific impulse](https://en.wikipedia.org/wiki/Specific_impulse):** thrust per propellant weight flow when expressed in seconds, or per mass flow when expressed as a velocity. This library reports vacuum specific impulse as a velocity in m/s.
- **[Activation energy](https://en.wikipedia.org/wiki/Activation_energy):** the energy barrier represented by the temperature-dependent exponential in a reaction-rate model.
- **[Coefficient](https://en.wikipedia.org/wiki/Coefficient):** a supplied number multiplying a term. Reaction coefficients, often written `nu`, are negative for reactants and positive for products; species polynomial coefficients describe temperature dependence.
- **[Polynomial](https://en.wikipedia.org/wiki/Polynomial):** a sum of powers of temperature times coefficients. [Horner's method](https://en.wikipedia.org/wiki/Horner%27s_method) evaluates it by nested multiplication, and extrapolation means using it outside its supplied data range.
- **[Molar mass](https://en.wikipedia.org/wiki/Molar_mass):** mass per mole, supplied here in kg/mol. The specific gas constant is R divided by mean molar mass, in J/(kg K).
- **[Mole fraction](https://en.wikipedia.org/wiki/Mole_fraction):** a species' moles divided by the total moles. The [entropy of mixing](https://en.wikipedia.org/wiki/Entropy_of_mixing) accounts for distributing different species through the same gas.
- **[Equilibrium constant](https://en.wikipedia.org/wiki/Equilibrium_constant):** the product-to-reactant balance of pressure or concentration powers at equilibrium, referenced to the chosen standard state.
- **[Density](https://en.wikipedia.org/wiki/Density):** mass per volume. Mass flux is mass passing through unit area per unit time.
- **[Momentum](https://en.wikipedia.org/wiki/Momentum):** mass times velocity; balancing its flow with pressure forces determines shock jumps and finite-area combustor states.
- **[Rankine–Hugoniot conditions](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions):** mass, momentum and energy balances across a thin moving shock front.
- **[Chapman–Jouguet condition](https://en.wikipedia.org/wiki/Chapman%E2%80%93Jouguet_condition):** the burnt gas moves at its local sound speed relative to a detonation front.
- **[Detailed balance](https://en.wikipedia.org/wiki/Detailed_balance):** forward and reverse reaction progress cancel at equilibrium; this relates their rate coefficients to the equilibrium constant.
- **[Gaussian elimination](https://en.wikipedia.org/wiki/Gaussian_elimination):** removing unknowns from linear equations one at a time. Partial pivoting exchanges rows to use the largest available leading coefficient, or pivot.
- **[Machine epsilon](https://en.wikipedia.org/wiki/Machine_epsilon):** the spacing above one in the selected float type; `EPSILON` is the code's constant. A tolerance controls a stopping test, not a guaranteed number of accurate digits.
- **[Bracket](https://en.wikipedia.org/wiki/Root-finding_algorithms#Bracketing_methods):** an interval whose endpoints put a continuous equation on opposite sides of its target. A root is a value that makes the equation zero; a residual is its remaining mismatch.
- **[Iteration](https://en.wikipedia.org/wiki/Iterative_method):** one repeated update toward a solution. A warm start reuses previously calculated positive species amounts as the next initial guess.
- **[Ideal gas](https://en.wikipedia.org/wiki/Ideal_gas):** a model with pressure times volume equal to total moles times R times temperature, without molecular interaction corrections.
- **[Arrhenius equation](https://en.wikipedia.org/wiki/Arrhenius_equation):** a reaction-rate model combining a supplied scale, a temperature power and an activation-energy exponential.
- **[Kirchhoff's relation](https://en.wikipedia.org/wiki/Standard_enthalpy_of_reaction#Kirchhoff%27s_law_of_thermochemistry):** reaction heat capacity gives the temperature derivative of reaction enthalpy.
- **[Kelvin](https://en.wikipedia.org/wiki/Kelvin) (K):** the absolute temperature unit. Pa is the pascal, or pressure in newtons per square metre; J is the joule, the energy unit.

- **[Oxidizer](https://en.wikipedia.org/wiki/Oxidizing_agent):** the part of the starting mixture that accepts electrons in the reaction; oxygen is the familiar example used above.
- **[Reactant](https://en.wikipedia.org/wiki/Reactant):** a starting substance. A product is a substance made by the reaction.
- **[Rate coefficient](https://en.wikipedia.org/wiki/Reaction_rate_constant):** the temperature-dependent multiplier in a reaction speed formula, also called a rate constant. Its units depend on the concentration powers, or reaction order.
- **[Standard state](https://en.wikipedia.org/wiki/Standard_state):** the reference conditions used to define species properties and equilibrium constants. A pressure ratio compares a pressure with that reference unless it explicitly names the chamber or exit.
- **[Supersonic](https://en.wikipedia.org/wiki/Supersonic_speed):** faster than the local speed of sound. Subsonic means slower than sound, and sonic means equal to sound.
- **[Floating-point number](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a finite-precision number. Rust `f32` and `f64` use 32 and 64 bits; `usize` is the platform's unsigned integer type for counts. A finite number excludes infinity and the invalid arithmetic value NaN.
- **<abbr title="temporary caller-owned storage used during a calculation">Workspace</abbr>:** the `work` list of float values that a solver may overwrite. Its length counts values, not bytes.
- **[Conservation law](https://en.wikipedia.org/wiki/Conservation_law):** a balance that preserves a quantity, such as atoms or total charge, while species amounts change.

The English Wikipedia links are reading aids, not sources for the implementation or new method citations. The existing method citations remain in the library specifications.

## How the parts fit together

- **Prepare species and conservation data.** Start with [Nasa7::new](#nasa7new) or [Nasa9::new](#nasa9new) using your coefficients. Use [element_totals](#element_totals) to turn starting species amounts into `b`, then [System::new](#systemnew) to group the species, atom table and totals. [stoichiometric_ratio](#stoichiometric_ratio) and [equivalence_ratio](#equivalence_ratio) help choose amounts before that setup.
- **Measure a mixture or invert a known property.** [mixture_cp_r](#mixture_cp_r), [mixture_h_r](#mixture_h_r), [mixture_s_r](#mixture_s_r) and [mixture_u_r](#mixture_u_r) keep amounts fixed. Feed `h_r` to [temperature_from_enthalpy](#temperature_from_enthalpy), or `s_r` and a new pressure to [temperature_from_entropy](#temperature_from_entropy), to find temperature for those same amounts.
- **Choose a flame or an equilibrium calculation.** With known products, use [flame_temperature_hp](#flame_temperature_hp) for constant pressure, [flame_temperature_hp_loss](#flame_temperature_hp_loss) for heat transfer, or [flame_temperature_uv](#flame_temperature_uv) followed by [explosion_pressure_ratio](#explosion_pressure_ratio) for a closed vessel. To let reactions choose the amounts, use [equilibrium_tp](#equilibrium_tp) at fixed temperature, [equilibrium_hp](#equilibrium_hp) with reactant heat from [mixture_h_r](#mixture_h_r), or [equilibrium_sp](#equilibrium_sp) with entropy from [mixture_s_r](#mixture_s_r).
- **Pick the equilibrium solver and memory.** [equilibrium_work_len](#equilibrium_work_len) sizes the nested gas solvers; the combined [equilibrium_newton_hp](#equilibrium_newton_hp) and [equilibrium_newton_sp](#equilibrium_newton_sp) are alternatives with a starting temperature and [their own work count](#equilibrium_newton_work_len). [equilibrium_condensed_tp](#equilibrium_condensed_tp) adds pure solids or liquids, while [equilibrium_ions_tp](#equilibrium_ions_tp) adds charge conservation; each uses its matching workspace helper. [Options::validate](#optionsvalidate) checks settings and [solve_dense](#solve_dense) supports the linear solves internally.
- **Expand a chamber gas.** An equilibrium call's temperature and output amounts can supply [rocket_frozen](#rocket_frozen), which then keeps those amounts fixed. [rocket_shifting](#rocket_shifting) instead takes reactant `h_r` and a system, and recalculates equilibrium downstream. [rocket_finite_area](#rocket_finite_area) also includes flow through a finite-area combustor. All return nozzle states and performance; their species masses must match the species order.
- **Use simpler nozzle formulas when gamma is fixed.** [frozen_gamma](#frozen_gamma) gives a local mixture value, which is not automatically constant throughout a nozzle. For a chosen constant gamma, follow [mach_from_area_ratio](#mach_from_area_ratio) with [pressure_ratio_from_mach](#pressure_ratio_from_mach); supply the pressure ratio to [exhaust_velocity](#exhaust_velocity) or [thrust_coefficient](#thrust_coefficient). [characteristic_velocity](#characteristic_velocity) supplies the chamber factor. [frozen_sound_speed](#frozen_sound_speed) and [equilibrium_sound_speed](#equilibrium_sound_speed) use different assumptions about reacting disturbances.
- **Calculate reaction speed separately.** Use [arrhenius_rate](#arrhenius_rate) for the forward coefficient and [reaction_ln_kc](#reaction_ln_kc) with [reverse_rate_constant](#reverse_rate_constant) for its reverse. Feed both coefficients and concentrations to [rate_of_progress](#rate_of_progress). These instantaneous rates do not integrate amounts through time; the equilibrium calls solve the settled balance instead.
- **Choose a wave model.** [normal_shock](#normal_shock) gives a nonreacting incident jump, [reflected_shock](#reflected_shock) gives its closed-wall reflection, and [cj_detonation](#cj_detonation) includes a supplied heat release for an ideal detonation. These constant-gamma calls take their own wave inputs rather than a species system.

![Call flow from caller species data through fixed-composition heat balances or equilibrium amounts to frozen or shifting rocket calculations; reaction rates form a separate path.](../images/combustion-call-flow.svg)

Illustration, not to scale. Arrows show information passed between groups, not a required sequence for every problem. The frozen path passes both chamber temperature and amounts; the shifting path takes a system and reactant heat target.

## Species data and setup

### equilibrium_condensed_work_len

**In plain words:** Tells you how much work memory to reserve for phase equilibrium.

**More detail:** This returns a count of work values for the largest phase-selection system, using `(elements + species + 2)^2 + elements + species + 2 + 4 * species`. The space holds a [matrix](https://en.wikipedia.org/wiki/Matrix_(mathematics)) and temporary vectors; the expression must fit the integer type.

**How it fits:** Use this count to reserve `work` before calling [equilibrium_condensed_tp](#equilibrium_condensed_tp).

**Inputs:** Element and species counts; the size expression must fit `usize`.
**Result:** Number of float values, not bytes. No error is returned.
**Example:** `equilibrium_condensed::equilibrium_condensed_work_len(2, 3)` returns 68.

**With uncertainty:** none. This function takes plain numbers only.

### equilibrium_condensed_tp

**In plain words:** Finds the gas and solid or liquid amounts at a given temperature and pressure.

**More detail:** This returns the gas total and writes the amounts of every gas, solid and liquid to `n`. It minimizes [Gibbs energy](https://en.wikipedia.org/wiki/Gibbs_free_energy), adding a pure condensed phase when that lowers the energy and removing one when its calculated amount becomes negative. Condensed volumes are neglected, and dependent phase constraints can make the solve singular.

**How it fits:** Build the system with [System::new](#systemnew) and reserve space with [equilibrium_condensed_work_len](#equilibrium_condensed_work_len); use [equilibrium_tp](#equilibrium_tp) for gases alone.

**Inputs:** A Rust `System`, number of gas species, temperature in K, positive pressure
ratio, options, output moles and work memory. Gas species come first; each remaining
species is a pure condensed phase. Temperature must be inside every species data range.
**Result:** Equilibrium temperature, gas mole total and iteration count; `n` receives mol amounts.
**Errors:** Invalid counts, pressure, options or slice sizes; temperature outside data;
singular constraints or failure to converge. See the Rust API for ordered checks.
**Example:** `equilibrium_condensed::equilibrium_condensed_tp(&system, gas_count, 1200.0,
1.0, &Options::default(), &mut n, &mut work)`.
Use the default options first, then change tolerance or iteration limit as needed.

**With uncertainty:** none. This function takes plain numbers only.

### equilibrium_ions_work_len

**In plain words:** Tells you how much work memory to reserve for ion equilibrium.

**More detail:** This returns a count of work values with the same size expression as the condensed solver. The [matrix](https://en.wikipedia.org/wiki/Matrix_(mathematics)) and temporary vectors use `(elements + species + 2)^2 + elements + species + 2 + 4 * species` values; the expression must fit the integer type.

**How it fits:** Reserve this many values before calling [equilibrium_ions_tp](#equilibrium_ions_tp).

**Inputs:** Element and species counts; the size expression must fit `usize`.
**Result:** Number of float values. No error is returned.
**Example:** `equilibrium_ions::equilibrium_ions_work_len(1, 3)` returns 54.

**With uncertainty:** none. This function takes plain numbers only.

### equilibrium_ions_tp

**In plain words:** Finds charged gas amounts while keeping total charge zero.

**More detail:** This returns the total gas amount including electrons and writes the species amounts to `n`. It minimizes [Gibbs energy](https://en.wikipedia.org/wiki/Gibbs_free_energy) while conserving atoms and imposing zero total electric charge. It treats ions as ideal gases and includes neither electrical interaction corrections nor a dense-plasma model.

**How it fits:** Use [equilibrium_ions_work_len](#equilibrium_ions_work_len) for storage; choose [equilibrium_tp](#equilibrium_tp) when all species are neutral gases.

**Inputs:** A Rust `System`, integer charges per species (positive for cations), electron
index, temperature in K, positive pressure ratio, options, output moles and work memory.
The electron is atomless with charge -1; all species data come from the caller.
**Result:** Gas total including electrons, temperature, iteration count and mol amounts in `n`.
**Errors:** Invalid charges or electron, invalid temperature, pressure, options or slices,
singular constraints or failure to converge. Temperature must fit all species data.
**Example:** `equilibrium_ions::equilibrium_ions_tp(&system, &[0.0, 1.0, -1.0], 2, 1500.0,
1.0, &Options::default(), &mut n, &mut work)`.
Start with default options; adjust tolerance or the iteration limit afterwards.

**With uncertainty:** none. This function takes plain numbers only.

### Nasa7::new

**In plain words:** Builds the heat data of one species from the 7-term NASA numbers. You need it before you can use any mixture function with that species. The library holds no species data. You supply the numbers.

**More detail:** The result stores two sets of species coefficients for later heat-property calls. Later evaluations use [Horner's method](https://en.wikipedia.org/wiki/Horner%27s_method) to evaluate the temperature powers with nested multiplication. At the shared temperature bound the lower interval wins; values outside the stored range are rejected rather than extrapolated.

**How it fits:** Pass these species to [mixture_h_r](#mixture_h_r) or [System::new](#systemnew); [Nasa9::new](#nasa9new) accepts the alternative nine-term data form.

**Inputs:** `t_low`, `t_mid`, `t_high` in kelvin (K), with 0 < `t_low` < `t_mid` < `t_high`. `low` and `high` are two lists of 7 finite numbers, with no unit.

**Result:** A species object that you can use in all mixture, reaction, flame and equilibrium functions.

**It fails when:** a temperature is not finite or not in rising order, or a number is not finite.

**Method:** It stores the numbers for two temperature intervals; it does not check that the two intervals join smoothly.

### Nasa9::new

**In plain words:** Builds the heat data of one species from the 9-term NASA numbers. Use it when your data has 9 numbers for each temperature interval and not 7.

**More detail:** The result stores the caller's coefficients and temperature bounds for one to three intervals. Later evaluations combine [Horner's method](https://en.wikipedia.org/wiki/Horner%27s_method) with inverse-temperature and logarithm terms. Shared bounds use the lower interval, and evaluation stays inside the supplied temperature range.

**How it fits:** Use these species in [mixture_cp_r](#mixture_cp_r) or [System::new](#systemnew), as you would the seven-term alternative [Nasa7::new](#nasa7new).

**Inputs:** `bounds`, a rising list of temperatures in K, all above 0. `coefficients`, one list of 9 finite numbers for each interval. You can use 1 to 3 intervals.

**Result:** A species object with the same use as the one from `Nasa7::new`.

**It fails when:** a bound is not finite, not above 0 or not rising, the number of intervals is not 1 to 3, or a number is not finite.

**Method:** It stores the intervals and picks the interval of the temperature when you ask for a value.

### System::new

**In plain words:** Groups the species, their atoms and the total amount of each atom. You need it for the equilibrium and rocket functions.

**More detail:** The result borrows the species data, atom-count table and element totals; it does not calculate an equilibrium. Each row of the [matrix](https://en.wikipedia.org/wiki/Matrix_(mathematics)) describes one element across all species, so keeping the column order consistent is essential. The table must have one entry for every element-species pair.

**How it fits:** First obtain `b` from [element_totals](#element_totals); pass the resulting system to [equilibrium_tp](#equilibrium_tp) or [equilibrium_hp](#equilibrium_hp).

**Inputs:** `thermo`, the list of species, not empty. `formula`, the number of atoms of each element in each species, row by row for each element. `b`, the total moles of each element, not empty and not negative.

**Result:** A system object that the equilibrium functions read.

**It fails when:** a list is empty, a size does not match, or a number is not valid.

**Method:** It checks the sizes and the numbers and then keeps views of your lists.

### Options::validate

**In plain words:** Checks the settings of an iterative function before you run it. Use it to find a wrong setting early.

**More detail:** Success means the tolerance and iteration limit pass their input checks; it does not mean a solve has converged. In [iterative methods](https://en.wikipedia.org/wiki/Iterative_method), a tolerance controls when updates are small enough to stop. The default tolerance is the square root of machine epsilon, while the default iteration limit is 200.

**How it fits:** Validate your settings before [equilibrium_tp](#equilibrium_tp); the solve also calls this check itself.

**Inputs:** `tol`, the step size at which the iteration stops. It has no unit and must be above 0 and below 1. `max_iter`, the most iterations allowed, at least 1 (the default is 200).

**Result:** Nothing when the settings are good.

**It fails when:** `tol` is not finite or not between 0 and 1, or `max_iter` is 0.

**Method:** It tests each setting against its limit.

## Mixture properties

### mixture_cp_r

**In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

**More detail:** The result adds each species heat capacity divided by R, multiplied by that species' moles. This [weighted sum](https://en.wikipedia.org/wiki/Linear_combination) is the change in mixture enthalpy divided by R per degree at fixed composition. Every species is evaluated, even if its amount is zero, so every data range must cover the temperature.

**How it fits:** Use the same species and amounts with [mixture_h_r](#mixture_h_r); [frozen_gamma](#frozen_gamma) combines this heat capacity with the total moles.

**Inputs:** `thermo`, the species. `n`, the moles of each species (0 or more, total above 0). `t`, the temperature in K, above 0 and inside the range of each species.

**Result:** The heat capacity divided by R, in the unit of `n` (moles).

**It fails when:** `n` has the wrong length or a bad number, `t` is not valid, or `t` is outside the range of a species.

**Method:** It adds the heat capacity of each species, weighted by its moles.

**With uncertainty:** none. This function takes plain numbers only.

### mixture_h_r

**In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

**More detail:** The result is total mixture enthalpy divided by R: add each amount times its species enthalpy divided by R. For an [ideal gas](https://en.wikipedia.org/wiki/Ideal_gas), that enthalpy depends on temperature and composition, with no pressure term. The temperature must fit even the data of species with zero amount.

**How it fits:** Pass this result as the heat target to [temperature_from_enthalpy](#temperature_from_enthalpy) for fixed composition, or to [equilibrium_hp](#equilibrium_hp) when reactions can change the amounts.

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species.

**Result:** The enthalpy divided by R, in mole kelvin.

**It fails when:** `n` is not valid, `t` is not valid, or `t` is outside a species range.

**Method:** It adds the enthalpy of each species, weighted by its moles.

**With uncertainty:** none. This function takes plain numbers only.

### mixture_s_r

**In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

**More detail:** The result includes species entropy, the entropy gained by mixing and the pressure correction. The [entropy of mixing](https://en.wikipedia.org/wiki/Entropy_of_mixing) uses the logarithm of each mole fraction, while the pressure term uses the logarithm of `p_ratio`. Zero amounts skip their mixing term, but their species data still need to cover the temperature.

**How it fits:** Pass this entropy to [temperature_from_entropy](#temperature_from_entropy) with a new pressure for fixed composition, or to [equilibrium_sp](#equilibrium_sp) when composition may change.

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K. `p_ratio`, the pressure divided by the pressure of the species data, above 0, no unit.

**Result:** The entropy divided by R, with the term for the mixing of the species.

**It fails when:** `n`, `t` or `p_ratio` is not valid, or `t` is outside a species range.

**Method:** It adds the entropy of each species, the mixing term and the pressure term.

**With uncertainty:** none. This function takes plain numbers only.

### temperature_from_enthalpy

**In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

**More detail:** The result is the temperature where the fixed mixture's enthalpy equals the target. The [Illinois method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm) keeps the answer between two temperature bounds and narrows that bracket. It searches only the common species range, allows at most 200 steps and stops when the bracket is within four machine epsilons times the larger endpoint magnitude, or an exact root is found.

**How it fits:** Get a heat target from [mixture_h_r](#mixture_h_r); choose [equilibrium_hp](#equilibrium_hp) if the mixture amounts must adjust as well.

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `h_r`, the enthalpy divided by R in mole kelvin. It must lie between the values at the two ends of the common temperature range.

**Result:** The temperature in K.

**It fails when:** `n` or `h_r` is not valid, the species ranges do not overlap, `h_r` is outside the range, or the search does not finish in 200 steps.

**Method:** It searches the temperature range with a bracketing root search.

**With uncertainty:** none. This function takes plain numbers only.

### temperature_from_entropy

**In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

**More detail:** The result is a temperature at the chosen pressure with the requested entropy and unchanged amounts. The [Illinois method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm) narrows a temperature bracket inside the common species data range. It allows at most 200 steps, so a target outside the endpoint entropy values has no solution in that range.

**How it fits:** Calculate the starting entropy with [mixture_s_r](#mixture_s_r); [equilibrium_sp](#equilibrium_sp) is the alternative when reactions remain at equilibrium.

**Inputs:** `thermo`, the species. `n`, the moles. `s_r`, the entropy divided by R. `p_ratio`, the new pressure divided by the data pressure, above 0, no unit.

**Result:** The temperature in K.

**It fails when:** an input is not valid, the species ranges do not overlap, `s_r` is outside the range, or the search does not finish in 200 steps.

**Method:** It searches the temperature range with a bracketing root search.

## Reactions and mixing ratios

**With uncertainty:** none. This function takes plain numbers only.

### element_totals

**In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

**More detail:** The output gives moles of atoms of each element by adding each species amount times its atom count. This is [matrix multiplication](https://en.wikipedia.org/wiki/Matrix_multiplication), with one row per element and one column per species. It counts what is present without predicting which reactions occur.

**How it fits:** Feed `b` and the same atom table to [System::new](#systemnew) before [equilibrium_tp](#equilibrium_tp).

**Inputs:** `formula`, the atoms of each element in each species (one row for each element, one column for each species). `n`, the moles of each species (0 or more). `b`, the output list for the totals.

**Result:** The moles of atoms of each element, written into `b`.

**It fails when:** `b` is empty, `n` has a bad number or the wrong size for `formula`, or a formula number is not finite.

**Method:** It multiplies the formula matrix by the moles.

**With uncertainty:** none. This function takes plain numbers only.

### stoichiometric_ratio

**In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

**More detail:** The result is the oxidizer amount that balances the fuel's signed valence demand. The [stoichiometric](https://en.wikipedia.org/wiki/Stoichiometry) calculation divides the negative fuel valence sum by the oxidizer valence sum. The fuel sum must be positive and the oxidizer sum negative, on a shared mole or mass basis.

**How it fits:** Use this ratio to choose amounts, then use [equivalence_ratio](#equivalence_ratio) to compare an actual mixture with that balanced choice.

**Inputs:** `valence`, the signed charge number of each element. `fuel` and `oxidizer`, the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass).

**Result:** The units of oxidizer for each unit of fuel.

**It fails when:** the lists differ in length, a number is not finite, or the fuel and oxidizer sums have the wrong sign.

**Method:** It divides the valence sum of the fuel by the valence sum of the oxidizer.

**With uncertainty:** none. This function takes plain numbers only.

### equivalence_ratio

**In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

**More detail:** The result divides the balanced oxidizer-to-fuel ratio by your actual oxidizer-to-fuel ratio. This [equivalence ratio](https://en.wikipedia.org/wiki/Air%E2%80%93fuel_ratio#Fuel%E2%80%93air_equivalence_ratio_(%CF%95)) is one for a balanced mixture, greater than one for fuel-rich mixtures and below one for fuel-lean mixtures. Your actual ratio must be finite and positive.

**How it fits:** It uses [stoichiometric_ratio](#stoichiometric_ratio) internally; after choosing the actual species amounts, use [element_totals](#element_totals) for an equilibrium problem.

**Inputs:** `valence`, `fuel` and `oxidizer` as for `stoichiometric_ratio`. `ratio`, the units of oxidizer for each unit of fuel in your mixture, above 0.

**Result:** The equivalence ratio, with no unit.

**It fails when:** the lists differ in length, a number is not finite, the fuel and oxidizer sums have the wrong sign, or `ratio` is not above 0.

**Method:** It divides the stoichiometric ratio by your ratio.

**With uncertainty:** none. This function takes plain numbers only.

### reaction_h_r

**In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

**More detail:** The result is the products' enthalpy minus the reactants' enthalpy, divided by R for the supplied reaction coefficients. This [enthalpy of reaction](https://en.wikipedia.org/wiki/Standard_enthalpy_of_reaction) is a signed sum, so a negative value describes heat release. It uses each species at the requested temperature, including those with zero coefficient.

**How it fits:** Compare its temperature change with [reaction_cp_r](#reaction_cp_r); use [flame_temperature_hp](#flame_temperature_hp) to find a final temperature from reactant and product amounts.

**Inputs:** `thermo`, the species. `nu`, the coefficient of each species (negative for reactants, positive for products). `t`, the temperature in K, inside the range of every species.

**Result:** The reaction enthalpy divided by R, in K.

**It fails when:** `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range.

**Method:** It adds the enthalpy of each species, weighted by its coefficient.

**With uncertainty:** none. This function takes plain numbers only.

### reaction_ln_kp

**In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

**More detail:** The result is the natural logarithm of the pressure-based equilibrium constant. The [Gibbs-energy relation](https://en.wikipedia.org/wiki/Equilibrium_constant#Relation_to_Gibbs_energy) gives it as the negative sum of reaction coefficients times species Gibbs energy divided by the product of R and temperature. Pressures in this constant are relative to the species data reference pressure.

**How it fits:** Convert to a concentration-based constant with [reaction_ln_kc](#reaction_ln_kc); use [equilibrium_tp](#equilibrium_tp) to solve amounts for a full species set.

**Inputs:** `thermo`, the species. `nu`, the coefficient of each species (negative for reactants). `t`, the temperature in K, inside the range of every species.

**Result:** The natural logarithm of the equilibrium constant, with no unit.

**It fails when:** `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range.

**Method:** It adds the free energy of each species, weighted by its coefficient, and changes the sign.

## Flames and closed vessels

**With uncertainty:** none. This function takes plain numbers only.

### mixture_u_r

**In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

**More detail:** The result subtracts total moles times temperature from mixture enthalpy divided by R. That is the [ideal-gas](https://en.wikipedia.org/wiki/Ideal_gas) relation between internal energy and enthalpy in the library's scaled units. It uses the same species temperature checks as the enthalpy sum.

**How it fits:** Use this energy for [flame_temperature_uv](#flame_temperature_uv); [mixture_h_r](#mixture_h_r) supplies the constant-pressure counterpart.

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species.

**Result:** The internal energy divided by R, in mole kelvin.

**It fails when:** `n` or `t` is not valid, or `t` is outside a species range.

**Method:** It takes the enthalpy and subtracts the moles times the temperature.

**With uncertainty:** none. This function takes plain numbers only.

### flame_temperature_hp

**In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

**More detail:** The result matches the product enthalpy to the starting reactant enthalpy without heat loss. The [Illinois method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm) searches temperature with the product amounts held fixed. This is a fixed-composition energy balance, and the target must be reachable within the common species range.

**How it fits:** Use [flame_temperature_hp_loss](#flame_temperature_hp_loss) for heat transfer, or [equilibrium_hp](#equilibrium_hp) with a target from [mixture_h_r](#mixture_h_r) if reactions set the final amounts.

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles of each species (0 or more, totals above 0). `t_reactants`, the start temperature in K, inside the common range.

**Result:** The flame temperature in K.

**It fails when:** an input is not valid, the species ranges do not overlap, the heat target is not reached in the range, or the search does not finish.

**Method:** It finds the temperature at which the products hold the heat energy of the reactants.

**With uncertainty:** none. This function takes plain numbers only.

### flame_temperature_uv

**In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

**More detail:** The result matches product and reactant internal energy at fixed volume and fixed product amounts. The [Illinois method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm) solves that energy balance over the common species temperature range. It does not calculate the product amounts or the final pressure.

**How it fits:** Feed its temperature and your product amounts to [explosion_pressure_ratio](#explosion_pressure_ratio); use [flame_temperature_hp](#flame_temperature_hp) for constant pressure.

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles. `t_reactants`, the start temperature in K, inside the common range.

**Result:** The flame temperature in K.

**It fails when:** an input is not valid, the species ranges do not overlap, the energy target is not reached in the range, or the search does not finish.

**Method:** It finds the temperature at which the products hold the internal energy of the reactants.

**With uncertainty:** none. This function takes plain numbers only.

### explosion_pressure_ratio

**In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

**More detail:** The result multiplies the product-to-reactant mole-total ratio by the product-to-reactant temperature ratio. This follows from the [ideal gas law](https://en.wikipedia.org/wiki/Ideal_gas_law) at unchanged volume. The amounts and temperatures are inputs, so this call performs no reaction or temperature solve.

**How it fits:** Obtain the final temperature from [flame_temperature_uv](#flame_temperature_uv) using the same reactant and product amounts.

**Inputs:** `reactants` and `products`, the moles (equal lengths, totals above 0). `t_reactants` and `t_products`, the temperatures in K, above 0.

**Result:** The final pressure divided by the start pressure, with no unit.

**It fails when:** a list or a temperature is not valid, or the lists differ in length.

**Method:** It uses the ideal gas law for the total moles and the temperatures.

**With uncertainty:** none. This function takes plain numbers only.

### flame_temperature_hp_loss

**In plain words:** Tells you how hot a flame gets at constant pressure when some heat leaves the flame.

**More detail:** The result matches product enthalpy to reactant enthalpy minus the supplied heat loss, all divided by R. The [Illinois method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm) searches the common data range with fixed product amounts. A negative loss adds heat, and an unreachable target returns an error.

**How it fits:** Use [flame_temperature_hp](#flame_temperature_hp) for zero heat loss; use [preheat_temperature_hp](#preheat_temperature_hp) to solve for the starting temperature instead.

**Inputs:** As `flame_temperature_hp`, plus `heat_loss_r`, the heat removed divided by R in mole kelvin. A negative number adds heat.

**Result:** The flame temperature in K.

**It fails when:** an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps.

**Method:** It finds the temperature at which the products hold the heat of the reactants minus the loss.

**With uncertainty:** none. This function takes plain numbers only.

### preheat_temperature_hp

**In plain words:** Tells you how warm you must heat the reactants to reach a flame temperature that you want.

**More detail:** The result is the starting reactant temperature that balances the products at your chosen flame temperature. It calculates the product enthalpy, then uses the [Illinois method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm) to invert reactant enthalpy. Both compositions stay fixed and the target must fit the common data range.

**How it fits:** Check the result by using it as the starting temperature in [flame_temperature_hp](#flame_temperature_hp).

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles. `t_flame`, the wanted flame temperature in K, inside every species range.

**Result:** The start temperature of the reactants in K.

**It fails when:** an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps.

**Method:** It computes the heat of the products and searches for the reactant temperature with that heat.

**With uncertainty:** none. This function takes plain numbers only.

### cj_detonation

**In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

**More detail:** The result gives the wave Mach number and the pressure, density and temperature jumps for a gas with constant gamma. The [Chapman–Jouguet condition](https://en.wikipedia.org/wiki/Chapman%E2%80%93Jouguet_condition) sets the burnt gas speed relative to the wave equal to its local sound speed. The calculation takes heat release as an input and does not solve chemical equilibrium.

**How it fits:** Use [normal_shock](#normal_shock) for a wave with no reaction heat; [reaction_h_r](#reaction_h_r) helps assess reaction heat, but its sign and normalization must be converted for `q_rt`.

**Inputs:** `gamma`, above 1, no unit. `q_rt`, the heat released divided by R times the start temperature, 0 or more, no unit.

**Result:** Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave.

**It fails when:** `gamma` or `q_rt` is not valid, or the result is not finite.

**Method:** It uses the closed-form Chapman-Jouguet relations for a gas with one constant gamma.

## Equilibrium
Go also provides combined Newton TP/HP/SP, condensed TP, ion TP, equilibrium derivatives and sound speed, with four workspace helpers. See the calls, units, errors and checked outputs in [the Go page](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md#additional-equilibrium-functions).

**With uncertainty:** `cj_detonation_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `cj_detonation_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; q_rt finite and >= 0). Unavailable: at q_rt = 0 the slope is unbounded, so an input with a standard deviation above 0 there gives an unavailable output with the reason; elsewhere every seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### equilibrium_work_len

**In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

**More detail:** The result counts `(elements + 1) * (elements + 2) + 2 * species` work values. This reserves a [matrix](https://en.wikipedia.org/wiki/Matrix_(mathematics)), a right-hand vector and two species vectors for the gas solver. It counts float entries rather than bytes, and the integer expression must fit.

**How it fits:** Reserve this memory before [equilibrium_tp](#equilibrium_tp), [equilibrium_hp](#equilibrium_hp) or [equilibrium_sp](#equilibrium_sp); [equilibrium_newton_work_len](#equilibrium_newton_work_len) sizes a different solver.

**Inputs:** `elements`, the number of elements. `species`, the number of species.

**Result:** The length that the `work` list must have.

**It fails when:** it does not fail.

**Method:** It computes the size of the matrix and the vectors that the solver uses.

**With uncertainty:** none. This function takes plain numbers only.

### equilibrium_tp

**In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

**More detail:** The result gives the amounts that minimize [Gibbs energy](https://en.wikipedia.org/wiki/Gibbs_free_energy) while preserving each element total. The Gordon–McBride iteration uses [Newton steps](https://en.wikipedia.org/wiki/Newton%27s_method) in logarithms of amounts, which keeps the amounts positive. It treats gases only, uses the supplied step tolerance and iteration limit, and needs the temperature inside every species range.

**How it fits:** Build the system with [System::new](#systemnew) and size its work with [equilibrium_work_len](#equilibrium_work_len); [equilibrium_hp](#equilibrium_hp) also solves temperature from heat content.

**Inputs:** `system`, the species and the atom totals. `t`, the temperature in K, inside every species range. `p_ratio`, the pressure divided by the data pressure, above 0. `options`, the iteration settings. `n`, the list that receives the moles of each species. `work`, the work list.

**Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`.

**It fails when:** an input or a list size is not valid, the temperature ranges do not overlap, the iteration does not settle in the limit, or the matrix cannot be solved.

**Method:** It minimizes the free energy of the gas with Newton steps, and keeps the atom totals fixed.

**With uncertainty:** none. This function takes plain numbers only.

### equilibrium_hp

**In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

**More detail:** The result gives both temperature and equilibrium amounts at the target enthalpy and pressure. It wraps a gas equilibrium solve in an [Illinois temperature search](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm), reusing the previous amounts as a starting guess. The search stays within the common species range and can propagate an inner solve failure.

**How it fits:** Get the heat target from [mixture_h_r](#mixture_h_r); [equilibrium_newton_hp](#equilibrium_newton_hp) solves the same assigned state by updating temperature in the Newton system.

**Inputs:** `system`. `h_r`, the enthalpy divided by R in mole kelvin. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** The temperature, the total moles and the iterations. The moles are in `n`.

**It fails when:** an input is not valid, `h_r` is outside the range of the data, or the inner solve fails.

**Method:** It searches the temperature at which the equilibrium mixture holds the given enthalpy.

**With uncertainty:** none. This function takes plain numbers only.

### equilibrium_sp

**In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

**More detail:** The result gives temperature and equilibrium amounts at the target entropy and new pressure. An [Illinois temperature search](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm) repeatedly equilibrates the gas until its entropy matches. This allows reactions during expansion but requires every trial state to remain inside the species data range.

**How it fits:** Obtain an entropy target from [mixture_s_r](#mixture_s_r); [rocket_shifting](#rocket_shifting) uses this call along an expanding flow.

**Inputs:** `system`. `s_r`, the entropy divided by R. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** The temperature, the total moles and the iterations. The moles are in `n`.

**It fails when:** an input is not valid, `s_r` is outside the range of the data, or the inner solve fails.

**Method:** It searches the temperature at which the equilibrium mixture has the given entropy.

**With uncertainty:** none. This function takes plain numbers only.

### solve_dense

**In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

**More detail:** The solution replaces the right-hand vector, and the coefficient matrix is overwritten as well. [Gaussian elimination with partial pivoting](https://en.wikipedia.org/wiki/Gaussian_elimination) exchanges rows to use the largest available pivot before removing unknowns. A zero pivot reports a singular system; a nearly singular matrix can still give a sensitive answer.

**How it fits:** The [equilibrium_tp](#equilibrium_tp) solver uses this for each Newton step; [equilibrium_derivatives](#equilibrium_derivatives) also solves linear systems.

**Inputs:** `n`, the number of equations, at least 1. `a`, the `n` by `n` numbers, row by row. `b`, the `n` right-hand numbers.

**Result:** Nothing. The answer replaces `b`.

**It fails when:** a size is wrong, a number is not finite, or the matrix is singular (has no single answer).

**Method:** Gaussian elimination with partial pivoting.

## Rockets with constant gamma

**With uncertainty:** none. This function takes plain numbers only.

### characteristic_velocity

**In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

**More detail:** The result is chamber pressure times throat area divided by mass flow, expressed as a speed. The [characteristic velocity](https://en.wikipedia.org/wiki/Characteristic_velocity) formula assumes an ideal gas, fixed gamma and a chamber at rest. The implementation uses logarithms that retain small changes when gamma is close to one, but gamma must remain greater than one.

**How it fits:** Combine it with [thrust_coefficient](#thrust_coefficient) for thrust per mass flow; choose [rocket_frozen](#rocket_frozen) when heat capacity changes along the nozzle.

**Inputs:** `gamma`, above 1. `r_specific`, the gas constant for one kilogram, in J/(kg K), above 0. `t_c`, the chamber temperature in K, above 0.

**Result:** The characteristic velocity in m/s.

**It fails when:** an input is not finite or not in its range.

**Method:** It uses the closed-form relation for a gas with constant gamma.

**With uncertainty:** `characteristic_velocity_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `characteristic_velocity_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; r_specific > 0; t_c > 0). Unavailable: none inside the limits; a seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### thrust_coefficient

**In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

**More detail:** The result adds the momentum contribution to the exit-minus-ambient pressure ratio times the area ratio. This is the [thrust coefficient](https://en.wikipedia.org/wiki/Thrust_coefficient) for the ideal constant-gamma nozzle relation. Multiply it by chamber pressure and throat area to obtain thrust in consistent units.

**How it fits:** Use [pressure_ratio_from_mach](#pressure_ratio_from_mach) and [area_ratio_from_mach](#area_ratio_from_mach) to supply compatible exit ratios; [characteristic_velocity](#characteristic_velocity) supplies the chamber factor.

**Inputs:** `gamma`, above 1. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. `ambient_pc`, the outside pressure divided by the chamber pressure, 0 or more. `area_ratio`, the exit area divided by the throat area, at least 1.

**Result:** The thrust coefficient, with no unit.

**It fails when:** an input is not finite or not in its range.

**Method:** It uses the closed-form relation, with a term for the outside pressure.

**With uncertainty:** `thrust_coefficient_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `thrust_coefficient_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; 0 < pe_pc <= 1; pa_pc finite and >= 0; area_ratio finite and >= 1). Unavailable: at pe_pc = 1 the slope is unbounded, so an input with a standard deviation above 0 there gives an unavailable output with the reason; elsewhere every seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### exhaust_velocity

**In plain words:** Tells you how fast the gas leaves the nozzle.

**More detail:** The result converts the available drop in enthalpy into gas speed for an [isentropic flow](https://en.wikipedia.org/wiki/Isentropic_process) with fixed gamma. The formula takes the square root of twice the specific energy released by expansion. It evaluates the small pressure-dependent difference with an exponential-minus-one form to reduce cancellation near equal pressures.

**How it fits:** Get `pe_pc` from [pressure_ratio_from_mach](#pressure_ratio_from_mach); [rocket_frozen](#rocket_frozen) follows variable heat capacity instead.

**Inputs:** `gamma`, above 1. `r_specific` in J/(kg K), above 0. `t_c` in K, above 0. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1.

**Result:** The exit speed in m/s.

**It fails when:** an input is not finite or not in its range.

**Method:** It uses the closed-form relation for an ideal, smooth expansion.

**With uncertainty:** `exhaust_velocity_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `exhaust_velocity_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; r_specific > 0; t_c > 0; 0 < pe_pc <= 1). Unavailable: at pe_pc = 1 the slope is unbounded, so an input with a standard deviation above 0 there gives an unavailable output with the reason; elsewhere every seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### area_ratio_from_mach

**In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

**More detail:** The result compares the local nozzle area with its sonic throat area. The [area–Mach relation](https://en.wikipedia.org/wiki/Isentropic_nozzle_flow) has its minimum at Mach one and gives different slow and fast flow states for an area above that minimum. This call evaluates the relation directly for your positive Mach number and fixed gamma.

**How it fits:** Use [mach_from_area_ratio](#mach_from_area_ratio) for the inverse with a chosen branch, then [pressure_ratio_from_mach](#pressure_ratio_from_mach) for the pressure.

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local area divided by the throat area.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

**Method:** It uses the closed-form area-Mach relation.

**With uncertainty:** `area_ratio_from_mach_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `area_ratio_from_mach_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; mach > 0). Unavailable: none inside the limits; a seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### pressure_ratio_from_mach

**In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

**More detail:** The result is local static pressure divided by the chamber pressure for an [isentropic flow](https://en.wikipedia.org/wiki/Isentropic_process). It raises the temperature-ratio expression involving gamma and Mach squared to the pressure exponent. The implementation uses a logarithm-of-one-plus form to keep small changes when gamma is close to one.

**How it fits:** Pass the ratio to [exhaust_velocity](#exhaust_velocity) or [thrust_coefficient](#thrust_coefficient), using [area_ratio_from_mach](#area_ratio_from_mach) for the matching area.

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local pressure divided by the chamber pressure.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

**Method:** It uses the closed-form smooth-flow pressure relation.

**With uncertainty:** `pressure_ratio_from_mach_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `pressure_ratio_from_mach_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; mach > 0). Unavailable: none inside the limits; a seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### mach_from_area_ratio

**In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

**More detail:** The result inverts the area–Mach relation on either the slower-than-sound or faster-than-sound branch. The [Illinois method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm) solves the logarithm of the area ratio after expanding the selected search bracket. Near area ratio one the inverse is sensitive to rounding; at exactly one the implementation returns Mach one directly.

**How it fits:** Use [area_ratio_from_mach](#area_ratio_from_mach) for a forward check, then [pressure_ratio_from_mach](#pressure_ratio_from_mach) for the corresponding exit pressure.

**Inputs:** `gamma`, above 1. `area_ratio`, at least 1. `supersonic`, true for the faster answer and false for the slower one.

**Result:** The Mach number. At area ratio 1 it is 1.

**It fails when:** an input is not valid, the search has no answer in its range, or the search does not finish.

**Method:** It solves the area-Mach relation for the branch that you choose.

**With uncertainty:** `mach_from_area_ratio_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `mach_from_area_ratio_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; area_ratio finite and >= 1; supersonic is a flag (not a real number)). Unavailable: at area_ratio = 1 the slope is unbounded, so an input with a standard deviation above 0 there gives an unavailable output with the reason; elsewhere every seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### normal_shock

**In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

**More detail:** The result describes jumps across a front perpendicular to the incoming flow, with no reaction heat. The [normal-shock relations](https://en.wikipedia.org/wiki/Normal_shock_tables) conserve mass, momentum and energy for constant gamma and also report the loss of total pressure. Mach one is the zero-strength limit; below Mach one is outside this model.

**How it fits:** Use [mach_from_shock_pressure_ratio](#mach_from_shock_pressure_ratio) to invert a pressure jump, or [reflected_shock](#reflected_shock) when a shock reaches a closed wall.

**Inputs:** `gamma`, above 1. `mach`, the Mach number in front of the shock, at least 1.

**Result:** Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

**Method:** It uses the closed-form shock relations.

**With uncertainty:** `normal_shock_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `normal_shock_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; mach finite and >= 1). Unavailable: none inside the limits; a seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### mach_from_shock_pressure_ratio

**In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

**More detail:** The result gives the incoming Mach number from the measured pressure jump. It algebraically inverts the [normal-shock relation](https://en.wikipedia.org/wiki/Normal_shock_tables) and takes the positive square root. A pressure ratio of one gives Mach one, and a pressure drop is outside the allowed input range.

**How it fits:** Pass its result to [normal_shock](#normal_shock) to get the remaining jump ratios.

**Inputs:** `gamma`, above 1. `p2_p1`, the pressure behind the shock divided by the pressure in front, at least 1.

**Result:** The Mach number in front of the shock.

**It fails when:** `gamma` or `p2_p1` is not finite or not in its range.

**Method:** It inverts the closed-form shock relation.

## Rockets with changing heat capacity

**With uncertainty:** `mach_from_shock_pressure_ratio_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `mach_from_shock_pressure_ratio_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; p2_p1 finite and >= 1). Unavailable: none inside the limits; a seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### frozen_gamma

**In plain words:** Tells you the gamma of a mixture at one temperature when its make-up stays fixed.

**More detail:** The result divides mixture heat capacity at constant pressure by that heat capacity minus total moles, in units scaled by R. This is the [heat-capacity ratio](https://en.wikipedia.org/wiki/Heat_capacity_ratio) for fixed composition at the stated temperature. It is a local value and need not stay constant as the mixture cools.

**How it fits:** It uses [mixture_cp_r](#mixture_cp_r); [frozen_sound_speed](#frozen_sound_speed) uses the resulting ratio in its sound-speed formula.

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside every species range.

**Result:** Gamma, with no unit.

**It fails when:** `n` or `t` is not valid, or `t` is outside a species range.

**Method:** It divides the heat capacity by the heat capacity minus the total moles.

**With uncertainty:** none. This function takes plain numbers only.

### frozen_sound_speed

**In plain words:** Tells you how fast sound moves in a mixture whose make-up stays fixed.

**More detail:** The result is the square root of gamma times the mixture's specific gas constant times temperature. The [speed-of-sound relation](https://en.wikipedia.org/wiki/Speed_of_sound#Speed_of_sound_in_ideal_gases) uses total mixture mass divided by total moles as the mean molar mass. It holds composition fixed, and each supplied species mass must be positive.

**How it fits:** It uses [frozen_gamma](#frozen_gamma); choose [equilibrium_sound_speed](#equilibrium_sound_speed) when reactions can adjust during the disturbance.

**Inputs:** `thermo`, the species. `n`, the moles. `molar_mass`, the mass of one mole of each species in kg/mol, above 0. `t`, the temperature in K.

**Result:** The speed of sound in m/s.

**It fails when:** `n`, `molar_mass` or `t` is not valid, or `t` is outside a species range.

**Method:** It uses gamma, the gas constant, the temperature and the mean molar mass.

**With uncertainty:** none. This function takes plain numbers only.

### rocket_frozen

**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.

**More detail:** The result follows fixed amounts through a nozzle while allowing heat capacity to vary with temperature. It obtains temperatures from entropy and finds the peak mass flow per area with a [golden-section search](https://en.wikipedia.org/wiki/Golden-section_search) over throat-to-chamber pressure ratios from 0.25 to 0.95. That search stops at a relative interval width of the square root of machine epsilon; the exit must be below throat pressure and all states must fit the species ranges. Its `cf` is momentum-only, while `isp_vacuum` also includes the exit-pressure contribution and is expressed as a velocity.

**How it fits:** Supply a chamber composition from [equilibrium_hp](#equilibrium_hp) if appropriate, then hold it fixed here; [rocket_shifting](#rocket_shifting) instead allows continuing reactions.

**Inputs:** `thermo`, the species. `n`, the moles in the chamber. `molar_mass` in kg/mol. `t_c`, the chamber temperature in K. `pc_pe`, the chamber pressure divided by the exit pressure, above 1.

**Result:** A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s).

**It fails when:** an input is not valid, a temperature is outside a species range, or an inner search fails.

**Method:** It follows a smooth expansion with the heat capacity that changes with temperature, and finds the throat where the mass flow peaks.

**With uncertainty:** none. This function takes plain numbers only.

### rocket_shifting

**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.

**More detail:** The result solves chamber equilibrium at the supplied enthalpy, then maintains that entropy as reactions adjust during expansion. It finds the peak mass flow per area with a [golden-section search](https://en.wikipedia.org/wiki/Golden-section_search), using throat-to-chamber pressure ratios from 0.25 to 0.95. The exit must be below the throat pressure, and the final species amounts in `n` are exit amounts. This is an equilibrium-flow assumption, whose suitability depends on whether reactions have time to adjust; its `cf` is momentum-only and its vacuum impulse is a velocity.

**How it fits:** It calls [equilibrium_hp](#equilibrium_hp) for the chamber and [equilibrium_sp](#equilibrium_sp) downstream; use [rocket_frozen](#rocket_frozen) when composition stops changing.

**Inputs:** `system`. `molar_mass` in kg/mol. `h_r`, the reactant enthalpy divided by R in mole kelvin. `pc_ratio`, the chamber pressure divided by the data pressure. `pc_pe`, the chamber pressure divided by the exit pressure, above 1. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** A rocket result, as for `rocket_frozen`. The exit moles are in `n`.

**It fails when:** an input is not valid, an equilibrium solve fails, or the throat search fails.

**Method:** It solves the chamber equilibrium and then solves equilibrium at the same entropy at each point of the expansion.

## More functions in the reaction module

**With uncertainty:** none. This function takes plain numbers only.

### reaction_s_r

**In plain words:** Tells you how much the disorder of the energy changes in a reaction.

**More detail:** The result is the signed sum of species standard-state entropy divided by R. This [reaction entropy](https://en.wikipedia.org/wiki/Entropy#Chemical_reactions) uses the supplied reaction coefficients and does not add a mixture pressure or mixing term. Every species is evaluated at the requested temperature, even with a zero coefficient.

**How it fits:** Combine the same reaction definition with [reaction_h_r](#reaction_h_r); [reaction_ln_kp](#reaction_ln_kp) computes the free-energy balance directly.

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K.

**Result:** The reaction entropy divided by R.

**It fails when:** `nu` or `t` is not valid, or `t` is outside a species range.

**Method:** It adds the entropy of each species, weighted by its coefficient.

**With uncertainty:** none. This function takes plain numbers only.

### reaction_cp_r

**In plain words:** Tells you how the heat of a reaction changes when the temperature rises.

**More detail:** The result is the products' heat capacity minus the reactants' heat capacity, divided by R. [Kirchhoff's relation](https://en.wikipedia.org/wiki/Standard_enthalpy_of_reaction#Kirchhoff%27s_law_of_thermochemistry) identifies this as the temperature derivative of reaction enthalpy divided by R. The calculation is a signed sum at one temperature within all species ranges.

**How it fits:** Use it to interpret how [reaction_h_r](#reaction_h_r) changes with temperature.

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K.

**Result:** The reaction heat capacity divided by R.

**It fails when:** `nu` or `t` is not valid, or `t` is outside a species range.

**Method:** It adds the heat capacity of each species, weighted by its coefficient.

**With uncertainty:** none. This function takes plain numbers only.

### reaction_ln_kc

**In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

**More detail:** The result is the logarithm of a concentration-based equilibrium constant. The [ideal-gas conversion](https://en.wikipedia.org/wiki/Equilibrium_constant#Equilibria_in_gas_phase) adds the sum of reaction coefficients times the logarithm of `p_ref / (R * t)` to the pressure-based logarithm. Concentrations and rate coefficients must use the matching unit convention, with `p_ref` in Pa.

**How it fits:** Pass this logarithm and a forward coefficient to [reverse_rate_constant](#reverse_rate_constant); [reaction_ln_kp](#reaction_ln_kp) supplies the pressure-based counterpart.

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K. `p_ref`, the reference pressure in Pa, above 0.

**Result:** The natural logarithm of the concentration equilibrium constant.

**It fails when:** `nu`, `p_ref` or `t` is not valid, or `t` is outside a species range.

**Method:** It takes the logarithm of the pressure constant and adds a term for the change in moles.

**With uncertainty:** none. This function takes plain numbers only.

### arrhenius_rate

**In plain words:** Tells you how fast a reaction goes at a given temperature.

**More detail:** The implementation evaluates the [modified Arrhenius equation](https://en.wikipedia.org/wiki/Arrhenius_equation) by adding the logarithm of `a`, `b` times the logarithm of temperature, and minus `ea_r` divided by temperature. It then exponentiates, so the returned value is the rate constant itself, rather than its logarithm. A nonfinite result is rejected; the units of `a` must match your concentration and reaction-order convention.

**How it fits:** Use this returned coefficient directly as `kf` in [reverse_rate_constant](#reverse_rate_constant) and [rate_of_progress](#rate_of_progress), without exponentiating it again.

**Inputs:** `a`, the rate factor, above 0. `b`, the temperature exponent. `ea_r`, the activation energy divided by R in K. `t`, the temperature in K, above 0.

**Result:** The rate constant, in logarithmic form.

**It fails when:** an input is not valid or the result is not finite.

**Method:** It uses the Arrhenius formula in logarithmic form.

**With uncertainty:** `arrhenius_rate_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `arrhenius_rate_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (a > 0; b, ea_r finite; t > 0; result finite). Unavailable: none inside the limits; a seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### reverse_rate_constant

**In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

**More detail:** The result multiplies the forward coefficient by the exponential of minus `ln_kc`. This is the [detailed-balance](https://en.wikipedia.org/wiki/Detailed_balance) relation between forward and reverse mass-action coefficients at equilibrium. The implementation checks that the computed reverse coefficient is finite, and both directions must use compatible concentration units.

**How it fits:** Get `kf` from [arrhenius_rate](#arrhenius_rate) and `ln_kc` from [reaction_ln_kc](#reaction_ln_kc); pass both coefficients to [rate_of_progress](#rate_of_progress).

**Inputs:** `kf`, the forward rate constant, 0 or more. `ln_kc`, the natural logarithm of the concentration equilibrium constant.

**Result:** The reverse rate constant.

**It fails when:** an input is not valid or the result is not finite.

**Method:** It divides the forward rate constant by the equilibrium constant.

**With uncertainty:** `reverse_rate_constant_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `reverse_rate_constant_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (kf finite and >= 0; ln_kc finite; result finite). Unavailable: none inside the limits; a seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### rate_of_progress

**In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

**More detail:** The result is the forward concentration product times `kf`, minus the reverse concentration product times `kr`. The [law of mass action](https://en.wikipedia.org/wiki/Law_of_mass_action) uses the magnitudes of negative reaction coefficients as reactant powers and positive coefficients as product powers. A negative result means net reverse progress; the calculation does not advance the mixture through time.

**How it fits:** Supply forward and reverse coefficients from [arrhenius_rate](#arrhenius_rate) and [reverse_rate_constant](#reverse_rate_constant), with matching concentration units.

**Inputs:** `kf` and `kr`, the forward and reverse rate constants. `conc`, the concentrations (0 or more). `nu`, the signed coefficients, one for each concentration.

**Result:** The net rate.

**It fails when:** an input is not valid, the lists differ in length, or the result is not finite.

**Method:** It uses the law of mass action for the forward and the reverse step.

**With uncertainty:** none. This function takes plain numbers only.

### reflected_shock

**In plain words:** Find the shock that returns from a closed wall. The gas starts and ends at rest at the wall.

**More detail:** The result gives the reflected-front Mach number relative to the gas behind the incident shock and the final-to-incident-shocked pressure, density and temperature ratios. The [Rankine–Hugoniot relations](https://en.wikipedia.org/wiki/Rankine%E2%80%93Hugoniot_conditions) impose mass, momentum and energy conservation with the final gas at rest at a closed wall. Gamma stays constant, the incident gas starts at rest, and Mach one returns four ones.

**How it fits:** Use the same incident Mach number in [normal_shock](#normal_shock) for the first jump; multiply corresponding ratios to compare the wall state with the original gas.

**With uncertainty:** `reflected_shock_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `reflected_shock_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; mach finite and >= 1). Unavailable: none inside the limits; a seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### rocket_finite_area

**In plain words:** Find the gas states and nozzle performance when the combustion chamber has a finite area.

**More detail:** The result includes injector, combustor-end and nozzle states, with separate output amounts for the injector, combustor and exit. It applies [conservation of momentum](https://en.wikipedia.org/wiki/Momentum#Conservation) with energy and mass balances to a constant-area combustor, then follows an equilibrium expansion. It uses default solve options, assumes zero injector velocity and requires the combustor area to be at least the throat area. Its nozzle pressure ratios and characteristic velocity use a fictitious stagnation pressure rather than injector pressure.

**How it fits:** Construct the system with [System::new](#systemnew); use [rocket_finite_area_with_options](#rocket_finite_area_with_options) to choose solve limits or [rocket_shifting](#rocket_shifting) for a chamber at rest.

**With uncertainty:** none. This function takes plain numbers only.

### rocket_finite_area_with_options

**In plain words:** Find the finite-area chamber and nozzle result with your chosen solve limits.

**More detail:** The result has the same states as the default finite-area call, with your tolerance and iteration limit. It balances [momentum](https://en.wikipedia.org/wiki/Momentum#Conservation) by iterating the fictitious stagnation pressure and solves chemical equilibrium at each state. The outer momentum residual tolerance is `64 * EPSILON`, while `options.max_iter` also limits the outer pressure iteration. It supports gases only, requires reaction-consistent masses and an exit below throat pressure, and can leave output buffers changed on error.

**How it fits:** Reserve storage with [equilibrium_work_len](#equilibrium_work_len) and validate settings with [Options::validate](#optionsvalidate); [rocket_finite_area](#rocket_finite_area) selects the defaults.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Extended gas equilibrium

**With uncertainty:** none. This function takes plain numbers only.

### equilibrium_newton_work_len

**In plain words:** Count Newton work values.

**More detail:** The result counts `(elements + 2)^2 + elements + 2 + 2 * species` float values. The combined [Newton system](https://en.wikipedia.org/wiki/Newton%27s_method#Systems_of_equations) has space for temperature as an additional unknown. The integer expression must fit, and this count differs from the nested solver's workspace.

**How it fits:** Use this storage for [equilibrium_newton_tp](#equilibrium_newton_tp), [equilibrium_newton_hp](#equilibrium_newton_hp) or [equilibrium_newton_sp](#equilibrium_newton_sp).

**Inputs:** Element and species counts.

**Result and example:** A count of float values; (1, 1) gives 14.

**Errors:** Invalid inputs, temperature outside species data, singular constraints or nonconvergence. Work-count functions only check that the count expression fits.

**With uncertainty:** none. This function takes plain numbers only.

### equilibrium_derivatives_work_len

**In plain words:** Count derivative work values.

**More detail:** The result counts `2 * (elements + 1)^2 + 2 * (elements + 1) + 2 * species` work values. It reserves space for the equilibrium [matrix](https://en.wikipedia.org/wiki/Matrix_(mathematics)) and the extra linear solves that measure response to temperature and pressure. The expression must fit the integer type and counts entries rather than bytes.

**How it fits:** Use this count for [equilibrium_derivatives](#equilibrium_derivatives) or [equilibrium_sound_speed](#equilibrium_sound_speed).

**Inputs:** Element and species counts.

**Result and example:** A count of float values; (1, 1) gives 14.

**Errors:** Invalid inputs, temperature outside species data, singular constraints or nonconvergence. Work-count functions only check that the count expression fits.

**With uncertainty:** none. This function takes plain numbers only.

### equilibrium_newton_tp

**In plain words:** Solve at fixed temperature and pressure.

**More detail:** The result gives equilibrium amounts at your fixed temperature and pressure. A combined [Newton system](https://en.wikipedia.org/wiki/Newton%27s_method#Systems_of_equations) updates amounts and element potentials while constraining the temperature step to zero. It uses the supplied tolerance and iteration limit, and all species must cover the temperature.

**How it fits:** Size its memory with [equilibrium_newton_work_len](#equilibrium_newton_work_len); [equilibrium_tp](#equilibrium_tp) provides the alternative gas solver for the same assigned state.

**Inputs:** A system, temperature in K, positive reference-pressure ratio, options, output moles and workspace.

**Result and example:** Equilibrium temperature, mole total and iterations. A one-mole gas with cp/R = 3.5 at 1500 K gives t = 1500 K.

**Errors:** Invalid inputs, temperature outside species data, singular constraints or nonconvergence. Work-count functions only check that the count expression fits.

**With uncertainty:** none. This function takes plain numbers only.

### equilibrium_newton_hp

**In plain words:** Solve at fixed enthalpy and pressure.

**More detail:** The result gives temperature and equilibrium amounts at your chosen enthalpy and pressure. The combined [Newton method](https://en.wikipedia.org/wiki/Newton%27s_method#Systems_of_equations) updates temperature together with composition instead of wrapping equilibrium in a separate temperature search. It needs a starting temperature within the common data range and limits each logarithmic temperature step to at most 0.4.

**How it fits:** Get the enthalpy target from [mixture_h_r](#mixture_h_r) and storage from [equilibrium_newton_work_len](#equilibrium_newton_work_len); [equilibrium_hp](#equilibrium_hp) is the nested-search alternative.

**Inputs:** A system, enthalpy/R in mol K, positive reference-pressure ratio, starting temperature in K, options, output moles and workspace.

**Result and example:** Equilibrium state. For one mole with constant cp/R = h/(R T) = 3.5, h/R = 5250 mol K gives t = 1500 K.

**Errors:** Invalid inputs, temperature outside species data, singular constraints or nonconvergence. Work-count functions only check that the count expression fits.

**With uncertainty:** none. This function takes plain numbers only.

### equilibrium_newton_sp

**In plain words:** Solve at fixed entropy and pressure.

**More detail:** The result gives temperature and equilibrium amounts at your chosen entropy and pressure. The combined [Newton method](https://en.wikipedia.org/wiki/Newton%27s_method#Systems_of_equations) includes the entropy balance and temperature in the same linear system as the composition update. The starting temperature and subsequent states must fit the common species range, and solve failures still propagate.

**How it fits:** Obtain the entropy target from [mixture_s_r](#mixture_s_r); [equilibrium_sp](#equilibrium_sp) solves the same assigned state using a separate temperature search.

**Inputs:** A system, entropy/R in mol, positive reference-pressure ratio, starting temperature in K, options, output moles and workspace.

**Result and example:** Equilibrium state. For one mole with s/R = 3.5 ln(T) at pressure ratio 1, s/R = 3.5 ln(1500) gives t = 1500 K.

**Errors:** Invalid inputs, temperature outside species data, singular constraints or nonconvergence. Work-count functions only check that the count expression fits.

**With uncertainty:** none. This function takes plain numbers only.

### equilibrium_derivatives

**In plain words:** Find heat capacity and sound gamma at equilibrium.

**More detail:** The result reports equilibrium amounts, heat capacities and how volume changes with temperature or pressure as reactions adjust. It uses [implicit differentiation](https://en.wikipedia.org/wiki/Implicit_function#Implicit_differentiation) of the converged equilibrium equations, solving a linear system for each response. The sound exponent `gamma_s` includes the pressure response of composition and can differ from the heat-capacity ratio `gamma`. This implementation supports gas-phase equilibrium only.

**How it fits:** Reserve [equilibrium_derivatives_work_len](#equilibrium_derivatives_work_len) values; [equilibrium_sound_speed](#equilibrium_sound_speed) uses the sound exponent, while [frozen_gamma](#frozen_gamma) holds amounts fixed.

**Inputs:** A system, temperature in K, positive reference-pressure ratio, options, output moles and workspace.

**Result and example:** Equilibrium, cp_r and cv_r in mol, log-volume derivatives, gamma and gamma_s without units. One mole of fixed gas with cp/R = 3.5 gives cv/R = 2.5 and gamma_s = 1.4.

**Errors:** Invalid inputs, temperature outside species data, singular constraints or nonconvergence. Work-count functions only check that the count expression fits.

**With uncertainty:** none. This function takes plain numbers only.

### equilibrium_sound_speed

**In plain words:** Find sound speed at equilibrium.

**More detail:** The result takes the square root of `gamma_s` times total moles times R times temperature divided by mixture mass. The [speed of sound](https://en.wikipedia.org/wiki/Speed_of_sound#Equations) uses an equilibrium pressure response, so reactions can alter the restoring force. It first solves equilibrium derivatives, needs their larger workspace and requires one positive molar mass per species.

**How it fits:** Use [equilibrium_derivatives_work_len](#equilibrium_derivatives_work_len) for storage; [frozen_sound_speed](#frozen_sound_speed) is the alternative when reactions cannot adjust during the disturbance.

**Inputs:** A system, temperature in K, positive reference-pressure ratio, species masses in kg/mol, options, output moles and derivative workspace.

**Result and example:** Sound speed in m/s. The one-mole gas with cp/R = 3.5, mass .028 kg/mol and T = 1500 K gives 789.6738 m/s.

**Errors:** Invalid inputs, temperature outside species data, singular constraints or nonconvergence. Work-count functions only check that the count expression fits.

**With uncertainty:** none. This function takes plain numbers only.

## COBOL

COBOL calls `element_totals`, `stoichiometric_ratio`, `equivalence_ratio`, `falloff_rate_troe` and `falloff_rate_sri` through `CALL "rm_combustion_<name>"` with the copybooks of `cobol/copybooks/`. Units are the same as the Rust function; an error comes back as a status other than 0. Example: `falloff_rate_troe` with k0 1.5e3, kinf 2.0e6, m 40, t 1000, a 0.6, t3 100, t1 2000 and t2 5000 gives 36687.3077. The functions that need a thermo callback (mixture, reaction, flame, frozen and rocket functions) and the equilibrium functions that take a system by value are not offered in COBOL, because GnuCOBOL cannot write a C callback. See [cobol/README.md](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md).

Go (`FalloffRateTroeU`, `FalloffRateSriU` and the Propagate forms) and JavaScript (`falloffRateTroe` and `falloffRateSri` with `{ value, stdDev }`) have the uncertain forms of `falloff_rate_troe` and `falloff_rate_sri`. Ada and Fortran have them too. Ada also has `flame_temperature_hp_loss`, `preheat_temperature_hp`, `equilibrium_derivatives`, `equilibrium_sound_speed`, `equilibrium_newton_tp`, `equilibrium_newton_hp` and `equilibrium_newton_sp`. Ada also has `equilibrium_condensed_tp`. Ada does not have `equilibrium_ions_tp` and `equilibrium_ions_work_len`: the ions solver adds a charge row and is outside this change.

## One type for numbers with an uncertainty

The type of a number with an uncertainty is shared by the ricemath libraries. It comes from the crate `ricemath-core`.
