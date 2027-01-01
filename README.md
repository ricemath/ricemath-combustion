# ricemath-combustion

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-combustion/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-combustion/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-combustion/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-combustion/blob/main/vb/README.md)

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle. Engineers who design engines, burners and rockets use it. Students and researchers use it too. For example, you can ask: "If I burn hydrogen in oxygen at a set pressure, how hot is the flame, and how much water is in it?" You give the library the data of each gas. The library does the sums and gives you the answer.

**Words to know:**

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

The model covers gas-phase equilibrium, flames with fixed composition and ideal rocket expansion from a chamber at rest.
It does not cover condensed phases (liquids and solids), ions, transport properties or chemical kinetics.

Key facts about the crate:

- `no_std`: the crate works without the standard library.
- No allocation: you supply the output slices and the work slices.
- No unsafe code with the default features.
- Each function accepts `f32` or `f64`.
- The same bits on every platform: all transcendental operations use `libm`.
- You supply the species coefficients and the composition. The crate contains no species database.

## Install

Run this command:

```sh
cargo add ricemath-combustion
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-combustion = "0.1"
```

For `no_std`, use `ricemath-combustion = { version = "0.1", default-features = false }`.

To turn on the optional `simd` feature, use:

```toml
ricemath-combustion = { version = "0.1", features = ["simd"] }
```

With `std`, this feature enables AVX2 on supported x86-64 processors and NEON on ARM64.
It applies to `batch::nasa7_cp_r_batch` and `batch::nasa7_h_rt_batch`, for `f32` and `f64`.
On x86-64 the AVX2 batch is faster than the scalar loop in the measured rows (see `docs/benchmarks.md`).
Other targets, and builds without `std`, use the scalar kernel.
Batch results have the same bits as the scalar results.
Each lane keeps the scalar operation order. No fused multiply-add is used.
The feature is off by default. It permits unsafe code only in the SIMD modules.
See `docs/benchmarks.md` for measured timings and the command to repeat them.

- Supported Rust versions: 1.85 or newer (Rust edition 2024).
- Supported platforms: any platform that Rust supports, with or without the standard library. The Rust crate has two dependencies: `libm` for elementary functions and `ricemath-core` for shared measured-number types and the numeric trait used by `Float`.
- Import the functions from the crate root. Example:

```rust,ignore
use ricemath_combustion::{
    Nasa7, mixture_h_r, temperature_from_enthalpy,
};
```

Other languages use the same library. The Python package is `pyrmathcombustion` on PyPI (`pip install pyrmathcombustion`). The JavaScript package is `@ricemath/combustion` on npm (`npm install @ricemath/combustion`). Install the Perl module with `cpanm Math::RiceMath::Combustion`; see [the Perl install guide](docs/perl.md). The Go module is on proxy.golang.org (`go get ricemath.com/combustion@v0.1.2`). Build the C, MATLAB and Octave, and Excel parts from a checkout; their install steps are in the linked guides. Use the links in the Languages line above.

[Worked examples](docs/pages/examples.md) show common combustion calculations.

## Quick start

