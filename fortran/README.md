# ricemath-combustion for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-combustion/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-combustion/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-combustion/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-combustion/blob/main/vb/README.md)

## In plain words

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle.

This package is for people who write Fortran. The module `ricemath_combustion` uses `iso_c_binding` to call the C library. You need no knowledge of Rust. The package holds no species data: you give the thermodynamic coefficients.

## Install

You need `gfortran` (Fortran 2018) and `fpm`, the Fortran package manager. You also need the C library `libricemath_combustion_capi` on your library path. Read the [C page](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) to build it.

Add the package to the `fpm.toml` of your program. The source folder is [fortran](https://github.com/ricemath/ricemath-combustion/tree/main/fortran):

```toml
[dependencies]
ricemath_combustion = { git = "https://github.com/ricemath/ricemath-combustion" }

[build]
link = ["ricemath_combustion_capi"]
```

Then build with `fpm build --flag "-L/path/to/the/library"`. At run time, set `LD_LIBRARY_PATH` to the folder of the library.

## Example

This program calculates a normal shock in air (`gamma` 1.4) at Mach 2. Then it asks for Mach 0.5, which is not valid, and reads the error.

```fortran
program example
  use, intrinsic :: iso_c_binding, only: c_int32_t
  use ricemath_combustion
  implicit none
  type(rm_shock) :: shock
  type(rm_error_detail) :: detail
  integer(c_int32_t) :: status

  status = rm_combustion_normal_shock(1.4d0, 2.0d0, shock, detail)
  print "(a,f0.4)", "pressure ratio: ", shock%p_ratio
  print "(a,f0.4)", "density ratio: ", shock%rho_ratio
  print "(a,f0.4)", "temperature ratio: ", shock%t_ratio

  status = rm_combustion_normal_shock(1.4d0, 0.5d0, shock, detail)
  print "(a,i0)", "status: ", status
  print "(a)", "kind: " // rm_error_kind_name(status)
end program example
```

Output:

```text
pressure ratio: 4.5000
density ratio: 2.6667
temperature ratio: 1.6875
status: 513
kind: invalid_input
```

## Errors

Each function returns an `integer(c_int32_t)` status. The status 0 means success. Any other value means the call failed. The program does not stop: you read the status and decide.

- `rm_error_kind_name(status)` gives the kind of the error as a word, for example `invalid_input`.
- `rm_error_text(status, detail)` gives one line with the kind, the name of the argument and a plain reason.
- `rm_error_kind(status)` gives the kind as a number.
- `detail` is an `rm_error_detail` that you pass to each call. The library fills its fields `field` and `reason` when a call fails.

## Functions

The Fortran name of each function is `rm_combustion_` and the name in its heading. Each function takes its inputs, then the result variable, then `detail`. The arrays are passed with their length. `rm_version()` gives the version of the C library.

### `area_ratio_from_mach`
**In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

- **Inputs:** `gamma`, above 1. `mach`, above 0.
- **Result:** The local area divided by the throat area.
- **It fails when:** `gamma` or `mach` is not finite or not in its range.

### `arrhenius_rate`
**In plain words:** Tells you how fast a reaction goes at a given temperature.

- **Inputs:** `a`, the rate factor, above 0. `b`, the temperature exponent. `ea_r`, the activation energy divided by R in K. `t`, the temperature in K, above 0.
- **Result:** The rate constant, in logarithmic form.
- **It fails when:** an input is not valid or the result is not finite.

### `characteristic_velocity`
**In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

- **Inputs:** `gamma`, above 1. `r_specific`, the gas constant for one kilogram, in J/(kg K), above 0. `t_c`, the chamber temperature in K, above 0.
- **Result:** The characteristic velocity in m/s.
- **It fails when:** an input is not finite or not in its range.

### `cj_detonation`
**In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

- **Inputs:** `gamma`, above 1, no unit. `q_rt`, the heat released divided by R times the start temperature, 0 or more, no unit.
- **Result:** Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave.
- **It fails when:** `gamma` or `q_rt` is not valid, or the result is not finite.

### `element_totals`
**In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

- **Inputs:** `formula`, the atoms of each element in each species (one row for each element, one column for each species). `n`, the moles of each species (0 or more). `b`, the output list for the totals.
- **Result:** The moles of atoms of each element, written into `b`.
- **It fails when:** `b` is empty, `n` has a bad number or the wrong size for `formula`, or a formula number is not finite.

### `equilibrium_hp`
**In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

- **Inputs:** `system`. `h_r`, the enthalpy divided by R in mole kelvin. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`.
- **Result:** The temperature, the total moles and the iterations. The moles are in `n`.
- **It fails when:** an input is not valid, `h_r` is outside the range of the data, or the inner solve fails.

### `equilibrium_sp`
**In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

- **Inputs:** `system`. `s_r`, the entropy divided by R. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`.
- **Result:** The temperature, the total moles and the iterations. The moles are in `n`.
- **It fails when:** an input is not valid, `s_r` is outside the range of the data, or the inner solve fails.

### `equilibrium_condensed_work_len`
**In plain words:** Tells you how much work space the condensed-phase equilibrium solve need. Ask it before you make the work list.

- **Inputs:** `elements`, the number of elements. `species`, the number of species.
- **Result:** The length that the `work` list must have.
- **It fails when:** it does not fail.

### `equilibrium_derivatives_work_len`
**In plain words:** Tells you how much work space the equilibrium derivative solves need. Ask it before you make the work list.

- **Inputs:** `elements`, the number of elements. `species`, the number of species.
- **Result:** The length that the `work` list must have.
- **It fails when:** it does not fail.

### `equilibrium_ions_work_len`
**In plain words:** Tells you how much work space the ion equilibrium solve need. Ask it before you make the work list.

- **Inputs:** `elements`, the number of elements. `species`, the number of species.
- **Result:** The length that the `work` list must have.
- **It fails when:** it does not fail.

### `equilibrium_newton_work_len`
**In plain words:** Tells you how much work space the Newton equilibrium solves need. Ask it before you make the work list.

- **Inputs:** `elements`, the number of elements. `species`, the number of species.
- **Result:** The length that the `work` list must have.
- **It fails when:** it does not fail.

### `equilibrium_tp`
**In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

- **Inputs:** `system`, the species and the atom totals. `t`, the temperature in K, inside every species range. `p_ratio`, the pressure divided by the data pressure, above 0. `options`, the iteration settings. `n`, the list that receives the moles of each species. `work`, the work list.
- **Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`.
- **It fails when:** an input or a list size is not valid, the temperature ranges do not overlap, the iteration does not settle in the limit, or the matrix cannot be solved.

### `equilibrium_work_len`
**In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

- **Inputs:** `elements`, the number of elements. `species`, the number of species.
- **Result:** The length that the `work` list must have.
- **It fails when:** it does not fail.

### `equivalence_ratio`
**In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

- **Inputs:** `valence`, `fuel` and `oxidizer` as for `stoichiometric_ratio`. `ratio`, the units of oxidizer for each unit of fuel in your mixture, above 0.
- **Result:** The equivalence ratio, with no unit.
- **It fails when:** the lists differ in length, a number is not finite, the fuel and oxidizer sums have the wrong sign, or `ratio` is not above 0.

### `exhaust_velocity`
**In plain words:** Tells you how fast the gas leaves the nozzle.

- **Inputs:** `gamma`, above 1. `r_specific` in J/(kg K), above 0. `t_c` in K, above 0. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1.
- **Result:** The exit speed in m/s.
- **It fails when:** an input is not finite or not in its range.

### `explosion_pressure_ratio`
**In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

- **Inputs:** `reactants` and `products`, the moles (equal lengths, totals above 0). `t_reactants` and `t_products`, the temperatures in K, above 0.
- **Result:** The final pressure divided by the start pressure, with no unit.
- **It fails when:** a list or a temperature is not valid, or the lists differ in length.

### `flame_temperature_hp`
**In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

- **Inputs:** `thermo`, the species. `reactants` and `products`, the moles of each species (0 or more, totals above 0). `t_reactants`, the start temperature in K, inside the common range.
- **Result:** The flame temperature in K.
- **It fails when:** an input is not valid, the species ranges do not overlap, the heat target is not reached in the range, or the search does not finish.

### `flame_temperature_hp_loss`
**In plain words:** Tells you how hot a flame gets at constant pressure when some heat leaves the flame.

- **Inputs:** As `flame_temperature_hp`, plus `heat_loss_r`, the heat removed divided by R in mole kelvin. A negative number adds heat.
- **Result:** The flame temperature in K.
- **It fails when:** an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps.

### `flame_temperature_uv`
**In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

- **Inputs:** `thermo`, the species. `reactants` and `products`, the moles. `t_reactants`, the start temperature in K, inside the common range.
- **Result:** The flame temperature in K.
- **It fails when:** an input is not valid, the species ranges do not overlap, the energy target is not reached in the range, or the search does not finish.

### `frozen_gamma`
**In plain words:** Tells you the gamma of a mixture at one temperature when its make-up stays fixed.

- **Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside every species range.
- **Result:** Gamma, with no unit.
- **It fails when:** `n` or `t` is not valid, or `t` is outside a species range.

### `frozen_sound_speed`
**In plain words:** Tells you how fast sound moves in a mixture whose make-up stays fixed.

- **Inputs:** `thermo`, the species. `n`, the moles. `molar_mass`, the mass of one mole of each species in kg/mol, above 0. `t`, the temperature in K.
- **Result:** The speed of sound in m/s.
- **It fails when:** `n`, `molar_mass` or `t` is not valid, or `t` is outside a species range.

### `mach_from_area_ratio`
**In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

- **Inputs:** `gamma`, above 1. `area_ratio`, at least 1. `supersonic`, true for the faster answer and false for the slower one.
- **Result:** The Mach number. At area ratio 1 it is 1.
- **It fails when:** an input is not valid, the search has no answer in its range, or the search does not finish.

### `mach_from_shock_pressure_ratio`
**In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

- **Inputs:** `gamma`, above 1. `p2_p1`, the pressure behind the shock divided by the pressure in front, at least 1.
- **Result:** The Mach number in front of the shock.
- **It fails when:** `gamma` or `p2_p1` is not finite or not in its range.

### `mixture_cp_r`
**In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

- **Inputs:** `thermo`, the species. `n`, the moles of each species (0 or more, total above 0). `t`, the temperature in K, above 0 and inside the range of each species.
- **Result:** The heat capacity divided by R, in the unit of `n` (moles).
- **It fails when:** `n` has the wrong length or a bad number, `t` is not valid, or `t` is outside the range of a species.

### `mixture_h_r`
**In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

- **Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species.
- **Result:** The enthalpy divided by R, in mole kelvin.
- **It fails when:** `n` is not valid, `t` is not valid, or `t` is outside a species range.

### `mixture_s_r`
**In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

- **Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K. `p_ratio`, the pressure divided by the pressure of the species data, above 0, no unit.
- **Result:** The entropy divided by R, with the term for the mixing of the species.
- **It fails when:** `n`, `t` or `p_ratio` is not valid, or `t` is outside a species range.

### `mixture_u_r`
**In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

- **Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species.
- **Result:** The internal energy divided by R, in mole kelvin.
- **It fails when:** `n` or `t` is not valid, or `t` is outside a species range.

### `normal_shock`
**In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

- **Inputs:** `gamma`, above 1. `mach`, the Mach number in front of the shock, at least 1.
- **Result:** Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure.
- **It fails when:** `gamma` or `mach` is not finite or not in its range.

### `preheat_temperature_hp`
**In plain words:** Tells you how warm you must heat the reactants to reach a flame temperature that you want.

- **Inputs:** `thermo`, the species. `reactants` and `products`, the moles. `t_flame`, the wanted flame temperature in K, inside every species range.
- **Result:** The start temperature of the reactants in K.
- **It fails when:** an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps.

### `pressure_ratio_from_mach`
**In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

- **Inputs:** `gamma`, above 1. `mach`, above 0.
- **Result:** The local pressure divided by the chamber pressure.
- **It fails when:** `gamma` or `mach` is not finite or not in its range.

### `rate_of_progress`
**In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

- **Inputs:** `kf` and `kr`, the forward and reverse rate constants. `conc`, the concentrations (0 or more). `nu`, the signed coefficients, one for each concentration.
- **Result:** The net rate.
- **It fails when:** an input is not valid, the lists differ in length, or the result is not finite.

### `reaction_cp_r`
**In plain words:** Tells you how the heat of a reaction changes when the temperature rises.

- **Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K.
- **Result:** The reaction heat capacity divided by R.
- **It fails when:** `nu` or `t` is not valid, or `t` is outside a species range.

### `reaction_h_r`
**In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

- **Inputs:** `thermo`, the species. `nu`, the coefficient of each species (negative for reactants, positive for products). `t`, the temperature in K, inside the range of every species.
- **Result:** The reaction enthalpy divided by R, in K.
- **It fails when:** `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range.

### `reaction_ln_kc`
**In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

- **Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K. `p_ref`, the reference pressure in Pa, above 0.
- **Result:** The natural logarithm of the concentration equilibrium constant.
- **It fails when:** `nu`, `p_ref` or `t` is not valid, or `t` is outside a species range.

### `reaction_ln_kp`
**In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

- **Inputs:** `thermo`, the species. `nu`, the coefficient of each species (negative for reactants). `t`, the temperature in K, inside the range of every species.
- **Result:** The natural logarithm of the equilibrium constant, with no unit.
- **It fails when:** `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range.

### `reaction_s_r`
**In plain words:** Tells you how much the disorder of the energy changes in a reaction.

- **Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K.
- **Result:** The reaction entropy divided by R.
- **It fails when:** `nu` or `t` is not valid, or `t` is outside a species range.

### `reverse_rate_constant`
**In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

- **Inputs:** `kf`, the forward rate constant, 0 or more. `ln_kc`, the natural logarithm of the concentration equilibrium constant.
- **Result:** The reverse rate constant.
- **It fails when:** an input is not valid or the result is not finite.

### `rocket_frozen`
**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.

- **Inputs:** `thermo`, the species. `n`, the moles in the chamber. `molar_mass` in kg/mol. `t_c`, the chamber temperature in K. `pc_pe`, the chamber pressure divided by the exit pressure, above 1.
- **Result:** A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s).
- **It fails when:** an input is not valid, a temperature is outside a species range, or an inner search fails.

### `rocket_shifting`
**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.

- **Inputs:** `system`. `molar_mass` in kg/mol. `h_r`, the reactant enthalpy divided by R in mole kelvin. `pc_ratio`, the chamber pressure divided by the data pressure. `pc_pe`, the chamber pressure divided by the exit pressure, above 1. `options`. `n` and `work` as for `equilibrium_tp`.
- **Result:** A rocket result, as for `rocket_frozen`. The exit moles are in `n`.
- **It fails when:** an input is not valid, an equilibrium solve fails, or the throat search fails.

### `solve_dense`
**In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

- **Inputs:** `n`, the number of equations, at least 1. `a`, the `n` by `n` numbers, row by row. `b`, the `n` right-hand numbers.
- **Result:** Nothing. The answer replaces `b`.
- **It fails when:** a size is wrong, a number is not finite, or the matrix is singular (has no single answer).

### `stoichiometric_ratio`
**In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

- **Inputs:** `valence`, the signed charge number of each element. `fuel` and `oxidizer`, the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass).
- **Result:** The units of oxidizer for each unit of fuel.
- **It fails when:** the lists differ in length, a number is not finite, or the fuel and oxidizer sums have the wrong sign.

### `temperature_from_enthalpy`
**In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

- **Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `h_r`, the enthalpy divided by R in mole kelvin. It must lie between the values at the two ends of the common temperature range.
- **Result:** The temperature in K.
- **It fails when:** `n` or `h_r` is not valid, the species ranges do not overlap, `h_r` is outside the range, or the search does not finish in 200 steps.

### `temperature_from_entropy`
**In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

- **Inputs:** `thermo`, the species. `n`, the moles. `s_r`, the entropy divided by R. `p_ratio`, the new pressure divided by the data pressure, above 0, no unit.
- **Result:** The temperature in K.
- **It fails when:** an input is not valid, the species ranges do not overlap, `s_r` is outside the range, or the search does not finish in 200 steps.

### `thrust_coefficient`
**In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

- **Inputs:** `gamma`, above 1. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. `ambient_pc`, the outside pressure divided by the chamber pressure, 0 or more. `area_ratio`, the exit area divided by the throat area, at least 1.
- **Result:** The thrust coefficient, with no unit.
- **It fails when:** an input is not finite or not in its range.

## Numbers with an uncertainty

More in the [guide](https://github.com/ricemath/ricemath-combustion/blob/main/docs/guide/numbers-with-an-uncertainty.md).

This section is for a caller who has measured inputs. A plain call does not change. The module
`ricemath_combustion_uncertain` re-exports the plain module and gives each plain function a
generic name that is the same; the plain function stays a specific procedure of it. Each input is
one `measured(value, std_dev)`, in the order of the plain function.

```fortran
use ricemath_combustion_uncertain
type(measured_result) :: r
! plain call
status = rm_combustion_characteristic_velocity(1.4_c_double, 287.0_c_double, 3000.0_c_double, cstar, detail)
! uncertain call
status = rm_combustion_characteristic_velocity(measured(1.4_c_double, 0.0_c_double), &
    measured(287.0_c_double, 0.0_c_double), measured(3000.0_c_double, 20.0_c_double), r, detail)
print "(a)", rm_note_image(r)
```

`std_dev` 0 is an exact input. `r%value` has the same bits as the plain result and `r%gradient`
holds the derivatives. The optional last argument `corr` is the correlation matrix. A `std_dev` that
is negative, infinite or NaN gives an error that names `std_dev`. A function with several outputs
(`cj_detonation`, `reflected_shock`, `normal_shock`) takes an array of `measured_result`.

Read the note with `r%note`, `rm_note_kind(r)`, `rm_note_input(r)` and `rm_note_text(r)`. Kind
1, near_limit: an input is within 2 standard deviations of its limit; the result is complete and
the status is 0. Kind 2, unavailable: value and `std_dev` are NaN, and the text gives the reason.
Plain calls do not change.

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-combustion/blob/main/CHANGELOG.md) has the other languages.

- **Unreleased:** the Fortran module `ricemath_combustion` is new. It binds each function of the C library.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-combustion/issues). The package calls the C library of the Rust crate [ricemath-combustion](https://crates.io/crates/ricemath-combustion). The licence is `MIT OR Apache-2.0`. The source is in the [fortran folder](https://github.com/ricemath/ricemath-combustion/tree/main/fortran).

## Equilibrium, derivative, shock and finite-area functions

The module also binds `rm_combustion_equilibrium_condensed_tp`, `rm_combustion_equilibrium_derivatives`, `rm_combustion_equilibrium_ions_tp`, `rm_combustion_equilibrium_newton_tp`, `rm_combustion_equilibrium_newton_hp`, `rm_combustion_equilibrium_newton_sp`, `rm_combustion_equilibrium_sound_speed`, `rm_combustion_reflected_shock`, `rm_combustion_rocket_finite_area` and `rm_combustion_rocket_finite_area_with_options`. The result types are `rm_equilibrium_derivatives`, `rm_reflected_shock`, `rm_combustor_state` and `rm_finite_area_rocket`. Only the double precision forms are bound. The test `fortran/test/check_functions.f90` compares `reflected_shock` with `tests/data/reflected_shock.tsv` and checks that bad input returns a status. The equilibrium functions need caller thermo callbacks; they are bound and checked for bad input only, and not yet compared with their reference tables.

The test `fortran/test/check_tables.f90` compares `equilibrium_newton_tp`, `equilibrium_newton_hp`, `equilibrium_newton_sp`, `equilibrium_derivatives`, `equilibrium_sound_speed` and `rocket_finite_area` with `tests/data/equilibrium_newton.tsv`, `tests/data/equilibrium_derivatives.tsv` and `tests/data/rocket_finite_area.tsv` at the tolerance of the Rust tests. It builds a NASA 7 thermo callback from the species table of the tests folder. The ions and condensed functions are tested for bad input only.

## Technical notes

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
