# Combustion functions for R

This library does combustion and rocket calculations. It gives mixture properties, chemical
equilibrium, flame temperature, reaction rates, shock and detonation states and rocket performance.
You give the species data. The library holds none.

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-combustion/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-combustion/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-combustion/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-combustion/blob/main/vb/README.md)

## Install

You need R, a C compiler and Rust. This works on Linux and macOS.

```sh
git clone https://github.com/ricemath/ricemath-combustion
cd ricemath-combustion
cargo build --release -p ricemath-combustion-capi
export RICEMATH_COMBUSTION_INCLUDE="$PWD/capi/include"
export RICEMATH_COMBUSTION_LIB="$PWD/target/release/libricemath_combustion_capi.a"
R CMD INSTALL r
```

## Example

This solves two linear equations. The matrix is given row by row.

```r
library(ricemathcombustion)
solve_dense(2, c(2, 0, 0, 4), c(6, 8))
```

Output:

```
[1] 3 2
```

## Species data

Where a function takes `species`, give a list. Each entry is one species:
`list(t_low = 200, t_high = 6000, eval = function(kind, t) ...)`.
The temperatures are in kelvin. `kind` is 0 for cp/R, 1 for h/(R t), 2 for s/R and 3 for g/(R t).
`eval` returns one number with no unit.

A `formula` matrix is a vector, row by row: one row for each element, one column for each species.

## How to read an error

A call that the library rejects raises an R error of class `ricemath_combustion_error`.
R does not stop. The error has these parts:

- `kind`: for example `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`.
- `field`: the name of the input that is wrong.
- `reason`: what is wrong with it.

```r
e <- tryCatch(characteristic_velocity(1, 287, 3000),
  ricemath_combustion_error = function(e) e)
e$kind
e$field
```

## Functions

Each function also takes `single = TRUE` to calculate in single precision.
The function `library_version()` gives the version of the C library.
The solver functions also take `tol` (no unit) and `max_iter` (a count).


## Equilibrium example setup

These callbacks describe synthetic species. Run this setup before the examples below.

Inputs are species callbacks, row-major atom counts and element totals in mol for
solver calls; work-length calls take element and species counts. Temperature and
starting temperature are in K, pressure is a positive reference ratio, enthalpy/R
is in mol K and entropy/R in mol. Molar masses are in kg/mol. Gas species precede
pure phases; charges are integers and the electron index starts at zero.

Invalid inputs raise `ricemath_combustion_error`; temperatures must fit all species
data. Solvers can report singular constraints or nonconvergence. Callback failures
return NaN; no R exception crosses C.

```r
# Equilibrium example
library(ricemathcombustion)
sp <- list(list(t_low = 200, t_high = 6000, eval = function(kind, t) {
  c(3.5, 3.5, 3.5 * log(t), 3.5 * (1 - log(t)))[kind + 1L]
}))
phase <- function(g) list(t_low = 200, t_high = 6000, eval = function(kind, t) {
  c(0, 0, -g, g)[kind + 1L]
})
```


### equilibrium_condensed_work_len

**In plain words:** Tells you how much work memory to reserve for phase equilibrium.

```r
# Equilibrium example
cat(equilibrium_condensed_work_len(2, 3), "\n", sep = "")
```

```text
68
```

**Result:** A count of float values, not bytes. Inputs are element and species counts.

**Inputs and errors:** Use the setup, units and errors above.
**Options:** After the plain call, set `tol`, `max_iter` or `single = TRUE`. Counts only take `single`; workspace is automatic.

### equilibrium_condensed_tp

**In plain words:** Finds the gas and solid or liquid amounts at a given temperature and pressure.

```r
# Equilibrium example
cat(sprintf("%.6f\n", equilibrium_condensed_tp(lapply(c(0, 0, -1), phase), c(1, 0, 1, 0, 1, 0), c(2, 1), 2, 1000, 1)$n[3]))
```

```text
1.418023
```

**Result:** A list with mol amounts in `n`. Equilibrium results give `t` in K, `n_total` in mol and `iterations`. Derivatives give `cp_r`, `cv_r` in mol, `dlnv_dlnt`, `dlnv_dlnp`, `gamma` and `gamma_s` without units, and an `equilibrium` record. Sound speed is `value` in m/s.

**Inputs and errors:** Use the setup, units and errors above.
**Options:** After the plain call, set `tol`, `max_iter` or `single = TRUE`. Counts only take `single`; workspace is automatic.