The first program gets a result. It makes one synthetic species, calculates its enthalpy divided by the gas constant, and then gets the temperature back.
The coefficients and temperature bounds are synthetic inputs. They are not data for a real substance.
Each program runs in a function that returns `Result<(), Error>`. [Its test](https://github.com/ricemath/ricemath-combustion/blob/main/tests/doc_examples.rs) runs it and compares the printed result.

```rust
use ricemath_combustion::{
    Error, Nasa7, mixture_h_r, temperature_from_enthalpy,
};

fn main() -> Result<(), Error> {
    let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
    let moles = [1.0];
    let h_r = mixture_h_r(&species, &moles, 1800.0)?;
    let temperature = temperature_from_enthalpy(&species, &moles, h_r)?;
    println!("H/R = {h_r:.2} mol K, T = {temperature:.3} K");
    Ok(())
}
```

Printed result:

```text
H/R = 5910.00 mol K, T = 1800.000 K
```

The second program shows an error. The middle temperature is below the low temperature, so `Nasa7::new` gives an error.
Your code can match the variant of `Error`.

```rust
use ricemath_combustion::{Error, Nasa7};

fn main() -> Result<(), Error> {
    let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
    // The middle temperature is below the low temperature.
    match Nasa7::new(1000.0_f64, 200.0, 6000.0, c, c) {
        Ok(_) => println!("species made"),
        Err(Error::InvalidInput { name, .. }) => {
            println!("bad input: {name}");
        }
        Err(other) => return Err(other),
    }
    Ok(())
}
```

Printed result:

```text
bad input: t_mid
```

## Functions

Each function has a section with the plain words, the call, the inputs, the result, the errors, an example and the method.
The list below is the index. Each name links to its section.
Each function accepts `f32` or `f64`: use the same type for all numbers in one call.
A guide for each task is in the [guide index](https://github.com/ricemath/ricemath-combustion/blob/main/docs/guide/index.md).
The specs in [the spec folder](https://github.com/ricemath/ricemath-combustion/blob/main/spec/) hold the contracts and the checks of each function.
Units: temperatures are in K, amounts in mol, molar masses in kg/mol and `r_specific` in J/(kg K).
Mixture `H/R` and `U/R` are in mol K. `Cp/R` and `S/R` are in mol. Pressure ratios and area ratios have no unit.
`p_ratio` is a pressure divided by the pressure of the species data.

- [`Nasa7::new`](#nasa7new): Builds the heat data of one species from the 7-term NASA numbers.
- [`Nasa9::new`](#nasa9new): Builds the heat data of one species from the 9-term NASA numbers.
- [`System::new`](#systemnew): Groups the species, their atoms and the total amount of each atom.
- [`Options::validate`](#optionsvalidate): Checks the settings of an iterative function before you run it.
- [`mixture_cp_r`](#mixture_cp_r): Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure.
- [`mixture_h_r`](#mixture_h_r): Tells you how much heat energy a gas mixture holds at constant pressure.
- [`mixture_s_r`](#mixture_s_r): Tells you the entropy of a gas mixture.
- [`temperature_from_enthalpy`](#temperature_from_enthalpy): Tells you the temperature of a mixture when you know how much heat energy it holds.
- [`temperature_from_entropy`](#temperature_from_entropy): Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure.
- [`element_totals`](#element_totals): Counts how many atoms of each element are in a mixture.
- [`stoichiometric_ratio`](#stoichiometric_ratio): Tells you how much oxidizer a fuel needs to burn completely.
- [`equivalence_ratio`](#equivalence_ratio): Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1).
- [`reaction_h_r`](#reaction_h_r): Tells you how much heat a reaction gives or takes.
- [`reaction_ln_kp`](#reaction_ln_kp): Tells you which side of a reaction the balance favors.
- [`mixture_u_r`](#mixture_u_r): Tells you how much heat energy a gas holds in a closed box of fixed size.
- [`flame_temperature_hp`](#flame_temperature_hp): Tells you how hot a flame gets at constant pressure when you know the burnt gases.
- [`flame_temperature_uv`](#flame_temperature_uv): Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases.
- [`explosion_pressure_ratio`](#explosion_pressure_ratio): Tells you how many times the pressure rises when a mixture burns in a closed vessel.
- [`flame_temperature_hp_loss`](#flame_temperature_hp_loss): Tells you how hot a flame gets at constant pressure when some heat leaves the flame.
- [`preheat_temperature_hp`](#preheat_temperature_hp): Tells you how warm you must heat the reactants to reach a flame temperature that you want.
- [`cj_detonation`](#cj_detonation): Tells you how a detonation wave moves through a gas.
- [`equilibrium_work_len`](#equilibrium_work_len): Tells you how much work space the equilibrium functions need.
- [`equilibrium_tp`](#equilibrium_tp): Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.
- [`equilibrium_hp`](#equilibrium_hp): Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure.
- [`equilibrium_sp`](#equilibrium_sp): Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.
- [`solve_dense`](#solve_dense): Solves a small set of linear equations.
- [`characteristic_velocity`](#characteristic_velocity): Tells you how well a rocket chamber turns heat into thrust.
- [`thrust_coefficient`](#thrust_coefficient): Tells you how much a nozzle multiplies the chamber pressure into thrust.
- [`exhaust_velocity`](#exhaust_velocity): Tells you how fast the gas leaves the nozzle.
- [`area_ratio_from_mach`](#area_ratio_from_mach): Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.
- [`pressure_ratio_from_mach`](#pressure_ratio_from_mach): Tells you how far the pressure drops in a nozzle at a given Mach number.
- [`mach_from_area_ratio`](#mach_from_area_ratio): Tells you the Mach number at a place in the nozzle when you know its area.
- [`normal_shock`](#normal_shock): Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.
- [`mach_from_shock_pressure_ratio`](#mach_from_shock_pressure_ratio): Tells you how fast a shock moves when you know how much it raises the pressure.
- [`frozen_gamma`](#frozen_gamma): Tells you the gamma of a mixture at one temperature when its make-up stays fixed.
- [`frozen_sound_speed`](#frozen_sound_speed): Tells you how fast sound moves in a mixture whose make-up stays fixed.
- [`rocket_frozen`](#rocket_frozen): Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands.
- [`rocket_shifting`](#rocket_shifting): Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium.
- [`reaction_s_r`](#reaction_s_r): Tells you how much the disorder of the energy changes in a reaction.
- [`reaction_cp_r`](#reaction_cp_r): Tells you how the heat of a reaction changes when the temperature rises.
- [`reaction_ln_kc`](#reaction_ln_kc): Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.
- [`arrhenius_rate`](#arrhenius_rate): Tells you how fast a reaction goes at a given temperature.
- [`reverse_rate_constant`](#reverse_rate_constant): Tells you how fast a reaction runs backward when you know its forward speed and its balance.
- [`rate_of_progress`](#rate_of_progress): Tells you how fast a reaction moves forward, net of the backward movement.

The crate root also exports `GAS_CONSTANT` (in J/(mol K)), `VERSION` (the package version string), the trait `Float` (generic arithmetic and `libm` operations for `f32` and `f64`) and the trait `Thermo`.
`Equilibrium::new` and `Rocket::from_array` make result values.

### `Nasa7::new`

- **In plain words:** Builds the heat data of one species from the 7-term NASA numbers. You need it before you can use any mixture function with that species. The library holds no species data. You supply the numbers.

- **Call:**

```rust,ignore
pub fn new(
    t_low: T,
    t_mid: T,
    t_high: T,
    low: [T; 7],
    high: [T; 7],
) -> Result<Self, Error>
```

- **Inputs:**

  - `t_low`: type `T`; unit K. `t_low`, `t_mid`, `t_high` in kelvin (K), with 0 < `t_low` < `t_mid` < `t_high`. Limits: 0 < `t_low` < `t_mid` < `t_high`.
  - `t_mid`: type `T`; unit K. `t_low`, `t_mid`, `t_high` in kelvin (K), with 0 < `t_low` < `t_mid` < `t_high`. Limits: 0 < `t_low` < `t_mid` < `t_high`.
  - `t_high`: type `T`; unit K. `t_low`, `t_mid`, `t_high` in kelvin (K), with 0 < `t_low` < `t_mid` < `t_high`. Limits: 0 < `t_low` < `t_mid` < `t_high`.
  - `low`: type `[T; 7]`; unit none. `low` and `high` are two lists of 7 finite numbers, with no unit. Limits: none given.
  - `high`: type `[T; 7]`; unit none. `low` and `high` are two lists of 7 finite numbers, with no unit. Limits: none given.

- **Result:** `Result<Self, Error>`. A species object that you can use in all mixture, reaction, flame and equilibrium functions.
  **Type `Nasa7<T>`:** one species with 7-term data. It has no public fields. Through the trait `Thermo`, its methods `t_range` (K), `cp_r`, `h_rt`, `s_r` and `g_rt` (no unit) give the heat data at a temperature.
- **Errors:**
  - `Error::InvalidInput`: a temperature is not finite or not in rising order, or a number is not finite. Correct the argument that the message names.
- **Example:**

```rust
use ricemath_combustion::{Error, Nasa7, Thermo};
let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
let (low, high) = species[0].t_range();
println!("valid from {low} K to {high} K");
Ok::<(), Error>(())
```

Printed result:

```text
valid from 200 K to 6000 K
```

- **Method:** It stores the numbers for two temperature intervals; it does not check that the two intervals join smoothly.

### `Nasa9::new`

- **In plain words:** Builds the heat data of one species from the 9-term NASA numbers. Use it when your data has 9 numbers for each temperature interval and not 7.

- **Call:**

```rust,ignore
pub fn new(bounds: &[T], coefficients: &[[T; 9]]) -> Result<Self, Error>
```

- **Inputs:**

  - `bounds`: type `&[T]`; unit K. `bounds`, a rising list of temperatures in K, all above 0. Limits: above 0.
  - `coefficients`: type `&[[T; 9]]`; unit none. `coefficients`, one list of 9 finite numbers for each interval. Limits: none given.

- **Result:** `Result<Self, Error>`. A species object with the same use as the one from `Nasa7::new`.
  **Type `Nasa9<T>`:** one species with 9-term data in one to three intervals. It has no public fields. It has the same `Thermo` methods as `Nasa7`.
- **Errors:**
  - `Error::InvalidInput`: a bound is not finite, not above 0 or not rising, the number of intervals is not 1 to 3, or a number is not finite. Correct the argument that the message names.
- **Example:**

```rust
use ricemath_combustion::{Error, Nasa9, Thermo};
let c = [0.0, 0.0, 3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
let species = Nasa9::new(&[200.0_f64, 6000.0], &[c])?;
println!("cp/R at 1000 K = {:.3}", species.cp_r(1000.0)?);
Ok::<(), Error>(())
```

Printed result:

```text
cp/R at 1000 K = 3.500
```

- **Method:** It stores the intervals and picks the interval of the temperature when you ask for a value.

### `System::new`

- **In plain words:** Groups the species, their atoms and the total amount of each atom. You need it for the equilibrium and rocket functions.

- **Call:**

```rust,ignore
pub fn new(
    thermo: &'a [S],
    formula: &'a [T],
    b: &'a [T],
) -> Result<Self, Error>
```

- **Inputs:**

  - `thermo`: type `&'a [S]`; unit none. `thermo`, the list of species, not empty. Limits: none given.
  - `formula`: type `&'a [T]`; unit none. `formula`, the number of atoms of each element in each species, row by row for each element. Limits: none given.
  - `b`: type `&'a [T]`; unit none. `b`, the total moles of each element, not empty and not negative. Limits: none given.

- **Result:** `Result<Self, Error>`. A system object that the equilibrium functions read.
  **Type `System<T, S>`:** the species, the formula matrix and the element totals of an equilibrium problem. It has no public fields. Its methods `thermo`, `formula`, `b`, `elements` and `species` give back what you supplied and the counts.
- **Errors:**
  - `Error::InvalidInput`: a list is empty, a size does not match, or a number is not valid. Correct the argument that the message names.
- **Example:**

```rust
use ricemath_combustion::{Error, Nasa7, System};
let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?; 2];
let formula = [2.0, 1.0];
let b = [2.0];
let system = System::new(&species, &formula, &b)?;
println!(
    "{} elements, {} species",
    system.elements(),
    system.species()
);
Ok::<(), Error>(())
```

Printed result:

```text
1 elements, 2 species
```

- **Method:** It checks the sizes and the numbers and then keeps views of your lists.

### `Options::validate`

- **In plain words:** Checks the settings of an iterative function before you run it. Use it to find a wrong setting early.

- **Call:**

```rust,ignore
pub fn validate(&self) -> Result<(), Error>
```

- **Inputs:**

This function takes no input.

- **Result:** `Result<(), Error>`. Nothing when the settings are good.
  **Type `Options<T>`:** the settings of an equilibrium solve. Its field `tol` is the step tolerance (finite, above 0, below 1). Its field `max_iter` is the step limit of one solve (at least 1, default 200). `Options::default` gives the default values.
- **Errors:**
  - `Error::InvalidInput`: `tol` is not finite or not between 0 and 1, or `max_iter` is 0. Correct the argument that the message names.
- **Example:**

```rust
use ricemath_combustion::{Error, Options};
let mut options = Options::<f64>::default();
options.validate()?;
println!("default settings: valid");
options.max_iter = 0;
println!("max_iter = 0: {}", options.validate().unwrap_err());
Ok::<(), Error>(())
```

Printed result:

```text
default settings: valid
max_iter = 0: invalid input max_iter: must be at least 1
```

- **Method:** It tests each setting against its limit.

### `mixture_cp_r`

- **In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

- **Call:**

```rust,ignore
pub fn mixture_cp_r<T: Float, S: Thermo<T>>(
    thermo: &[S],
    n: &[T],
    t: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. `thermo`, the species. Limits: none given.
  - `n`: type `&[T]`; unit mol. `n`, the moles of each species (0 or more, total above 0). Limits: above 0); 0 or more.
  - `t`: type `T`; unit K. `t`, the temperature in K, above 0 and inside the range of each species. Limits: above 0 and inside the range of each species; inside the range of each species.

- **Result:** `Result<T, Error>`. The heat capacity divided by R, in the unit of `n` (moles).
- **Errors:**
  - `Error::InvalidInput`: `n` has the wrong length or a bad number, `t` is not valid, or `t` is outside the range of a species. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::{Error, Nasa7, mixture_cp_r};
let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
let n = [1.0];
println!("Cp/R = {:.4} mol", mixture_cp_r(&species, &n, 1500.0)?);
Ok::<(), Error>(())
```

Printed result:

```text
Cp/R = 4.2500 mol
```

- **Method:** It adds the heat capacity of each species, weighted by its moles.

### `mixture_h_r`

- **In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

- **Call:**

```rust,ignore
pub fn mixture_h_r<T: Float, S: Thermo<T>>(
    thermo: &[S],
    n: &[T],
    t: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. `thermo`, the species. Limits: none given.
  - `n`: type `&[T]`; unit mol. `n`, the moles (0 or more, total above 0). Limits: above 0); 0 or more.
  - `t`: type `T`; unit K. `t`, the temperature in K, inside the range of each species. Limits: inside the range of each species.

- **Result:** `Result<T, Error>`. The enthalpy divided by R, in mole kelvin.
- **Errors:**
  - `Error::InvalidInput`: `n` is not valid, `t` is not valid, or `t` is outside a species range. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::{Error, Nasa7, mixture_h_r};
let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
let n = [1.0];
println!("H/R = {:.2} mol K", mixture_h_r(&species, &n, 1500.0)?);
Ok::<(), Error>(())
```

Printed result:

```text
H/R = 4612.50 mol K
```

- **Method:** It adds the enthalpy of each species, weighted by its moles.

### `mixture_s_r`

- **In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

- **Call:**

```rust,ignore
pub fn mixture_s_r<T: Float, S: Thermo<T>>(
    thermo: &[S],
    n: &[T],
    t: T,
    p_ratio: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. `thermo`, the species. Limits: none given.
  - `n`: type `&[T]`; unit mol. `n`, the moles (0 or more, total above 0). Limits: above 0); 0 or more.
  - `t`: type `T`; unit K. `t`, the temperature in K. Limits: none given.
  - `p_ratio`: type `T`; unit none. `p_ratio`, the pressure divided by the pressure of the species data, above 0, no unit. Limits: above 0.

- **Result:** `Result<T, Error>`. The entropy divided by R, with the term for the mixing of the species.
- **Errors:**
  - `Error::InvalidInput`: `n`, `t` or `p_ratio` is not valid, or `t` is outside a species range. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::{Error, Nasa7, mixture_s_r};
let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
let n = [1.0];
println!("S/R = {:.4} mol", mixture_s_r(&species, &n, 1500.0, 1.0)?);
Ok::<(), Error>(())
```

Printed result:

```text
S/R = 30.3463 mol
```

- **Method:** It adds the entropy of each species, the mixing term and the pressure term.

### `temperature_from_enthalpy`

- **In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

- **Call:**

```rust,ignore
pub fn temperature_from_enthalpy<T: Float, S: Thermo<T>>(
    thermo: &[S],
    n: &[T],
    h_r: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. `thermo`, the species. Limits: none given.
  - `n`: type `&[T]`; unit mol. `n`, the moles (0 or more, total above 0). Limits: above 0); 0 or more.
  - `h_r`: type `T`; unit mol K. `h_r`, the enthalpy divided by R in mole kelvin. Limits: none given.

- **Result:** `Result<T, Error>`. The temperature in K.
- **Errors:**
  - `Error::InvalidInput`: `n` or `h_r` is not valid, the species ranges do not overlap, `h_r` is outside the range, or the search does not finish in 200 steps. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
  - `Error::NoConvergence`: The search does not finish in its step limit.. Check the target value, or raise `max_iter` where the function takes options.
- **Example:**

```rust
use ricemath_combustion::{Error, Nasa7, temperature_from_enthalpy};
let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
let n = [1.0];
let t = temperature_from_enthalpy(&species, &n, 3500.0)?;
println!("T = {t:.3} K");
Ok::<(), Error>(())
```

Printed result:

```text
T = 1234.076 K
```

- **Method:** It searches the temperature range with a bracketing root search.

### `temperature_from_entropy`

- **In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

- **Call:**

```rust,ignore
pub fn temperature_from_entropy<T: Float, S: Thermo<T>>(
    thermo: &[S],
    n: &[T],
    s_r: T,
    p_ratio: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. `thermo`, the species. Limits: none given.
  - `n`: type `&[T]`; unit mol. `n`, the moles. Limits: none given.
  - `s_r`: type `T`; unit mol. `s_r`, the entropy divided by R. Limits: none given.
  - `p_ratio`: type `T`; unit none. `p_ratio`, the new pressure divided by the data pressure, above 0, no unit. Limits: above 0.

- **Result:** `Result<T, Error>`. The temperature in K.
- **Errors:**
  - `Error::InvalidInput`: an input is not valid, the species ranges do not overlap, `s_r` is outside the range, or the search does not finish in 200 steps. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
  - `Error::NoConvergence`: The search does not finish in its step limit.. Check the target value, or raise `max_iter` where the function takes options.
- **Example:**

```rust
use ricemath_combustion::{Error, Nasa7, temperature_from_entropy};
let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
let n = [1.0];
let t = temperature_from_entropy(&species, &n, 30.0, 1.0)?;
println!("T = {t:.3} K");
Ok::<(), Error>(())
```

Printed result:

```text
T = 1381.834 K
```

- **Method:** It searches the temperature range with a bracketing root search.

### `element_totals`

- **In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

- **Call:**

```rust,ignore
pub fn element_totals<T: Float>(
    formula: &[T],
    n: &[T],
    b: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `formula`: type `&[T]`; unit none. `formula`, the atoms of each element in each species (one row for each element, one column for each species). Limits: none given.
  - `n`: type `&[T]`; unit mol. `n`, the moles of each species (0 or more). Limits: 0 or more.
  - `b`: type `&mut [T]`; unit none. `b`, the output list for the totals. Limits: none given.

- **Result:** `Result<(), Error>`. The moles of atoms of each element, written into `b`.
- **Errors:**
  - `Error::InvalidInput`: `b` is empty, `n` has a bad number or the wrong size for `formula`, or a formula number is not finite. Correct the argument that the message names.
- **Example:**

```rust
use ricemath_combustion::{Error, element_totals};
let formula = [2.0, 1.0, 0.0, 1.0, 1.0, 1.0]; // 2 elements x 3 species
let n = [1.0, 2.0, 0.5];
let mut b = [0.0; 2];
element_totals(&formula, &n, &mut b)?;
println!("element moles = {b:?}");
Ok::<(), Error>(())
```

Printed result:

```text
element moles = [4.0, 3.5]
```

- **Method:** It multiplies the formula matrix by the moles.

### `stoichiometric_ratio`

- **In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

- **Call:**

```rust,ignore
pub fn stoichiometric_ratio<T: Float>(
    valence: &[T],
    fuel: &[T],
    oxidizer: &[T],
) -> Result<T, Error>
```

- **Inputs:**

  - `valence`: type `&[T]`; unit none. `valence`, the signed charge number of each element. Limits: none given.
  - `fuel`: type `&[T]`; unit none. `fuel` and `oxidizer`, the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass). Limits: none given.
  - `oxidizer`: type `&[T]`; unit none. `fuel` and `oxidizer`, the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass). Limits: none given.

- **Result:** `Result<T, Error>`. The units of oxidizer for each unit of fuel.
- **Errors:**
  - `Error::InvalidInput`: the lists differ in length, a number is not finite, or the fuel and oxidizer sums have the wrong sign. Correct the argument that the message names.
- **Example:**

```rust
use ricemath_combustion::{Error, stoichiometric_ratio};
let valence = [4.0, 1.0, -2.0]; // C, H, O
let fuel = [1.0, 4.0, 0.0]; // CH4
let oxidizer = [0.0, 0.0, 2.0]; // O2
println!(
    "{} mol O2 for 1 mol CH4",
    stoichiometric_ratio(&valence, &fuel, &oxidizer)?
);
Ok::<(), Error>(())
```

Printed result:

```text
2 mol O2 for 1 mol CH4
```

- **Method:** It divides the valence sum of the fuel by the valence sum of the oxidizer.

### `equivalence_ratio`

- **In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

- **Call:**

```rust,ignore
pub fn equivalence_ratio<T: Float>(
    valence: &[T],
    fuel: &[T],
    oxidizer: &[T],
    ratio: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `valence`: type `&[T]`; unit none. `valence`, `fuel` and `oxidizer` as for `stoichiometric_ratio`. Limits: none given.
  - `fuel`: type `&[T]`; unit none. `valence`, `fuel` and `oxidizer` as for `stoichiometric_ratio`. Limits: none given.
  - `oxidizer`: type `&[T]`; unit none. `valence`, `fuel` and `oxidizer` as for `stoichiometric_ratio`. Limits: none given.
  - `ratio`: type `T`; unit none. `ratio`, the units of oxidizer for each unit of fuel in your mixture, above 0. Limits: above 0.

- **Result:** `Result<T, Error>`. The equivalence ratio, with no unit.
- **Errors:**
  - `Error::InvalidInput`: the lists differ in length, a number is not finite, the fuel and oxidizer sums have the wrong sign, or `ratio` is not above 0. Correct the argument that the message names.
- **Example:**

```rust
use ricemath_combustion::{Error, equivalence_ratio};
let valence = [4.0, 1.0, -2.0]; // C, H, O
let fuel = [1.0, 4.0, 0.0]; // CH4
let oxidizer = [0.0, 0.0, 2.0]; // O2
println!(
    "phi = {}",
    equivalence_ratio(&valence, &fuel, &oxidizer, 4.0)?
);
Ok::<(), Error>(())
```

Printed result:

```text
phi = 0.5
```

- **Method:** It divides the stoichiometric ratio by your ratio.

### `reaction_h_r`

- **In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

- **Call:**

```rust,ignore
pub fn reaction_h_r<T: Float, S: Thermo<T>>(
    thermo: &[S],
    nu: &[T],
    t: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. `thermo`, the species. Limits: none given.
  - `nu`: type `&[T]`; unit none. `nu`, the coefficient of each species (negative for reactants, positive for products). Limits: none given.
  - `t`: type `T`; unit K. `t`, the temperature in K, inside the range of every species. Limits: inside the range of every species.

- **Result:** `Result<T, Error>`. The reaction enthalpy divided by R, in K.
- **Errors:**
  - `Error::InvalidInput`: `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::{Error, Nasa7, reaction_h_r};
let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
let species = [
    Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
    Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
];
println!(
    "dH/R = {:.1} K",
    reaction_h_r(&species, &[-1.0, 1.0], 1000.0)?
);
Ok::<(), Error>(())
```

Printed result:

```text
dH/R = -2000.0 K
```

- **Method:** It adds the enthalpy of each species, weighted by its coefficient.

### `reaction_ln_kp`

- **In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

- **Call:**

```rust,ignore
pub fn reaction_ln_kp<T: Float, S: Thermo<T>>(
    thermo: &[S],
    nu: &[T],
    t: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. `thermo`, the species. Limits: none given.
  - `nu`: type `&[T]`; unit none. `nu`, the coefficient of each species (negative for reactants). Limits: none given.
  - `t`: type `T`; unit K. `t`, the temperature in K, inside the range of every species. Limits: inside the range of every species.

- **Result:** `Result<T, Error>`. The natural logarithm of the equilibrium constant, with no unit.
- **Errors:**
  - `Error::InvalidInput`: `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::{Error, Nasa7, reaction_ln_kp};
let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
let species = [
    Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
    Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
];
println!(
    "ln Kp = {:.4}",
    reaction_ln_kp(&species, &[-1.0, 1.0], 1000.0)?
);
Ok::<(), Error>(())
```

Printed result:

```text
ln Kp = 2.0000
```

- **Method:** It adds the free energy of each species, weighted by its coefficient, and changes the sign.

### `mixture_u_r`

- **In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

- **Call:**

```rust,ignore
pub fn mixture_u_r<T: Float, S: Thermo<T>>(
    thermo: &[S],
    n: &[T],
    t: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. `thermo`, the species. Limits: none given.
  - `n`: type `&[T]`; unit mol. `n`, the moles (0 or more, total above 0). Limits: above 0); 0 or more.
  - `t`: type `T`; unit K. `t`, the temperature in K, inside the range of each species. Limits: inside the range of each species.

- **Result:** `Result<T, Error>`. The internal energy divided by R, in mole kelvin.
- **Errors:**
  - `Error::InvalidInput`: `n` or `t` is not valid, or `t` is outside a species range. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::{Error, Nasa7, mixture_u_r};
let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
let n = [1.0];
println!("U/R = {:.2} mol K", mixture_u_r(&species, &n, 1500.0)?);
Ok::<(), Error>(())
```

Printed result:

```text
U/R = 3112.50 mol K
```

- **Method:** It takes the enthalpy and subtracts the moles times the temperature.

### `flame_temperature_hp`

- **In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

- **Call:**

```rust,ignore
pub fn flame_temperature_hp<T: Float, S: Thermo<T>>(
    thermo: &[S],
    reactants: &[T],
    t_reactants: T,
    products: &[T],
) -> Result<T, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. `thermo`, the species. Limits: none given.
  - `reactants`: type `&[T]`; unit mol. `reactants` and `products`, the moles of each species (0 or more, totals above 0). Limits: above 0); 0 or more.
  - `t_reactants`: type `T`; unit K. `t_reactants`, the start temperature in K, inside the common range. Limits: inside the common range.
  - `products`: type `&[T]`; unit mol. `reactants` and `products`, the moles of each species (0 or more, totals above 0). Limits: above 0); 0 or more.

- **Result:** `Result<T, Error>`. The flame temperature in K.
- **Errors:**
  - `Error::InvalidInput`: an input is not valid, the species ranges do not overlap, the heat target is not reached in the range, or the search does not finish. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
  - `Error::NoConvergence`: The search does not finish in its step limit.. Check the target value, or raise `max_iter` where the function takes options.
- **Example:**

```rust
use ricemath_combustion::{Error, Nasa7, flame_temperature_hp};
let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
let species = [
    Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
    Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
];
let reactants = [1.0, 0.0];
let products = [0.0, 1.0];
let t = flame_temperature_hp(&species, &reactants, 300.0, &products)?;
println!("T = {t:.2} K");
Ok::<(), Error>(())
```

Printed result:

```text
T = 871.43 K
```

- **Method:** It finds the temperature at which the products hold the heat energy of the reactants.

### `flame_temperature_uv`

- **In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

- **Call:**

```rust,ignore
pub fn flame_temperature_uv<T: Float, S: Thermo<T>>(
    thermo: &[S],
    reactants: &[T],
    t_reactants: T,
    products: &[T],
) -> Result<T, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. `thermo`, the species. Limits: none given.
  - `reactants`: type `&[T]`; unit mol. `reactants` and `products`, the moles. Limits: none given.
  - `t_reactants`: type `T`; unit K. `t_reactants`, the start temperature in K, inside the common range. Limits: inside the common range.
  - `products`: type `&[T]`; unit mol. `reactants` and `products`, the moles. Limits: none given.

- **Result:** `Result<T, Error>`. The flame temperature in K.
- **Errors:**
  - `Error::InvalidInput`: an input is not valid, the species ranges do not overlap, the energy target is not reached in the range, or the search does not finish. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
  - `Error::NoConvergence`: The search does not finish in its step limit.. Check the target value, or raise `max_iter` where the function takes options.
- **Example:**

```rust
use ricemath_combustion::{Error, Nasa7, flame_temperature_uv};
let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
let species = [
    Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
    Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
];
let reactants = [1.0, 0.0];
let products = [0.0, 1.0];
let t = flame_temperature_uv(&species, &reactants, 300.0, &products)?;
println!("T = {t:.2} K");
Ok::<(), Error>(())
```

Printed result:

```text
T = 1100.00 K
```

- **Method:** It finds the temperature at which the products hold the internal energy of the reactants.

### `explosion_pressure_ratio`

- **In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

- **Call:**

```rust,ignore
pub fn explosion_pressure_ratio<T: Float>(
    reactants: &[T],
    t_reactants: T,
    products: &[T],
    t_products: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `reactants`: type `&[T]`; unit mol. `reactants` and `products`, the moles (equal lengths, totals above 0). Limits: above 0).
  - `t_reactants`: type `T`; unit K. `t_reactants` and `t_products`, the temperatures in K, above 0. Limits: above 0.
  - `products`: type `&[T]`; unit mol. `reactants` and `products`, the moles (equal lengths, totals above 0). Limits: above 0).
  - `t_products`: type `T`; unit K. `t_reactants` and `t_products`, the temperatures in K, above 0. Limits: above 0.

- **Result:** `Result<T, Error>`. The final pressure divided by the start pressure, with no unit.
- **Errors:**
  - `Error::InvalidInput`: a list or a temperature is not valid, or the lists differ in length. Correct the argument that the message names.
- **Example:**

```rust
use ricemath_combustion::{Error, explosion_pressure_ratio};
let ratio = explosion_pressure_ratio(
    &[1.0, 2.0],
    300.0,
    &[2.0, 1.0],
    2400.0,
)?;
println!("p2/p1 = {ratio:.3}");
Ok::<(), Error>(())
```

Printed result:

```text
p2/p1 = 8.000
```

- **Method:** It uses the ideal gas law for the total moles and the temperatures.

### `flame_temperature_hp_loss`

- **In plain words:** Tells you how hot a flame gets at constant pressure when some heat leaves the flame.

- **Call:**

```rust,ignore
pub fn flame_temperature_hp_loss<T: Float, S: Thermo<T>>(
    thermo: &[S],
    reactants: &[T],
    t_reactants: T,
    products: &[T],
    heat_loss_r: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. As `flame_temperature_hp`, plus `heat_loss_r`, the heat removed divided by R in mole kelvin. A negative number adds heat. Limits: none given.
  - `reactants`: type `&[T]`; unit mol. As `flame_temperature_hp`, plus `heat_loss_r`, the heat removed divided by R in mole kelvin. A negative number adds heat. Limits: none given.
  - `t_reactants`: type `T`; unit K. As `flame_temperature_hp`, plus `heat_loss_r`, the heat removed divided by R in mole kelvin. A negative number adds heat. Limits: none given.
  - `products`: type `&[T]`; unit mol. As `flame_temperature_hp`, plus `heat_loss_r`, the heat removed divided by R in mole kelvin. A negative number adds heat. Limits: none given.
  - `heat_loss_r`: type `T`; unit mol K. As `flame_temperature_hp`, plus `heat_loss_r`, the heat removed divided by R in mole kelvin. A negative number adds heat. Limits: none given.

- **Result:** `Result<T, Error>`. The flame temperature in K.
- **Errors:**
  - `Error::InvalidInput`: an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
  - `Error::NoConvergence`: The search does not finish in its step limit.. Check the target value, or raise `max_iter` where the function takes options.
- **Example:**

```rust
use ricemath_combustion::flame::flame_temperature_hp_loss;
use ricemath_combustion::{Error, Nasa7};
let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
let species = [
    Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
    Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
];
let reactants = [1.0, 0.0];
let products = [0.0, 1.0];
let t = flame_temperature_hp_loss(
    &species, &reactants, 300.0, &products, 500.0,
)?;
println!("T = {t:.2} K");
Ok::<(), Error>(())
```

Printed result:

```text
T = 728.57 K
```

- **Method:** It finds the temperature at which the products hold the heat of the reactants minus the loss.

### `preheat_temperature_hp`

- **In plain words:** Tells you how warm you must heat the reactants to reach a flame temperature that you want.

- **Call:**

```rust,ignore
pub fn preheat_temperature_hp<T: Float, S: Thermo<T>>(
    thermo: &[S],
    reactants: &[T],
    products: &[T],
    t_flame: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. `thermo`, the species. Limits: none given.
  - `reactants`: type `&[T]`; unit mol. `reactants` and `products`, the moles. Limits: none given.
  - `products`: type `&[T]`; unit mol. `reactants` and `products`, the moles. Limits: none given.
  - `t_flame`: type `T`; unit K. `t_flame`, the wanted flame temperature in K, inside every species range. Limits: inside every species range.

- **Result:** `Result<T, Error>`. The start temperature of the reactants in K.
- **Errors:**
  - `Error::InvalidInput`: an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
  - `Error::NoConvergence`: The search does not finish in its step limit.. Check the target value, or raise `max_iter` where the function takes options.
- **Example:**

```rust
use ricemath_combustion::flame::preheat_temperature_hp;
use ricemath_combustion::{Error, Nasa7};
let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
let species = [
    Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
    Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
];
let reactants = [1.0, 0.0];
let products = [0.0, 1.0];
let t = preheat_temperature_hp(
    &species, &reactants, &products, 1200.0,
)?;
println!("preheat = {t:.2} K");
Ok::<(), Error>(())
```

Printed result:

```text
preheat = 628.57 K
```

- **Method:** It computes the heat of the products and searches for the reactant temperature with that heat.

### `cj_detonation`

- **In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

- **Call:**

```rust,ignore
pub fn cj_detonation<T: Float>(
    gamma: T,
    q_rt: T,
) -> Result<[T; 4], Error>
```

- **Inputs:**

  - `gamma`: type `T`; unit none. `gamma`, above 1, no unit. Limits: none given.
  - `q_rt`: type `T`; unit none. `q_rt`, the heat released divided by R times the start temperature, 0 or more, no unit. Limits: 0 or more.

- **Result:** `Result<[T; 4], Error>`. Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave.
- **Errors:**
  - `Error::InvalidInput`: `gamma` or `q_rt` is not valid, or the result is not finite. Correct the argument that the message names.
- **Example:**

```rust
use ricemath_combustion::Error;
use ricemath_combustion::flame::cj_detonation;
let r = cj_detonation(1.2_f64, 5.0)?;
println!("{r:.4?}");
Ok::<(), Error>(())
```

Printed result:

```text
[2.3419, 3.4460, 1.5915, 2.1652]
```

- **Method:** It uses the closed-form Chapman-Jouguet relations for a gas with one constant gamma.

### `equilibrium_work_len`

- **In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

- **Call:**

```rust,ignore
pub fn equilibrium_work_len(elements: usize, species: usize) -> usize
```

- **Inputs:**

  - `elements`: type `usize`; unit none. `elements`, the number of elements. Limits: none given.
  - `species`: type `usize`; unit none. `species`, the number of species. Limits: none given.

- **Result:** `usize`. The length that the `work` list must have.
- **Errors:**
  - `Error::InvalidInput`: it does not fail. Correct the argument that the message names.
- **Example:**

```rust
use ricemath_combustion::{Error, Nasa7, System, equilibrium_work_len};
let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?; 2];
let system = System::new(&species, &[2.0, 1.0], &[2.0])?;
println!(
    "{} values",
    equilibrium_work_len(system.elements(), system.species())
);
Ok::<(), Error>(())
```

Printed result:

```text
10 values
```

- **Method:** It computes the size of the matrix and the vectors that the solver uses.

### `equilibrium_tp`

- **In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

- **Call:**

```rust,ignore
pub fn equilibrium_tp<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    t: T,
    p_ratio: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Equilibrium<T>, Error>
```

- **Inputs:**

  - `system`: type `&System`; unit none. `system`, the species and the atom totals. Limits: none given.
  - `t`: type `T`; unit K. `t`, the temperature in K, inside every species range. Limits: inside every species range.
  - `p_ratio`: type `T`; unit none. `p_ratio`, the pressure divided by the data pressure, above 0. Limits: above 0.
  - `options`: type `&Options`; unit none. `options`, the iteration settings. Limits: none given.
  - `n`: type `&mut [T]`; unit mol. `n`, the list that receives the moles of each species. Limits: none given.
  - `work`: type `&mut [T]`; unit none. `work`, the work list. Limits: none given.

- **Result:** `Result<Equilibrium<T>, Error>`. The temperature, the total moles and the number of iterations. The moles of each species are in `n`.
  **Type `Equilibrium<T>`:** the result of an equilibrium solve. Its field `t` is the temperature in K. Its field `n_total` is the total moles of the gas, in mol. Its field `iterations` is the count of steps (a `u32`). The solver writes the moles of each species into `n`.
- **Errors:**
  - `Error::InvalidInput`: an input or a list size is not valid, the temperature ranges do not overlap, the iteration does not settle in the limit, or the matrix cannot be solved. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::{
    Error, Nasa7, Options, System, equilibrium_tp,
};
let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?; 2];
let formula = [2.0, 1.0];
let b = [2.0];
let system = System::new(&species, &formula, &b)?;
let mut n = [0.0; 2];
let mut work = [0.0; 10];
let r = equilibrium_tp(
    &system,
    1000.0,
    1.0,
    &Options::default(),
    &mut n,
    &mut work,
)?;
println!("T = {} K, total = {} mol, n = {n:?}", r.t, r.n_total);
Ok::<(), Error>(())
```

Printed result:

```text
T = 1000 K, total = 1.999999999999906 mol, n = [9.508584346747816e-14, 1.999999999999811]
```

- **Method:** It minimizes the free energy of the gas with Newton steps, and keeps the atom totals fixed.

### `equilibrium_hp`

- **In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

- **Call:**

```rust,ignore
pub fn equilibrium_hp<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    h_r: T,
    p_ratio: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Equilibrium<T>, Error>
```

- **Inputs:**

  - `system`: type `&System`; unit none. `system`. Limits: none given.
  - `h_r`: type `T`; unit mol K. `h_r`, the enthalpy divided by R in mole kelvin. Limits: none given.
  - `p_ratio`: type `T`; unit none. `p_ratio`, the pressure ratio, above 0. Limits: above 0.
  - `options`: type `&Options`; unit none. `options`. Limits: none given.
  - `n`: type `&mut [T]`; unit mol. `n` and `work` as for `equilibrium_tp`. Limits: none given.
  - `work`: type `&mut [T]`; unit none. `n` and `work` as for `equilibrium_tp`. Limits: none given.

- **Result:** `Result<Equilibrium<T>, Error>`. The temperature, the total moles and the iterations. The moles are in `n`.
- **Errors:**
  - `Error::InvalidInput`: an input is not valid, `h_r` is outside the range of the data, or the inner solve fails. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::{
    Error, Nasa7, Options, System, equilibrium_hp, mixture_h_r,
};
let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?; 2];
let formula = [2.0, 1.0];
let b = [2.0];
let system = System::new(&species, &formula, &b)?;
let mut n = [0.0; 2];
let mut work = [0.0; 10];
let h_r = mixture_h_r(&species, &[1.0, 0.0], 1500.0)?;
let r = equilibrium_hp(
    &system,
    h_r,
    1.0,
    &Options::default(),
    &mut n,
    &mut work,
)?;
println!("T = {:.3} K, total = {:.4} mol", r.t, r.n_total);
Ok::<(), Error>(())
```

Printed result:

```text
T = 750.000 K, total = 2.0000 mol
```

- **Method:** It searches the temperature at which the equilibrium mixture holds the given enthalpy.

### `equilibrium_sp`

- **In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

- **Call:**

```rust,ignore
pub fn equilibrium_sp<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    s_r: T,
    p_ratio: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Equilibrium<T>, Error>
```

- **Inputs:**

  - `system`: type `&System`; unit none. `system`. Limits: none given.
  - `s_r`: type `T`; unit mol. `s_r`, the entropy divided by R. Limits: none given.
  - `p_ratio`: type `T`; unit none. `p_ratio`, the pressure ratio, above 0. Limits: above 0.
  - `options`: type `&Options`; unit none. `options`. Limits: none given.
  - `n`: type `&mut [T]`; unit mol. `n` and `work` as for `equilibrium_tp`. Limits: none given.
  - `work`: type `&mut [T]`; unit none. `n` and `work` as for `equilibrium_tp`. Limits: none given.

- **Result:** `Result<Equilibrium<T>, Error>`. The temperature, the total moles and the iterations. The moles are in `n`.
- **Errors:**
  - `Error::InvalidInput`: an input is not valid, `s_r` is outside the range of the data, or the inner solve fails. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::{
    Error, Nasa7, Options, System, equilibrium_sp, equilibrium_tp,
    mixture_s_r,
};
let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?; 2];
let formula = [2.0, 1.0];
let b = [2.0];
let system = System::new(&species, &formula, &b)?;
let mut n = [0.0; 2];
let mut work = [0.0; 10];
let options = Options::default();
equilibrium_tp(&system, 1500.0, 1.0, &options, &mut n, &mut work)?;
let s_r = mixture_s_r(&species, &n, 1500.0, 1.0)?;
let r = equilibrium_sp(
    &system,
    s_r,
    1.0,
    &Options::default(),
    &mut n,
    &mut work,
)?;
println!("T = {:.3} K, total = {:.4} mol", r.t, r.n_total);
Ok::<(), Error>(())
```

Printed result:

```text
T = 1500.000 K, total = 2.0000 mol
```

- **Method:** It searches the temperature at which the equilibrium mixture has the given entropy.

### `solve_dense`

- **In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

- **Call:**

```rust,ignore
pub fn solve_dense<T: Float>(
    n: usize,
    a: &mut [T],
    b: &mut [T],
) -> Result<(), Error>
```

- **Inputs:**

  - `n`: type `usize`; unit mol. `n`, the number of equations, at least 1. Limits: at least 1.
  - `a`: type `&mut [T]`; unit none. `a`, the `n` by `n` numbers, row by row. Limits: none given.
  - `b`: type `&mut [T]`; unit none. `b`, the `n` right-hand numbers. Limits: none given.

- **Result:** `Result<(), Error>`. Nothing. The answer replaces `b`.
- **Errors:**
  - `Error::InvalidInput`: a size is wrong, a number is not finite, or the matrix is singular (has no single answer). Correct the argument that the message names.
  - `Error::Singular`: The matrix has a zero pivot.. Check that the equations are independent.
- **Example:**

```rust
use ricemath_combustion::{Error, solve_dense};
let mut a = [2.0_f64, 1.0, 1.0, 3.0]; // row by row
let mut b = [3.0, 5.0];
solve_dense(2, &mut a, &mut b)?;
println!("x = {b:.4?}");
Ok::<(), Error>(())
```

Printed result:

```text
x = [0.8000, 1.4000]
```

- **Method:** Gaussian elimination with partial pivoting.

### `characteristic_velocity`

- **In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

- **Call:**

```rust,ignore
pub fn characteristic_velocity<T: Float>(
    gamma: T,
    r_specific: T,
    t_c: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `gamma`: type `T`; unit none. `gamma`, above 1. Limits: none given.
  - `r_specific`: type `T`; unit J/(kg K). `r_specific`, the gas constant for one kilogram, in J/(kg K), above 0. Limits: above 0.
  - `t_c`: type `T`; unit K. `t_c`, the chamber temperature in K, above 0. Limits: above 0.

- **Result:** `Result<T, Error>`. The characteristic velocity in m/s.
- **Errors:**
  - `Error::InvalidInput`: an input is not finite or not in its range. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::{Error, characteristic_velocity};
let c = characteristic_velocity(1.2_f64, 350.0, 3200.0)?;
println!("c* = {c:.2} m/s");
Ok::<(), Error>(())
```

Printed result:

```text
c* = 1631.84 m/s
```

- **Method:** It uses the closed-form relation for a gas with constant gamma.

### `thrust_coefficient`

- **In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

- **Call:**

```rust,ignore
pub fn thrust_coefficient<T: Float>(
    gamma: T,
    pe_pc: T,
    ambient_pc: T,
    area_ratio: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `gamma`: type `T`; unit none. `gamma`, above 1. Limits: none given.
  - `pe_pc`: type `T`; unit none. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. Limits: above 0 and at most 1.
  - `ambient_pc`: type `T`; unit none. `ambient_pc`, the outside pressure divided by the chamber pressure, 0 or more. Limits: 0 or more; outside pressure divided by the chamber pressure.
  - `area_ratio`: type `T`; unit none. `area_ratio`, the exit area divided by the throat area, at least 1. Limits: at least 1.

- **Result:** `Result<T, Error>`. The thrust coefficient, with no unit.
- **Errors:**
  - `Error::InvalidInput`: an input is not finite or not in its range. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::{Error, thrust_coefficient};
let cf = thrust_coefficient(1.2_f64, 0.02, 0.01, 10.0)?;
println!("Cf = {cf:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
Cf = 1.6549
```

- **Method:** It uses the closed-form relation, with a term for the outside pressure.

### `exhaust_velocity`

- **In plain words:** Tells you how fast the gas leaves the nozzle.

- **Call:**

```rust,ignore
pub fn exhaust_velocity<T: Float>(
    gamma: T,
    r_specific: T,
    t_c: T,
    pe_pc: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `gamma`: type `T`; unit none. `gamma`, above 1. Limits: none given.
  - `r_specific`: type `T`; unit J/(kg K). `r_specific` in J/(kg K), above 0. Limits: above 0.
  - `t_c`: type `T`; unit K. `t_c` in K, above 0. Limits: above 0.
  - `pe_pc`: type `T`; unit none. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. Limits: above 0 and at most 1.

- **Result:** `Result<T, Error>`. The exit speed in m/s.
- **Errors:**
  - `Error::InvalidInput`: an input is not finite or not in its range. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::{Error, exhaust_velocity};
let v = exhaust_velocity(1.2_f64, 350.0, 3200.0, 0.02)?;
println!("ve = {v:.2} m/s");
Ok::<(), Error>(())
```

Printed result:

```text
ve = 2537.27 m/s
```

- **Method:** It uses the closed-form relation for an ideal, smooth expansion.

### `area_ratio_from_mach`

- **In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

- **Call:**

```rust,ignore
pub fn area_ratio_from_mach<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `gamma`: type `T`; unit none. `gamma`, above 1. Limits: none given.
  - `mach`: type `T`; unit none. `mach`, above 0. Limits: above 0.

- **Result:** `Result<T, Error>`. The local area divided by the throat area.
- **Errors:**
  - `Error::InvalidInput`: `gamma` or `mach` is not finite or not in its range. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::{Error, area_ratio_from_mach};
let a = area_ratio_from_mach(1.2_f64, 2.5)?;
println!("A/At = {a:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
A/At = 3.4205
```

- **Method:** It uses the closed-form area-Mach relation.

### `pressure_ratio_from_mach`

- **In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

- **Call:**

```rust,ignore
pub fn pressure_ratio_from_mach<T: Float>(
    gamma: T,
    mach: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `gamma`: type `T`; unit none. `gamma`, above 1. Limits: none given.
  - `mach`: type `T`; unit none. `mach`, above 0. Limits: above 0.

- **Result:** `Result<T, Error>`. The local pressure divided by the chamber pressure.
- **Errors:**
  - `Error::InvalidInput`: `gamma` or `mach` is not finite or not in its range. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::{Error, pressure_ratio_from_mach};
let p = pressure_ratio_from_mach(1.2_f64, 2.5)?;
println!("p/pc = {p:.5}");
Ok::<(), Error>(())
```

Printed result:

```text
p/pc = 0.05431
```

- **Method:** It uses the closed-form smooth-flow pressure relation.

### `mach_from_area_ratio`

- **In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

- **Call:**

```rust,ignore
pub fn mach_from_area_ratio<T: Float>(
    gamma: T,
    area_ratio: T,
    supersonic: bool,
) -> Result<T, Error>
```

- **Inputs:**

  - `gamma`: type `T`; unit none. `gamma`, above 1. Limits: none given.
  - `area_ratio`: type `T`; unit none. `area_ratio`, at least 1. Limits: at least 1.
  - `supersonic`: type `bool`; unit none. `supersonic`, true for the faster answer and false for the slower one. Limits: none given.

- **Result:** `Result<T, Error>`. The Mach number. At area ratio 1 it is 1.
- **Errors:**
  - `Error::InvalidInput`: an input is not valid, the search has no answer in its range, or the search does not finish. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
  - `Error::NoConvergence`: The search does not finish in its step limit.. Check the target value, or raise `max_iter` where the function takes options.
- **Example:**

```rust
use ricemath_combustion::{Error, mach_from_area_ratio};
let m = mach_from_area_ratio(1.2_f64, 4.0, true)?;
println!("Mach = {m:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
Mach = 2.6194
```

- **Method:** It solves the area-Mach relation for the branch that you choose.

### `normal_shock`

- **In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

- **Call:**

```rust,ignore
pub fn normal_shock<T: Float>(
    gamma: T,
    mach: T,
) -> Result<[T; 5], Error>
```

- **Inputs:**

  - `gamma`: type `T`; unit none. `gamma`, above 1. Limits: none given.
  - `mach`: type `T`; unit none. `mach`, the Mach number in front of the shock, at least 1. Limits: at least 1.

- **Result:** `Result<[T; 5], Error>`. Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure.
- **Errors:**
  - `Error::InvalidInput`: `gamma` or `mach` is not finite or not in its range. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::Error;
use ricemath_combustion::rocket_gamma::normal_shock;
let s = normal_shock(1.4_f64, 2.0)?;
println!("{s:.4?}");
Ok::<(), Error>(())
```

Printed result:

```text
[0.5774, 4.5000, 2.6667, 1.6875, 0.7209]
```

- **Method:** It uses the closed-form shock relations.

### `mach_from_shock_pressure_ratio`

- **In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

- **Call:**

```rust,ignore
pub fn mach_from_shock_pressure_ratio<T: Float>(
    gamma: T,
    p2_p1: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `gamma`: type `T`; unit none. `gamma`, above 1. Limits: none given.
  - `p2_p1`: type `T`; unit front. `p2_p1`, the pressure behind the shock divided by the pressure in front, at least 1. Limits: at least 1.

- **Result:** `Result<T, Error>`. The Mach number in front of the shock.
- **Errors:**
  - `Error::InvalidInput`: `gamma` or `p2_p1` is not finite or not in its range. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::Error;
use ricemath_combustion::rocket_gamma::mach_from_shock_pressure_ratio;
let m = mach_from_shock_pressure_ratio(1.4_f64, 4.5)?;
println!("Mach = {m:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
Mach = 2.0000
```

- **Method:** It inverts the closed-form shock relation.

### `frozen_gamma`

- **In plain words:** Tells you the gamma of a mixture at one temperature when its make-up stays fixed.

- **Call:**

```rust,ignore
pub fn frozen_gamma<T: Float, S: Thermo<T>>(
    thermo: &[S],
    n: &[T],
    t: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. `thermo`, the species. Limits: none given.
  - `n`: type `&[T]`; unit mol. `n`, the moles (0 or more, total above 0). Limits: above 0); 0 or more.
  - `t`: type `T`; unit K. `t`, the temperature in K, inside every species range. Limits: inside every species range.

- **Result:** `Result<T, Error>`. Gamma, with no unit.
- **Errors:**
  - `Error::InvalidInput`: `n` or `t` is not valid, or `t` is outside a species range. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::{Error, Nasa7, frozen_gamma};
let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
let n = [1.0];
println!("gamma = {:.4}", frozen_gamma(&species, &n, 1500.0)?);
Ok::<(), Error>(())
```

Printed result:

```text
gamma = 1.3077
```

- **Method:** It divides the heat capacity by the heat capacity minus the total moles.

### `frozen_sound_speed`

- **In plain words:** Tells you how fast sound moves in a mixture whose make-up stays fixed.

- **Call:**

```rust,ignore
pub fn frozen_sound_speed<T: Float, S: Thermo<T>>(
    thermo: &[S],
    n: &[T],
    molar_mass: &[T],
    t: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. `thermo`, the species. Limits: none given.
  - `n`: type `&[T]`; unit mol. `n`, the moles. Limits: none given.
  - `molar_mass`: type `&[T]`; unit kg/mol. `molar_mass`, the mass of one mole of each species in kg/mol, above 0. Limits: above 0.
  - `t`: type `T`; unit K. `t`, the temperature in K. Limits: none given.

- **Result:** `Result<T, Error>`. The speed of sound in m/s.
- **Errors:**
  - `Error::InvalidInput`: `n`, `molar_mass` or `t` is not valid, or `t` is outside a species range. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::{Error, Nasa7, frozen_sound_speed};
let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
let n = [1.0];
println!(
    "a = {:.2} m/s",
    frozen_sound_speed(&species, &n, &[0.02], 1500.0)?
);
Ok::<(), Error>(())
```

Printed result:

```text
a = 903.03 m/s
```

- **Method:** It uses gamma, the gas constant, the temperature and the mean molar mass.

### `rocket_frozen`

- **In plain words:** Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.

- **Call:**

```rust,ignore
pub fn rocket_frozen<T: Float, S: Thermo<T>>(
    thermo: &[S],
    n: &[T],
    molar_mass: &[T],
    t_c: T,
    pc_pe: T,
) -> Result<Rocket<T>, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. `thermo`, the species. Limits: none given.
  - `n`: type `&[T]`; unit mol. `n`, the moles in the chamber. Limits: none given.
  - `molar_mass`: type `&[T]`; unit kg/mol. `molar_mass` in kg/mol. Limits: none given.
  - `t_c`: type `T`; unit K. `t_c`, the chamber temperature in K. Limits: none given.
  - `pc_pe`: type `T`; unit none. `pc_pe`, the chamber pressure divided by the exit pressure, above 1. Limits: none given.

- **Result:** `Result<Rocket<T>, Error>`. A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s).
  **Type `Rocket<T>`:** the result of a rocket calculation. Its fields `t_chamber`, `t_throat` and `t_exit` are temperatures in K. Its fields `velocity_exit`, `cstar` and `isp_vacuum` are speeds in m/s (the vacuum specific impulse is a velocity, not seconds). Its fields `pt_pc`, `area_ratio` and `cf` have no unit. Its `cf` assumes that the ambient pressure equals the exit pressure.
- **Errors:**
  - `Error::InvalidInput`: an input is not valid, a temperature is outside a species range, or an inner search fails. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::{Error, Nasa7, rocket_frozen};
let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
let n = [1.0];
let r = rocket_frozen(&species, &n, &[0.02], 3000.0, 50.0)?;
println!(
    "exit T = {:.1} K, exit velocity = {:.1} m/s, area ratio = {:.3}",
    r.t_exit, r.velocity_exit, r.area_ratio
);
Ok::<(), Error>(())
```

Printed result:

```text
exit T = 1258.2 K, exit velocity = 2571.1 m/s, area ratio = 6.005
```

- **Method:** It follows a smooth expansion with the heat capacity that changes with temperature, and finds the throat where the mass flow peaks.

### `rocket_shifting`

- **In plain words:** Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.

- **Call:**

```rust,ignore
pub fn rocket_shifting<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    molar_mass: &[T],
    h_r: T,
    pc_ratio: T,
    pc_pe: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Rocket<T>, Error>
```

- **Inputs:**

  - `system`: type `&System`; unit none. `system`. Limits: none given.
  - `molar_mass`: type `&[T]`; unit kg/mol. `molar_mass` in kg/mol. Limits: none given.
  - `h_r`: type `T`; unit mol K. `h_r`, the reactant enthalpy divided by R in mole kelvin. Limits: none given.
  - `pc_ratio`: type `T`; unit none. `pc_ratio`, the chamber pressure divided by the data pressure. Limits: none given.
  - `pc_pe`: type `T`; unit none. `pc_pe`, the chamber pressure divided by the exit pressure, above 1. Limits: none given.
  - `options`: type `&Options`; unit none. `options`. Limits: none given.
  - `n`: type `&mut [T]`; unit mol. `n` and `work` as for `equilibrium_tp`. Limits: none given.
  - `work`: type `&mut [T]`; unit none. `n` and `work` as for `equilibrium_tp`. Limits: none given.

- **Result:** `Result<Rocket<T>, Error>`. A rocket result, as for `rocket_frozen`. The exit moles are in `n`.
- **Errors:**
  - `Error::InvalidInput`: an input is not valid, an equilibrium solve fails, or the throat search fails. Correct the argument that the message names.
- **Example:**

```rust
use ricemath_combustion::{
    Error, Nasa7, Options, System, mixture_h_r, rocket_shifting,
};
let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?; 2];
let formula = [2.0, 1.0];
let b = [2.0];
let system = System::new(&species, &formula, &b)?;
let mut n = [0.0; 2];
let mut work = [0.0; 10];
let h_r = mixture_h_r(&species, &[1.0, 0.0], 3000.0)?;
let r = rocket_shifting(
    &system,
    &[0.032, 0.016],
    h_r,
    50.0,
    50.0,
    &Options::default(),
    &mut n,
    &mut work,
)?;
println!(
    "exit T = {:.1} K, exit velocity = {:.1} m/s",
    r.t_exit, r.velocity_exit
);
Ok::<(), Error>(())
```

Printed result:

```text
exit T = 490.5 K, exit velocity = 1916.2 m/s
```

- **Method:** It solves the chamber equilibrium and then solves equilibrium at the same entropy at each point of the expansion.

### `reaction_s_r`

- **In plain words:** Tells you how much the disorder of the energy changes in a reaction.

- **Call:**

```rust,ignore
pub fn reaction_s_r<T: Float, S: Thermo<T>>(
    thermo: &[S],
    nu: &[T],
    t: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. `thermo`, the species. Limits: none given.
  - `nu`: type `&[T]`; unit none. `nu`, the signed coefficients. Limits: none given.
  - `t`: type `T`; unit K. `t`, the temperature in K. Limits: none given.

- **Result:** `Result<T, Error>`. The reaction entropy divided by R.
- **Errors:**
  - `Error::InvalidInput`: `nu` or `t` is not valid, or `t` is outside a species range. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::reaction::reaction_s_r;
use ricemath_combustion::{Error, Nasa7};
let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
let species = [
    Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
    Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
];
println!(
    "dS/R = {:.4}",
    reaction_s_r(&species, &[-1.0, 1.0], 1000.0)?
);
Ok::<(), Error>(())
```

Printed result:

```text
dS/R = 0.0000
```

- **Method:** It adds the entropy of each species, weighted by its coefficient.

### `reaction_cp_r`

- **In plain words:** Tells you how the heat of a reaction changes when the temperature rises.

- **Call:**

```rust,ignore
pub fn reaction_cp_r<T: Float, S: Thermo<T>>(
    thermo: &[S],
    nu: &[T],
    t: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. `thermo`, the species. Limits: none given.
  - `nu`: type `&[T]`; unit none. `nu`, the signed coefficients. Limits: none given.
  - `t`: type `T`; unit K. `t`, the temperature in K. Limits: none given.

- **Result:** `Result<T, Error>`. The reaction heat capacity divided by R.
- **Errors:**
  - `Error::InvalidInput`: `nu` or `t` is not valid, or `t` is outside a species range. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::reaction::reaction_cp_r;
use ricemath_combustion::{Error, Nasa7};
let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
let species = [
    Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
    Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
];
println!(
    "dCp/R = {:.4}",
    reaction_cp_r(&species, &[-1.0, 1.0], 1000.0)?
);
Ok::<(), Error>(())
```

Printed result:

```text
dCp/R = 0.0000
```

- **Method:** It adds the heat capacity of each species, weighted by its coefficient.

### `reaction_ln_kc`

- **In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

- **Call:**

```rust,ignore
pub fn reaction_ln_kc<T: Float, S: Thermo<T>>(
    thermo: &[S],
    nu: &[T],
    t: T,
    p_ref: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `thermo`: type `&[S]`; unit none. `thermo`, the species. Limits: none given.
  - `nu`: type `&[T]`; unit none. `nu`, the signed coefficients. Limits: none given.
  - `t`: type `T`; unit K. `t`, the temperature in K. Limits: none given.
  - `p_ref`: type `T`; unit Pa. `p_ref`, the reference pressure in Pa, above 0. Limits: above 0.

- **Result:** `Result<T, Error>`. The natural logarithm of the concentration equilibrium constant.
- **Errors:**
  - `Error::InvalidInput`: `nu`, `p_ref` or `t` is not valid, or `t` is outside a species range. Correct the argument that the message names.
  - `Error::OutOfRange` or `Error::NoSolution`: A temperature or a target is outside the data range of the species.. Use a value inside the range, or species data that cover it.
- **Example:**

```rust
use ricemath_combustion::reaction::reaction_ln_kc;
use ricemath_combustion::{Error, Nasa7};
let a = [3.5, 0.0, 0.0, 0.0, 0.0, -1000.0, 4.0];
let b = [3.5, 0.0, 0.0, 0.0, 0.0, -3000.0, 4.0];
let species = [
    Nasa7::new(200.0_f64, 1000.0, 6000.0, a, a)?,
    Nasa7::new(200.0, 1000.0, 6000.0, b, b)?,
];
println!(
    "ln Kc = {:.4}",
    reaction_ln_kc(&species, &[-1.0, 1.0], 1000.0, 1.0)?
);
Ok::<(), Error>(())
```

Printed result:

```text
ln Kc = 2.0000
```

- **Method:** It takes the logarithm of the pressure constant and adds a term for the change in moles.

### `arrhenius_rate`

- **In plain words:** Tells you how fast a reaction goes at a given temperature.

- **Call:**

```rust,ignore
pub fn arrhenius_rate<T: Float>(
    a: T,
    b: T,
    ea_r: T,
    t: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `a`: type `T`; unit none. `a`, the rate factor, above 0. Limits: above 0.
  - `b`: type `T`; unit none. `b`, the temperature exponent. Limits: none given.
  - `ea_r`: type `T`; unit K. `ea_r`, the activation energy divided by R in K. Limits: none given.
  - `t`: type `T`; unit K. `t`, the temperature in K, above 0. Limits: above 0.

- **Result:** `Result<T, Error>`. The rate constant, in logarithmic form.
- **Errors:**
  - `Error::InvalidInput`: an input is not valid or the result is not finite. Correct the argument that the message names.
- **Example:**

```rust
use ricemath_combustion::Error;
use ricemath_combustion::reaction::arrhenius_rate;
let k = arrhenius_rate(1.0e10_f64, 0.5, 15000.0, 1500.0)?;
println!("kf = {k:.6e}");
Ok::<(), Error>(())
```

Printed result:

```text
kf = 1.758332e7
```

- **Method:** It uses the Arrhenius formula in logarithmic form.

### `reverse_rate_constant`

- **In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

- **Call:**

```rust,ignore
pub fn reverse_rate_constant<T: Float>(
    kf: T,
    ln_kc: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `kf`: type `T`; unit none. `kf`, the forward rate constant, 0 or more. Limits: 0 or more.
  - `ln_kc`: type `T`; unit none. `ln_kc`, the natural logarithm of the concentration equilibrium constant. Limits: none given.

- **Result:** `Result<T, Error>`. The reverse rate constant.
- **Errors:**
  - `Error::InvalidInput`: an input is not valid or the result is not finite. Correct the argument that the message names.
- **Example:**

```rust
use ricemath_combustion::Error;
use ricemath_combustion::reaction::reverse_rate_constant;
let kr = reverse_rate_constant(2.0e6_f64, 3.0)?;
println!("kr = {kr:.6e}");
Ok::<(), Error>(())
```

Printed result:

```text
kr = 9.957414e4
```

- **Method:** It divides the forward rate constant by the equilibrium constant.

### `rate_of_progress`

- **In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

- **Call:**

```rust,ignore
pub fn rate_of_progress<T: Float>(
    kf: T,
    kr: T,
    conc: &[T],
    nu: &[T],
) -> Result<T, Error>
```

- **Inputs:**

  - `kf`: type `T`; unit none. `kf` and `kr`, the forward and reverse rate constants. Limits: none given.
  - `kr`: type `T`; unit none. `kf` and `kr`, the forward and reverse rate constants. Limits: none given.
  - `conc`: type `&[T]`; unit none. `conc`, the concentrations (0 or more). Limits: 0 or more.
  - `nu`: type `&[T]`; unit none. `nu`, the signed coefficients, one for each concentration. Limits: none given.

- **Result:** `Result<T, Error>`. The net rate.
- **Errors:**
  - `Error::InvalidInput`: an input is not valid, the lists differ in length, or the result is not finite. Correct the argument that the message names.
- **Example:**

```rust
use ricemath_combustion::Error;
use ricemath_combustion::reaction::rate_of_progress;
let q = rate_of_progress(2.0_f64, 0.5, &[1.0, 0.2], &[-1.0, 1.0])?;
println!("q = {q:.4}");
Ok::<(), Error>(())
```

Printed result:

```text
q = 1.9000
```

- **Method:** It uses the law of mass action for the forward and the reverse step.

## Errors

Fallible functions return `Result<_, Error>`. `Error` is non-exhaustive: include a fallback arm when you match it.

| Error | Cause and what to correct |
|---|---|
| `InvalidInput { name, reason }` | A number is not finite or not valid, slice lengths do not fit, a work slice is too short, or the options are not valid. Rocket expansions also reject exit pressures at or above the throat pressure. Correct the argument that `name` gives. |
| `OutOfRange { name }` | A temperature lies outside the data interval of a species. The crate never extrapolates. Use a value inside the range, or species data that cover it. |
| `NoSolution { reason }` | A temperature search or an equilibrium search cannot bracket the target in the common data range, or the valences have invalid signs. Change the target or the data. |
| `NoConvergence { iterations }` | An iterative solve used all its steps. Check the inputs, or raise `max_iter` in the options. |
| `Singular` | The dense solve found a zero pivot. This can come from an equilibrium solve. Check that the equations are independent. |

Temperatures and required pressure ratios must be finite and positive. Mixture moles must match the species, be finite and not negative, and have a positive sum. The functions evaluate every species, also those with zero moles.
The NASA constructors check bounds and coefficients. `System::new` checks the species, the totals, then the matrix size and entries.
Reaction coefficients may be negative. Constant-gamma functions need `gamma > 1`, `0 < pe_pc <= 1`, `pa_pc >= 0`, a positive Mach number and, where it applies, an area ratio of at least 1.
See the rustdoc of each function for the order of the checks.

## Number types

Choose the calculation type with a suffix on an input, for example `1.0_f32` or `1.0_f64`. Use the same type for coefficients, slices and options.
Both types implement the sealed trait `Float`. No function allocates memory: you supply the output slices and the work slices.
Equilibrium functions need `equilibrium_work_len(elements, species)` work values. If all initial moles are finite and above 0, the solver uses them as a warm start.
For `no_std`, see [Install](#install).
All transcendental operations use `libm` through `Float`, also when the default `std` feature is on.

## Accuracy

The checks compared the crate with an independent calculation of high precision. [The validation report](https://github.com/ricemath/ricemath-combustion/blob/main/docs/validation-report.json) records, for each function that has reference values, the number of cases, the number of cases that must give an error and the largest error, for `f64` and for `f32` when the library has both. A function with no reference values is not in the report.
The independent calculation used 40 digits (30 for shifting rockets). A second independent derivation checked the mathematics. Property checks tested derivatives, round trips and the balance of elements.
For the dense solve and the equilibrium at fixed temperature and pressure, 198 `f64` cases and 190 `f32` cases were also compared with the results of numpy and scipy.
The report gives for each case the error divided by an allowed bound. A value of 1 or less means that the error is inside the bound. The largest values are 1.736 for `f64` and 2.562 for `f32`, both for `mach_from_area_ratio`.
These checks use synthetic species, and the bounds are set for each case. They do not measure the accuracy for real substances. They are not a comparison with NASA CEA.

## Sources

The methods are standard ones. In plain words:

- Species heat data: NASA 7-term and 9-term polynomials (NASA RP-1311 and NASA TP-2002-211556).
- Chemical equilibrium: Gordon-McBride minimization of Gibbs energy, solved with Newton steps in the logarithm of the moles.
- Flames, stoichiometry and equilibrium constants: standard textbook relations (Turns).
- Ideal rocket relations: isentropic nozzle flow (Sutton and Biblarz).
- Dense linear solve: Gaussian elimination with partial pivoting (Golub and Van Loan).

The formulas and the Rust code were written from the mathematics. The crate contains no code from another equilibrium program and no species database.
The table of citations, with the column that says if a source was read, is in [PROVENANCE.md](https://github.com/ricemath/ricemath-combustion/blob/main/PROVENANCE.md).

The [bibliography](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/bibliography.md) names the source of each function.

## Numbers with an uncertainty

Plain calls do not change. If an input is a measurement, pass `Measured::new(value, std_dev)` and
call the function with the suffix `_u`. The value of the result is the plain result.

```text
let k = arrhenius_rate(1e10, 0.5, 8000.0, 1000.0)?;                    // plain
let k = arrhenius_rate_u(Measured::exact(1e10), Measured::exact(0.5),
    Measured::exact(8000.0), Measured::new(1000.0, 10.0)?)?;           // uncertain
```

The result has `value`, `std_dev` and `warning`. The `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` types are shared by the ricemath libraries: they are the types of `ricemath_core::measured` (alias `num_core`), exported again at the same paths of `ricemath_combustion::uncertain`, with `Fraction` for `Measured::from_fraction`. `Measured::new` now gives the shared `num_core::measured::UncertainError`; `From` makes the error of this library from it, so `?` still works in a function that returns `UncertainError`. Read more in the
[guide](docs/guide/numbers-with-an-uncertainty.md).


Number forms use the same function name with a suffix. `name` takes `f64`; `name_f32` takes `f32` and rounds once to that type. `name_u` takes measured numbers. `name_ratio` takes integers and exact ratios. A ratio result is exact when the formula uses only integer addition, subtraction, multiplication and division and all intermediate values fit; other ratio forms round their inputs once to `f64`. An integer that `f64` cannot hold is an error. The complete list is in `docs/number-forms.tsv`.

For example, `exhaust_velocity(1.5_f64, 288.0, 3000.0, 0.125)` returns about `1609.97`; `exhaust_velocity_f32(1.5_f32, 288.0, 3000.0, 0.125)` returns about `1610.0` as an `f32`; `exhaust_velocity_u` accepts `Measured` inputs and returns a measured result; and `exhaust_velocity_ratio((3, 2), 288, 3000, (1, 8))` returns the same value as the `f64` call.

## Release notes

### Unreleased

- Rust API change (for release 0.2.0): the measured-value types are the shared types of `ricemath-core`; `Measured::new` gives the shared error type. See the CHANGELOG.

### Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New module `batch` with `nasa7_cp_r_batch` and `nasa7_h_rt_batch`: one call for many temperatures of one species. Each result has the same bits as the function for one temperature, or its error. `batch_kernel` gives the name of the code that they use.
- No change to the other functions or their results.

### Rust 0.1.1 (2026-12-08)

- Maintenance release of the crate.

### Rust 0.1.0 (2026-12-07)

First release of the crate `ricemath-combustion` on crates.io. It has:

- Species data: `Nasa7` (7-term) and `Nasa9` (9-term) heat data, and `System` for equilibrium problems. The crate holds no species data. You supply it.
- Mixture functions: `mixture_cp_r`, `mixture_h_r`, `mixture_s_r`, `temperature_from_enthalpy` and `temperature_from_entropy`.
- Reactions: `element_totals`, `stoichiometric_ratio`, `equivalence_ratio`, `reaction_h_r` and `reaction_ln_kp`.
- Equilibrium: `equilibrium_tp` (fixed temperature and pressure), `equilibrium_hp` (fixed enthalpy and pressure) and `equilibrium_sp` (fixed entropy and pressure).
- Flames: `mixture_u_r`, `flame_temperature_hp`, `flame_temperature_uv` and `explosion_pressure_ratio`.
- Rockets: `characteristic_velocity`, `thrust_coefficient`, `exhaust_velocity`, `area_ratio_from_mach`, `pressure_ratio_from_mach`, `mach_from_area_ratio`, `frozen_gamma`, `frozen_sound_speed`, `rocket_frozen` and `rocket_shifting`.
- Both `f32` and `f64` numbers work.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-combustion/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-combustion/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