### equilibrium_ions_work_len

**In plain words:** Tells you how much work memory to reserve for ion equilibrium.

```r
# Equilibrium example
cat(equilibrium_ions_work_len(1, 3), "\n", sep = "")
```

```text
54
```

**Result:** A count of float values, not bytes. Inputs are element and species counts.

**Inputs and errors:** Use the setup, units and errors above.
**Options:** After the plain call, set `tol`, `max_iter` or `single = TRUE`. Counts only take `single`; workspace is automatic.

### equilibrium_ions_tp

**In plain words:** Finds charged gas amounts while keeping total charge zero.

```r
# Equilibrium example
cat(sprintf("%.6f\n", equilibrium_ions_tp(lapply(c(0, 1, 0), phase), c(1, 1, 0), 2, c(0, 1, -1), 2, 1000, 1)$n[2]))
```

```text
1.037191
```

**Result:** A list with mol amounts in `n`. Equilibrium results give `t` in K, `n_total` in mol and `iterations`. Derivatives give `cp_r`, `cv_r` in mol, `dlnv_dlnt`, `dlnv_dlnp`, `gamma` and `gamma_s` without units, and an `equilibrium` record. Sound speed is `value` in m/s.

**Inputs and errors:** Use the setup, units and errors above.
**Options:** After the plain call, set `tol`, `max_iter` or `single = TRUE`. Counts only take `single`; workspace is automatic.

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

### characteristic_velocity

**In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

**More detail:** The result is chamber pressure times throat area divided by mass flow, expressed as a speed. The [characteristic velocity](https://en.wikipedia.org/wiki/Characteristic_velocity) formula assumes an ideal gas, fixed gamma and a chamber at rest. The implementation uses logarithms that retain small changes when gamma is close to one, but gamma must remain greater than one.

**How it fits:** Combine it with [thrust_coefficient](#thrust_coefficient) for thrust per mass flow; choose [rocket_frozen](#rocket_frozen) when heat capacity changes along the nozzle.

**Inputs:** `gamma`, above 1. `r_specific`, the gas constant for one kilogram, in J/(kg K), above 0. `t_c`, the chamber temperature in K, above 0.

**Result:** The characteristic velocity in m/s.

**It fails when:** an input is not finite or not in its range.

**Method:** It uses the closed-form relation for a gas with constant gamma.

**With uncertainty:** `characteristic_velocity_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `characteristic_velocity_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; r_specific > 0; t_c > 0). Unavailable: none inside the limits; a seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

### thrust_coefficient

**In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

**More detail:** The result adds the momentum contribution to the exit-minus-ambient pressure ratio times the area ratio. This is the [thrust coefficient](https://en.wikipedia.org/wiki/Thrust_coefficient) for the ideal constant-gamma nozzle relation. Multiply it by chamber pressure and throat area to obtain thrust in consistent units.

**How it fits:** Use [pressure_ratio_from_mach](#pressure_ratio_from_mach) and [area_ratio_from_mach](#area_ratio_from_mach) to supply compatible exit ratios; [characteristic_velocity](#characteristic_velocity) supplies the chamber factor.

**Inputs:** `gamma`, above 1. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. `ambient_pc`, the outside pressure divided by the chamber pressure, 0 or more. `area_ratio`, the exit area divided by the throat area, at least 1.

**Result:** The thrust coefficient, with no unit.

**It fails when:** an input is not finite or not in its range.

**Method:** It uses the closed-form relation, with a term for the outside pressure.

**With uncertainty:** `thrust_coefficient_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `thrust_coefficient_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; 0 < pe_pc <= 1; pa_pc finite and >= 0; area_ratio finite and >= 1). Unavailable: at pe_pc = 1 the slope is unbounded, so an input with a standard deviation above 0 there gives an unavailable output with the reason; elsewhere every seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

### exhaust_velocity

**In plain words:** Tells you how fast the gas leaves the nozzle.

**More detail:** The result converts the available drop in enthalpy into gas speed for an [isentropic flow](https://en.wikipedia.org/wiki/Isentropic_process) with fixed gamma. The formula takes the square root of twice the specific energy released by expansion. It evaluates the small pressure-dependent difference with an exponential-minus-one form to reduce cancellation near equal pressures.

**How it fits:** Get `pe_pc` from [pressure_ratio_from_mach](#pressure_ratio_from_mach); [rocket_frozen](#rocket_frozen) follows variable heat capacity instead.

**Inputs:** `gamma`, above 1. `r_specific` in J/(kg K), above 0. `t_c` in K, above 0. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1.

**Result:** The exit speed in m/s.

**It fails when:** an input is not finite or not in its range.

**Method:** It uses the closed-form relation for an ideal, smooth expansion.

**With uncertainty:** `exhaust_velocity_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `exhaust_velocity_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; r_specific > 0; t_c > 0; 0 < pe_pc <= 1). Unavailable: at pe_pc = 1 the slope is unbounded, so an input with a standard deviation above 0 there gives an unavailable output with the reason; elsewhere every seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

### area_ratio_from_mach

**In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

**More detail:** The result compares the local nozzle area with its sonic throat area. The [area–Mach relation](https://en.wikipedia.org/wiki/Isentropic_nozzle_flow) has its minimum at Mach one and gives different slow and fast flow states for an area above that minimum. This call evaluates the relation directly for your positive Mach number and fixed gamma.

**How it fits:** Use [mach_from_area_ratio](#mach_from_area_ratio) for the inverse with a chosen branch, then [pressure_ratio_from_mach](#pressure_ratio_from_mach) for the pressure.

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local area divided by the throat area.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

**Method:** It uses the closed-form area-Mach relation.

**With uncertainty:** `area_ratio_from_mach_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `area_ratio_from_mach_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; mach > 0). Unavailable: none inside the limits; a seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

### pressure_ratio_from_mach

**In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

**More detail:** The result is local static pressure divided by the chamber pressure for an [isentropic flow](https://en.wikipedia.org/wiki/Isentropic_process). It raises the temperature-ratio expression involving gamma and Mach squared to the pressure exponent. The implementation uses a logarithm-of-one-plus form to keep small changes when gamma is close to one.

**How it fits:** Pass the ratio to [exhaust_velocity](#exhaust_velocity) or [thrust_coefficient](#thrust_coefficient), using [area_ratio_from_mach](#area_ratio_from_mach) for the matching area.

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local pressure divided by the chamber pressure.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

**Method:** It uses the closed-form smooth-flow pressure relation.

**With uncertainty:** `pressure_ratio_from_mach_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `pressure_ratio_from_mach_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; mach > 0). Unavailable: none inside the limits; a seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

### mach_from_area_ratio

**In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

**More detail:** The result inverts the area–Mach relation on either the slower-than-sound or faster-than-sound branch. The [Illinois method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm) solves the logarithm of the area ratio after expanding the selected search bracket. Near area ratio one the inverse is sensitive to rounding; at exactly one the implementation returns Mach one directly.

**How it fits:** Use [area_ratio_from_mach](#area_ratio_from_mach) for a forward check, then [pressure_ratio_from_mach](#pressure_ratio_from_mach) for the corresponding exit pressure.

**Inputs:** `gamma`, above 1. `area_ratio`, at least 1. `supersonic`, true for the faster answer and false for the slower one.

**Result:** The Mach number. At area ratio 1 it is 1.

**It fails when:** an input is not valid, the search has no answer in its range, or the search does not finish.

**Method:** It solves the area-Mach relation for the branch that you choose.

**With uncertainty:** `mach_from_area_ratio_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `mach_from_area_ratio_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; area_ratio finite and >= 1; supersonic is a flag (not a real number)). Unavailable: at area_ratio = 1 the slope is unbounded, so an input with a standard deviation above 0 there gives an unavailable output with the reason; elsewhere every seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

### normal_shock

**In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

**More detail:** The result describes jumps across a front perpendicular to the incoming flow, with no reaction heat. The [normal-shock relations](https://en.wikipedia.org/wiki/Normal_shock_tables) conserve mass, momentum and energy for constant gamma and also report the loss of total pressure. Mach one is the zero-strength limit; below Mach one is outside this model.

**How it fits:** Use [mach_from_shock_pressure_ratio](#mach_from_shock_pressure_ratio) to invert a pressure jump, or [reflected_shock](#reflected_shock) when a shock reaches a closed wall.

**Inputs:** `gamma`, above 1. `mach`, the Mach number in front of the shock, at least 1.

**Result:** Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

**Method:** It uses the closed-form shock relations.

**With uncertainty:** `normal_shock_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `normal_shock_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; mach finite and >= 1). Unavailable: none inside the limits; a seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

### mach_from_shock_pressure_ratio

**In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

**More detail:** The result gives the incoming Mach number from the measured pressure jump. It algebraically inverts the [normal-shock relation](https://en.wikipedia.org/wiki/Normal_shock_tables) and takes the positive square root. A pressure ratio of one gives Mach one, and a pressure drop is outside the allowed input range.

**How it fits:** Pass its result to [normal_shock](#normal_shock) to get the remaining jump ratios.

**Inputs:** `gamma`, above 1. `p2_p1`, the pressure behind the shock divided by the pressure in front, at least 1.

**Result:** The Mach number in front of the shock.

**It fails when:** `gamma` or `p2_p1` is not finite or not in its range.

**Method:** It inverts the closed-form shock relation.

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

**With uncertainty:** `arrhenius_rate_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `arrhenius_rate_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (a > 0; b, ea_r finite; t > 0; result finite). Unavailable: none inside the limits; a seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

### reverse_rate_constant

**In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

**More detail:** The result multiplies the forward coefficient by the exponential of minus `ln_kc`. This is the [detailed-balance](https://en.wikipedia.org/wiki/Detailed_balance) relation between forward and reverse mass-action coefficients at equilibrium. The implementation checks that the computed reverse coefficient is finite, and both directions must use compatible concentration units.

**How it fits:** Get `kf` from [arrhenius_rate](#arrhenius_rate) and `ln_kc` from [reaction_ln_kc](#reaction_ln_kc); pass both coefficients to [rate_of_progress](#rate_of_progress).

**Inputs:** `kf`, the forward rate constant, 0 or more. `ln_kc`, the natural logarithm of the concentration equilibrium constant.

**Result:** The reverse rate constant.

**It fails when:** an input is not valid or the result is not finite.

**Method:** It divides the forward rate constant by the equilibrium constant.

**With uncertainty:** `reverse_rate_constant_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `reverse_rate_constant_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (kf finite and >= 0; ln_kc finite; result finite). Unavailable: none inside the limits; a seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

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

**With uncertainty:** `reflected_shock_u` takes one measured number (value, std_dev) for each input, in the order of the plain function; `reflected_shock_propagate` takes arrays and a correlation matrix. Warning: near_limit, with the input named, when an input plus or minus 2 standard deviations leaves its limits (gamma finite and > 1; mach finite and >= 1). Unavailable: none inside the limits; a seam is a corner and the result carries the larger std_dev. See [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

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

### equilibrium_newton_work_len

**In plain words:** Count Newton work values.

```r
# Equilibrium example
cat(equilibrium_newton_work_len(1, 1), "\n", sep = "")
```

```text
14
```

**Result:** A count of float values, not bytes. Inputs are element and species counts.

**Inputs and errors:** Use the setup, units and errors above.
**Options:** After the plain call, set `tol`, `max_iter` or `single = TRUE`. Counts only take `single`; workspace is automatic.

### equilibrium_derivatives_work_len

**In plain words:** Count derivative work values.

```r
# Equilibrium example
cat(equilibrium_derivatives_work_len(1, 1), "\n", sep = "")
```

```text
14
```

**Result:** A count of float values, not bytes. Inputs are element and species counts.

**Inputs and errors:** Use the setup, units and errors above.
**Options:** After the plain call, set `tol`, `max_iter` or `single = TRUE`. Counts only take `single`; workspace is automatic.

### equilibrium_newton_tp

**In plain words:** Solve at fixed temperature and pressure.

```r
# Equilibrium example
cat(sprintf("%.0f\n", equilibrium_newton_tp(sp, 1, 1, 1500, 1)$t))
```

```text
1500
```

**Result:** A list with mol amounts in `n`. Equilibrium results give `t` in K, `n_total` in mol and `iterations`. Derivatives give `cp_r`, `cv_r` in mol, `dlnv_dlnt`, `dlnv_dlnp`, `gamma` and `gamma_s` without units, and an `equilibrium` record. Sound speed is `value` in m/s.

**Inputs and errors:** Use the setup, units and errors above.
**Options:** After the plain call, set `tol`, `max_iter` or `single = TRUE`. Counts only take `single`; workspace is automatic.

### equilibrium_newton_hp

**In plain words:** Solve at fixed enthalpy and pressure.

```r
# Equilibrium example
cat(sprintf("%.0f\n", equilibrium_newton_hp(sp, 1, 1, 5250, 1, 1000)$t))
```

```text
1500
```

**Result:** A list with mol amounts in `n`. Equilibrium results give `t` in K, `n_total` in mol and `iterations`. Derivatives give `cp_r`, `cv_r` in mol, `dlnv_dlnt`, `dlnv_dlnp`, `gamma` and `gamma_s` without units, and an `equilibrium` record. Sound speed is `value` in m/s.

**Inputs and errors:** Use the setup, units and errors above.
**Options:** After the plain call, set `tol`, `max_iter` or `single = TRUE`. Counts only take `single`; workspace is automatic.

### equilibrium_newton_sp

**In plain words:** Solve at fixed entropy and pressure.

```r
# Equilibrium example
cat(sprintf("%.0f\n", equilibrium_newton_sp(sp, 1, 1, 3.5 * log(1500), 1, 1000)$t))
```

```text
1500
```

**Result:** A list with mol amounts in `n`. Equilibrium results give `t` in K, `n_total` in mol and `iterations`. Derivatives give `cp_r`, `cv_r` in mol, `dlnv_dlnt`, `dlnv_dlnp`, `gamma` and `gamma_s` without units, and an `equilibrium` record. Sound speed is `value` in m/s.

**Inputs and errors:** Use the setup, units and errors above.
**Options:** After the plain call, set `tol`, `max_iter` or `single = TRUE`. Counts only take `single`; workspace is automatic.

### equilibrium_derivatives

**In plain words:** Find heat capacity and sound gamma at equilibrium.

```r
# Equilibrium example
cat(sprintf("%.6f\n", equilibrium_derivatives(sp, 1, 1, 1500, 1)$gamma_s))
```

```text
1.400000
```

**Result:** A list with mol amounts in `n`. Equilibrium results give `t` in K, `n_total` in mol and `iterations`. Derivatives give `cp_r`, `cv_r` in mol, `dlnv_dlnt`, `dlnv_dlnp`, `gamma` and `gamma_s` without units, and an `equilibrium` record. Sound speed is `value` in m/s.

**Inputs and errors:** Use the setup, units and errors above.
**Options:** After the plain call, set `tol`, `max_iter` or `single = TRUE`. Counts only take `single`; workspace is automatic.

### equilibrium_sound_speed

**In plain words:** Find sound speed at equilibrium.

```r
# Equilibrium example
cat(sprintf("%.4f\n", equilibrium_sound_speed(sp, 1, 1, 1500, 1, .028)$value))
```

```text
789.6738
```

**Result:** A list with mol amounts in `n`. Equilibrium results give `t` in K, `n_total` in mol and `iterations`. Derivatives give `cp_r`, `cv_r` in mol, `dlnv_dlnt`, `dlnv_dlnp`, `gamma` and `gamma_s` without units, and an `equilibrium` record. Sound speed is `value` in m/s.

**Inputs and errors:** Use the setup, units and errors above.
**Options:** After the plain call, set `tol`, `max_iter` or `single = TRUE`. Counts only take `single`; workspace is automatic.

Not in this language: area_ratio_from_mach_ratio, arrhenius_rate_ratio, characteristic_velocity_ratio, cj_detonation_ratio, equivalence_ratio_ratio, exhaust_velocity_ratio, explosion_pressure_ratio_ratio, mach_from_area_ratio_ratio, mach_from_shock_pressure_ratio_ratio, normal_shock_ratio, pressure_ratio_from_mach_ratio, rate_of_progress_ratio, reverse_rate_constant_ratio, stoichiometric_ratio_ratio, thrust_coefficient_ratio

## Numbers with an uncertainty

Plain calls do not change. If you also have measurements with a standard deviation, give an object of the S3 class `uncertain` instead of a number, in any argument. The package only needs the class name and the accessors `nominal` and `std_dev`, and has no import of the class.

```r
plain <- area_ratio_from_mach(1.4, 2)
measured <- area_ratio_from_mach(1.4, uncertain(2, 0.1)) # mach = 2 +/- 0.1
```

The value of the uncertain result is the plain result. The result is made with the operators of your objects, so correlations are kept. Near a limit of an input (within 2 standard deviations) the call gives the result and a warning of class `ricemath_near_limit` that names the input. A field that is not available is `NA`, and `unavailable` gives the reason. A standard deviation that is negative, infinite or NaN is an error that names `std_dev`.

## Release notes

0.1.0: first version of the R package.

[Source folder](https://github.com/ricemath/ricemath-combustion/tree/main/r)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
