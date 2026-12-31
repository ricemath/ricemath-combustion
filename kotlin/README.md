# combustion, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-combustion/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-combustion/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-combustion/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-combustion/blob/main/vb/README.md)

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle.

This page is for the Kotlin package `com.ricemath.combustion.kotlin`. It is a thin layer over the Java package of this library. It has no calculation of its own. Each function has named arguments, and each result has field names. It needs Java 22 or later on a desktop or a server JVM. It does not run on Android. You give the package the data of each species. The package has no species data.

## Install

The package is not on a package index. Build it from the source folder. You need a JDK 22 or later and `kotlinc`:

1. Build the C library: `cargo build --release -p ricemath-combustion-capi`. The file is then in `target/release/`.
2. Compile the Java classes: `javac --release 22 -d out java/src/main/java/com/ricemath/combustion/*.java`.
3. Compile the Kotlin files: `kotlinc -jvm-target 22 -cp out -d out kotlin/src/main/kotlin/com/ricemath/combustion/kotlin/*.kt`.
4. Put `out` and `kotlin-stdlib.jar` on your class path. Start Java with `--enable-native-access=ALL-UNNAMED` and `-Dricemath.combustion.lib=<full path of the C library file>`.

## Quick start

This program asks for the area ratio of a nozzle at Mach 2 for a gas with gamma 1.4. Then it asks again with a standard deviation on the two inputs. Last, it makes an input error on purpose.

```kotlin
import com.ricemath.combustion.kotlin.Combustion
import com.ricemath.combustion.kotlin.CombustionException
import com.ricemath.combustion.kotlin.Measured

fun main() {
    val ratio = Combustion.areaRatioFromMach(gamma = 1.4, mach = 2.0)
    println("nozzle area ratio at Mach 2: $ratio")
    val measured = Combustion.areaRatioFromMach(Measured(1.4, 0.01), Measured.exact(2.0))
    println("with a standard deviation: ${measured.value()} +/- ${measured.stdDev()}")
    try {
        Combustion.areaRatioFromMach(gamma = 0.5, mach = 2.0)
    } catch (e: CombustionException) {
        println("kind: ${e.kind()}")
        println("argument: ${e.argument()}")
        println("field: ${e.field()}")
        println("reason: ${e.reason()}")
    }
}
```

It prints:

```text
nozzle area ratio at Mach 2: 1.6875000000000004
with a standard deviation: 1.6875000000000004 +/- 0.007607648120782982
kind: INVALID_INPUT
argument: 1
field: gamma
reason: must be finite and above the lower bound
```

## Errors

Every function that can fail throws `CombustionException`. Kotlin does not make you catch it. Read the error like this:

- `kind()` is a value of `ErrorKind`: `INVALID_INPUT`, `OUT_OF_RANGE`, `NO_SOLUTION`, `NO_CONVERGENCE`, `SINGULAR`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` or `LIBRARY_NOT_FOUND` (the C library file was not found).
- `argument()` is the position of the input at fault, counted from 1. It is 0 when no input is at fault.
- `field()` and `reason()` name the input and tell why it failed.

If your species function throws an exception, the package stops the solve and throws that same exception again.

## Number types

Each function has a `Double` form. Where the C library has an `f32` form, the function has an overload that takes `Float` arguments and the types with the suffix `F32`: `ThermoF32`, `SpeciesSystemF32`, `OptionsF32`, `EquilibriumF32`, `DetonationF32`, `RocketF32` and `ShockF32`.

A species is a `Thermo(tLow, tHigh) { quantity, t -> ... }`. The function gives one property of the species at the temperature `t` in K. The `quantity` is one of `Combustion.Quantity.CP_R`, `H_RT`, `S_R` and `G_RT`. An array argument that is also a result (`n`, `b`, and `a` of `solveDense`) is changed in place.

## Numbers with an uncertainty

A call with `Measured(value, stdDev)` for each input gives an `Uncertain` result. `Measured.exact(x)` is an exact input. Read the result like this:

- `value()` is the number, and `stdDev()` is its standard deviation in the same unit.
- `gradient()` gives the partial derivatives, in the order of the arguments.
- `warnings` lists each `near_limit` note. It names the input that is within 2 standard deviations of its limit. It is not a failure.
- When `isAvailable` is false, reading a number throws `CombustionException` with the kind `UNAVAILABLE` and the reason.

A function with several outputs (`cjDetonation`, `reflectedShock`, `normalShock`) gives a record of `Uncertain` values. A negative or infinite standard deviation throws the kind `BAD_STD_DEV`. The functions with the suffix `Propagate` take arrays and a correlation matrix. The default `null` of `corr` is the identity.

## Functions

The table has one line for each function. The `Float` and `Measured` forms share the line of the plain function. A function that the Java package does not have is named in `kotlin/not-in-this-package.tsv`.

<!-- functions: begin, written by tools/gen_kotlin.py -->

| Function | Inputs | Result |
| --- | --- | --- |
| `equilibriumNewtonWorkLen` | Element and species counts. | the length. |
| `equilibriumNewtonWorkLenF32` | Element and species counts. | the length. |
| `equilibriumDerivativesWorkLen` | Element and species counts. | the length. |
| `equilibriumDerivativesWorkLenF32` | Element and species counts. | the length. |
| `equilibriumCondensedWorkLen` | Element and species counts; the size expression must fit `usize`. | Number of float values, not bytes. No error is returned. |
| `equilibriumCondensedWorkLenF32` | Element and species counts; the size expression must fit `usize`. | Number of float values, not bytes. No error is returned. |
| `equilibriumIonsWorkLen` | Element and species counts; the size expression must fit `usize`. | Number of float values. No error is returned. |
| `equilibriumIonsWorkLenF32` | Element and species counts; the size expression must fit `usize`. | Number of float values. No error is returned. |
| `equilibriumNewtonTp` | A system, temperature in K, positive reference-pressure ratio, options, output moles and workspace. | the result of the call. Also: `Float`. |
| `equilibriumNewtonHp` | A system, enthalpy/R in mol K, positive reference-pressure ratio, starting temperature in K, options, output moles and workspace. | the result of the call. Also: `Float`. |
| `equilibriumNewtonSp` | A system, entropy/R in mol, positive reference-pressure ratio, starting temperature in K, options, output moles and workspace. | the result of the call. Also: `Float`. |
| `equilibriumCondensedTp` | A Rust `System`, number of gas species, temperature in K, positive pressure | Equilibrium temperature, gas mole total and iteration count; `n` receives mol amounts. Also: `Float`. |
| `equilibriumIonsTp` | A Rust `System`, integer charges per species (positive for cations), electron | Gas total including electrons, temperature, iteration count and mol amounts in `n`. Also: `Float`. |
| `equilibriumDerivatives` | A system, temperature in K, positive reference-pressure ratio, options, output moles and workspace. | the result of the call. Also: `Float`. |
| `equilibriumSoundSpeed` | A system, temperature in K, positive reference-pressure ratio, species masses in kg/mol, options, output moles and derivative workspace. | the sound speed in m per s. Also: `Float`. |
| `version` | none | the version text. |
| `equilibriumWorkLen` | `elements`, the number of elements. `species`, the number of species. | The length that the `work` list must have. |
| `equilibriumWorkLenF32` | `elements`, the number of elements. `species`, the number of species. | The length that the `work` list must have. |
| `mixtureCpR` | `thermo`, the species. `n`, the moles of each species (0 or more, total above 0). `t`, the temperature in K, above 0 and inside the range of each species. | The heat capacity divided by R, in the unit of `n` (moles). Also: `Float`. |
| `mixtureHR` | `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species. | The enthalpy divided by R, in mole kelvin. Also: `Float`. |
| `mixtureSR` | `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K. `p_ratio`, the pressure divided by the pressure of the species data, above 0, no unit. | The entropy divided by R, with the term for the mixing of the species. Also: `Float`. |
| `temperatureFromEnthalpy` | `thermo`, the species. `n`, the moles (0 or more, total above 0). `h_r`, the enthalpy divided by R in mole kelvin. It must lie between the values at the two ends of the common temperature range. | The temperature in K. Also: `Float`. |
| `temperatureFromEntropy` | `thermo`, the species. `n`, the moles. `s_r`, the entropy divided by R. `p_ratio`, the new pressure divided by the data pressure, above 0, no unit. | The temperature in K. Also: `Float`. |
| `equilibriumTp` | `system`, the species and the atom totals. `t`, the temperature in K, inside every species range. `p_ratio`, the pressure divided by the data pressure, above 0. `options`, the iteration settings. `n`, the list that receives the moles of each species. `work`, the work list. | The temperature, the total moles and the number of iterations. The moles of each species are in `n`. Also: `Float`. |
| `equilibriumHp` | `system`. `h_r`, the enthalpy divided by R in mole kelvin. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`. | The temperature, the total moles and the iterations. The moles are in `n`. Also: `Float`. |
| `equilibriumSp` | `system`. `s_r`, the entropy divided by R. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`. | The temperature, the total moles and the iterations. The moles are in `n`. Also: `Float`. |
| `solveDense` | `n`, the number of equations, at least 1. `a`, the `n` by `n` numbers, row by row. `b`, the `n` right-hand numbers. | Nothing. The answer replaces `b`. Also: `Float`. |
| `mixtureUR` | `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species. | The internal energy divided by R, in mole kelvin. Also: `Float`. |
| `flameTemperatureHp` | `thermo`, the species. `reactants` and `products`, the moles of each species (0 or more, totals above 0). `t_reactants`, the start temperature in K, inside the common range. | The flame temperature in K. Also: `Float`. |
| `flameTemperatureUv` | `thermo`, the species. `reactants` and `products`, the moles. `t_reactants`, the start temperature in K, inside the common range. | The flame temperature in K. Also: `Float`. |
| `explosionPressureRatio` | `reactants` and `products`, the moles (equal lengths, totals above 0). `t_reactants` and `t_products`, the temperatures in K, above 0. | The final pressure divided by the start pressure, with no unit. Also: `Float`. |
| `flameTemperatureHpLoss` | As `flame_temperature_hp`, plus `heat_loss_r`, the heat removed divided by R in mole kelvin. A negative number adds heat. | The flame temperature in K. Also: `Float`. |
| `preheatTemperatureHp` | `thermo`, the species. `reactants` and `products`, the moles. `t_flame`, the wanted flame temperature in K, inside every species range. | The start temperature of the reactants in K. Also: `Float`. |
| `cjDetonation` | `gamma`, above 1, no unit. `q_rt`, the heat released divided by R times the start temperature, 0 or more, no unit. | Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave. Also: `Float`, `Measured` (result `Uncertain`), `cjDetonationPropagate` (arrays and a correlation matrix). |
| `elementTotals` | `formula`, the atoms of each element in each species (one row for each element, one column for each species). `n`, the moles of each species (0 or more). `b`, the output list for the totals. | The moles of atoms of each element, written into `b`. Also: `Float`. |
| `stoichiometricRatio` | `valence`, the signed charge number of each element. `fuel` and `oxidizer`, the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass). | The units of oxidizer for each unit of fuel. Also: `Float`. |
| `equivalenceRatio` | `valence`, `fuel` and `oxidizer` as for `stoichiometric_ratio`. `ratio`, the units of oxidizer for each unit of fuel in your mixture, above 0. | The equivalence ratio, with no unit. Also: `Float`. |
| `reactionHR` | `thermo`, the species. `nu`, the coefficient of each species (negative for reactants, positive for products). `t`, the temperature in K, inside the range of every species. | The reaction enthalpy divided by R, in K. Also: `Float`. |
| `reactionLnKp` | `thermo`, the species. `nu`, the coefficient of each species (negative for reactants). `t`, the temperature in K, inside the range of every species. | The natural logarithm of the equilibrium constant, with no unit. Also: `Float`. |
| `reactionSR` | `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K. | The reaction entropy divided by R. Also: `Float`. |
| `reactionCpR` | `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K. | The reaction heat capacity divided by R. Also: `Float`. |
| `reactionLnKc` | `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K. `p_ref`, the reference pressure in Pa, above 0. | The natural logarithm of the concentration equilibrium constant. Also: `Float`. |
| `arrheniusRate` | `a`, the rate factor, above 0. `b`, the temperature exponent. `ea_r`, the activation energy divided by R in K. `t`, the temperature in K, above 0. | The rate constant, in logarithmic form. Also: `Float`, `Measured` (result `Uncertain`), `arrheniusRatePropagate` (arrays and a correlation matrix). |
| `reverseRateConstant` | `kf`, the forward rate constant, 0 or more. `ln_kc`, the natural logarithm of the concentration equilibrium constant. | The reverse rate constant. Also: `Float`, `Measured` (result `Uncertain`), `reverseRateConstantPropagate` (arrays and a correlation matrix). |
| `rateOfProgress` | `kf` and `kr`, the forward and reverse rate constants. `conc`, the concentrations (0 or more). `nu`, the signed coefficients, one for each concentration. | The net rate. Also: `Float`. |
| `frozenGamma` | `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside every species range. | Gamma, with no unit. Also: `Float`. |
| `frozenSoundSpeed` | `thermo`, the species. `n`, the moles. `molar_mass`, the mass of one mole of each species in kg/mol, above 0. `t`, the temperature in K. | The speed of sound in m/s. Also: `Float`. |
| `rocketFrozen` | `thermo`, the species. `n`, the moles in the chamber. `molar_mass` in kg/mol. `t_c`, the chamber temperature in K. `pc_pe`, the chamber pressure divided by the exit pressure, above 1. | A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s). Also: `Float`. |
| `characteristicVelocity` | `gamma`, above 1. `r_specific`, the gas constant for one kilogram, in J/(kg K), above 0. `t_c`, the chamber temperature in K, above 0. | The characteristic velocity in m/s. Also: `Float`, `Measured` (result `Uncertain`), `characteristicVelocityPropagate` (arrays and a correlation matrix). |
| `thrustCoefficient` | `gamma`, above 1. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. `ambient_pc`, the outside pressure divided by the chamber pressure, 0 or more. `area_ratio`, the exit area divided by the throat area, at least 1. | The thrust coefficient, with no unit. Also: `Float`, `Measured` (result `Uncertain`), `thrustCoefficientPropagate` (arrays and a correlation matrix). |
| `exhaustVelocity` | `gamma`, above 1. `r_specific` in J/(kg K), above 0. `t_c` in K, above 0. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. | The exit speed in m/s. Also: `Float`, `Measured` (result `Uncertain`), `exhaustVelocityPropagate` (arrays and a correlation matrix). |
| `areaRatioFromMach` | `gamma`, above 1. `mach`, above 0. | The local area divided by the throat area. Also: `Float`, `Measured` (result `Uncertain`), `areaRatioFromMachPropagate` (arrays and a correlation matrix). |
| `pressureRatioFromMach` | `gamma`, above 1. `mach`, above 0. | The local pressure divided by the chamber pressure. Also: `Float`, `Measured` (result `Uncertain`), `pressureRatioFromMachPropagate` (arrays and a correlation matrix). |
| `machFromAreaRatio` | `gamma`, above 1. `area_ratio`, at least 1. `supersonic`, true for the faster answer and false for the slower one. | The Mach number. At area ratio 1 it is 1. Also: `Float`, `Measured` (result `Uncertain`), `machFromAreaRatioPropagate` (arrays and a correlation matrix). |
| `normalShock` | `gamma`, above 1. `mach`, the Mach number in front of the shock, at least 1. | Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure. Also: `Float`, `Measured` (result `Uncertain`), `normalShockPropagate` (arrays and a correlation matrix). |
| `machFromShockPressureRatio` | `gamma`, above 1. `p2_p1`, the pressure behind the shock divided by the pressure in front, at least 1. | The Mach number in front of the shock. Also: `Float`, `Measured` (result `Uncertain`), `machFromShockPressureRatioPropagate` (arrays and a correlation matrix). |
| `rocketShifting` | `system`. `molar_mass` in kg/mol. `h_r`, the reactant enthalpy divided by R in mole kelvin. `pc_ratio`, the chamber pressure divided by the data pressure. `pc_pe`, the chamber pressure divided by the exit pressure, above 1. `options`. `n` and `work` as for `equilibrium_tp`. | A rocket result, as for `rocket_frozen`. The exit moles are in `n`. Also: `Float`. |
| `falloffRateLindemann` | `k0`, the low-pressure rate constant. `kinf`, the high-pressure rate constant. `m`, the collision partner concentration. | the result of the call. Also: `Float`, `Measured` (result `Uncertain`), `falloffRateLindemannPropagate` (arrays and a correlation matrix). |
| `falloffRateTroe` | `k0`, the low-pressure rate constant. `kinf`, the high-pressure rate constant. `m`, the collision partner concentration. `t`, the temperature in K. `a`, the matrix, row by row; it is overwritten. `t3`, the value of t3. `t1`, the value of t1. `t2`, the value of t2. | the result of the call. Also: `Float`. |
| `falloffRateSri` | `k0`, the low-pressure rate constant. `kinf`, the high-pressure rate constant. `m`, the collision partner concentration. `t`, the temperature in K. `a`, the matrix, row by row; it is overwritten. `b`, the right side; it receives the result. `c`, the value of c. `d`, the value of d. `e`, the value of e. | the result of the call. Also: `Float`. |
| `reflectedShock` | `gamma`, specific-heat ratio. `mach`, incident Mach number. | reflected Mach and pressure, density, temperature jumps. Also: `Float`, `Measured` (result `Uncertain`), `reflectedShockPropagate` (arrays and a correlation matrix). |
| `rocketFiniteArea` | `system`, species and element totals. `molarMass`, masses in kg/mol. `hR`, enthalpy divided by R in mol K. `pinjRatio`, injector/reference pressure, positive. `pinjPe`, injector/exit pressure, above one. `acAt`, combustor/throat area, at least one. `nInjector`, output composition, one slot per species. `nCombustor`, output composition, one slot per species. `nExit`, output composition, one slot per species. | station states and nozzle performance. Also: `Float`. |
| `rocketFiniteAreaWithOptions` | `system`, species and element totals. `molarMass`, masses in kg/mol. `hR`, enthalpy divided by R in mol K. `pinjRatio`, injector/reference pressure, positive. `pinjPe`, injector/exit pressure, above one. `acAt`, combustor/throat area, at least one. `options`, equilibrium tolerance and iteration limit. `nInjector`, output composition, one slot per species. `nCombustor`, output composition, one slot per species. `nExit`, output composition, one slot per species. | station states and nozzle performance. Also: `Float`. |

### equilibriumNewtonWorkLen

**In plain words:** Count Newton work values.

**Kotlin:**

`fun equilibriumNewtonWorkLen(elements: Long, species: Long): Long`

**Inputs:** Element and species counts.

**Result:** 

### equilibriumNewtonWorkLenF32

**In plain words:** Count Newton work values.

**Kotlin:**

`fun equilibriumNewtonWorkLenF32(elements: Long, species: Long): Long`

**Inputs:** Element and species counts.

**Result:** 

### equilibriumDerivativesWorkLen

**In plain words:** Count derivative work values.

**Kotlin:**

`fun equilibriumDerivativesWorkLen(elements: Long, species: Long): Long`

**Inputs:** Element and species counts.

**Result:** 

### equilibriumDerivativesWorkLenF32

**In plain words:** Count derivative work values.

**Kotlin:**

`fun equilibriumDerivativesWorkLenF32(elements: Long, species: Long): Long`

**Inputs:** Element and species counts.

**Result:** 

### equilibriumCondensedWorkLen

**In plain words:** Tells you how much work memory to reserve for phase equilibrium.

**Kotlin:**

`fun equilibriumCondensedWorkLen(elements: Long, species: Long): Long`

**Inputs:** Element and species counts; the size expression must fit `usize`.

**Result:** Number of float values, not bytes. No error is returned.

### equilibriumCondensedWorkLenF32

**In plain words:** Tells you how much work memory to reserve for phase equilibrium.

**Kotlin:**

`fun equilibriumCondensedWorkLenF32(elements: Long, species: Long): Long`

**Inputs:** Element and species counts; the size expression must fit `usize`.

**Result:** Number of float values, not bytes. No error is returned.

### equilibriumIonsWorkLen

**In plain words:** Tells you how much work memory to reserve for ion equilibrium.

**Kotlin:**

`fun equilibriumIonsWorkLen(elements: Long, species: Long): Long`

**Inputs:** Element and species counts; the size expression must fit `usize`.

**Result:** Number of float values. No error is returned.

### equilibriumIonsWorkLenF32

**In plain words:** Tells you how much work memory to reserve for ion equilibrium.

**Kotlin:**

`fun equilibriumIonsWorkLenF32(elements: Long, species: Long): Long`

**Inputs:** Element and species counts; the size expression must fit `usize`.

**Result:** Number of float values. No error is returned.

### equilibriumNewtonTp

**In plain words:** Solve at fixed temperature and pressure.

**Kotlin:**

`fun equilibriumNewtonTp(system: SpeciesSystem, t: Double, pRatio: Double, options: Options, n: DoubleArray): Equilibrium`
`fun equilibriumNewtonTp(system: SpeciesSystemF32, t: Float, pRatio: Float, options: OptionsF32, n: FloatArray): EquilibriumF32`

**Inputs:** A system, temperature in K, positive reference-pressure ratio, options, output moles and workspace.

**Result:** 

### equilibriumNewtonHp

**In plain words:** Solve at fixed enthalpy and pressure.

**Kotlin:**

`fun equilibriumNewtonHp(system: SpeciesSystem, hR: Double, pRatio: Double, tStart: Double, options: Options, n: DoubleArray): Equilibrium`
`fun equilibriumNewtonHp(system: SpeciesSystemF32, hR: Float, pRatio: Float, tStart: Float, options: OptionsF32, n: FloatArray): EquilibriumF32`

**Inputs:** A system, enthalpy/R in mol K, positive reference-pressure ratio, starting temperature in K, options, output moles and workspace.

**Result:** 

### equilibriumNewtonSp

**In plain words:** Solve at fixed entropy and pressure.

**Kotlin:**

`fun equilibriumNewtonSp(system: SpeciesSystem, sR: Double, pRatio: Double, tStart: Double, options: Options, n: DoubleArray): Equilibrium`
`fun equilibriumNewtonSp(system: SpeciesSystemF32, sR: Float, pRatio: Float, tStart: Float, options: OptionsF32, n: FloatArray): EquilibriumF32`

**Inputs:** A system, entropy/R in mol, positive reference-pressure ratio, starting temperature in K, options, output moles and workspace.

**Result:** 

### equilibriumCondensedTp

**In plain words:** Finds the gas and solid or liquid amounts at a given temperature and pressure.

**Kotlin:**

`fun equilibriumCondensedTp(system: SpeciesSystem, gasSpecies: Long, t: Double, pRatio: Double, options: Options, n: DoubleArray): Equilibrium`
`fun equilibriumCondensedTp(system: SpeciesSystemF32, gasSpecies: Long, t: Float, pRatio: Float, options: OptionsF32, n: FloatArray): EquilibriumF32`

**Inputs:** A Rust `System`, number of gas species, temperature in K, positive pressure

**Result:** Equilibrium temperature, gas mole total and iteration count; `n` receives mol amounts.

### equilibriumIonsTp

**In plain words:** Finds charged gas amounts while keeping total charge zero.

**Kotlin:**

`fun equilibriumIonsTp(system: SpeciesSystem, charges: DoubleArray, electron: Long, t: Double, pRatio: Double, options: Options, n: DoubleArray): Equilibrium`
`fun equilibriumIonsTp(system: SpeciesSystemF32, charges: FloatArray, electron: Long, t: Float, pRatio: Float, options: OptionsF32, n: FloatArray): EquilibriumF32`

**Inputs:** A Rust `System`, integer charges per species (positive for cations), electron

**Result:** Gas total including electrons, temperature, iteration count and mol amounts in `n`.

### equilibriumDerivatives

**In plain words:** Find heat capacity and sound gamma at equilibrium.

**Kotlin:**

`fun equilibriumDerivatives(system: SpeciesSystem, t: Double, pRatio: Double, options: Options, n: DoubleArray): EquilibriumDerivatives`
`fun equilibriumDerivatives(system: SpeciesSystemF32, t: Float, pRatio: Float, options: OptionsF32, n: FloatArray): EquilibriumDerivativesF32`

**Inputs:** A system, temperature in K, positive reference-pressure ratio, options, output moles and workspace.

**Result:** 

### equilibriumSoundSpeed

**In plain words:** Find sound speed at equilibrium.

**Kotlin:**

`fun equilibriumSoundSpeed(system: SpeciesSystem, t: Double, pRatio: Double, molarMass: DoubleArray, options: Options, n: DoubleArray): Double`
`fun equilibriumSoundSpeed(system: SpeciesSystemF32, t: Float, pRatio: Float, molarMass: FloatArray, options: OptionsF32, n: FloatArray): Float`

**Inputs:** A system, temperature in K, positive reference-pressure ratio, species masses in kg/mol, options, output moles and derivative workspace.

**Result:** 

### equilibriumWorkLen

**In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

**Kotlin:**

`fun equilibriumWorkLen(elements: Long, species: Long): Long`

**Inputs:** `elements`, the number of elements. `species`, the number of species.

**Result:** The length that the `work` list must have.

### equilibriumWorkLenF32

**In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

**Kotlin:**

`fun equilibriumWorkLenF32(elements: Long, species: Long): Long`

**Inputs:** `elements`, the number of elements. `species`, the number of species.

**Result:** The length that the `work` list must have.

### mixtureCpR

**In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

**Kotlin:**

`fun mixtureCpR(thermo: Array<Thermo>, n: DoubleArray, t: Double): Double`
`fun mixtureCpR(thermo: Array<ThermoF32>, n: FloatArray, t: Float): Float`

**Inputs:** `thermo`, the species. `n`, the moles of each species (0 or more, total above 0). `t`, the temperature in K, above 0 and inside the range of each species.

**Result:** The heat capacity divided by R, in the unit of `n` (moles).

### mixtureHR

**In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

**Kotlin:**

`fun mixtureHR(thermo: Array<Thermo>, n: DoubleArray, t: Double): Double`
`fun mixtureHR(thermo: Array<ThermoF32>, n: FloatArray, t: Float): Float`

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species.

**Result:** The enthalpy divided by R, in mole kelvin.

### mixtureSR

**In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

**Kotlin:**

`fun mixtureSR(thermo: Array<Thermo>, n: DoubleArray, t: Double, pRatio: Double): Double`
`fun mixtureSR(thermo: Array<ThermoF32>, n: FloatArray, t: Float, pRatio: Float): Float`

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K. `p_ratio`, the pressure divided by the pressure of the species data, above 0, no unit.

**Result:** The entropy divided by R, with the term for the mixing of the species.

### temperatureFromEnthalpy

**In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

**Kotlin:**

`fun temperatureFromEnthalpy(thermo: Array<Thermo>, n: DoubleArray, hR: Double): Double`
`fun temperatureFromEnthalpy(thermo: Array<ThermoF32>, n: FloatArray, hR: Float): Float`

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `h_r`, the enthalpy divided by R in mole kelvin. It must lie between the values at the two ends of the common temperature range.

**Result:** The temperature in K.

### temperatureFromEntropy

**In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

**Kotlin:**

`fun temperatureFromEntropy(thermo: Array<Thermo>, n: DoubleArray, sR: Double, pRatio: Double): Double`
`fun temperatureFromEntropy(thermo: Array<ThermoF32>, n: FloatArray, sR: Float, pRatio: Float): Float`

**Inputs:** `thermo`, the species. `n`, the moles. `s_r`, the entropy divided by R. `p_ratio`, the new pressure divided by the data pressure, above 0, no unit.

**Result:** The temperature in K.

### equilibriumTp

**In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

**Kotlin:**

`fun equilibriumTp(system: SpeciesSystem, t: Double, pRatio: Double, options: Options, n: DoubleArray): Equilibrium`
`fun equilibriumTp(system: SpeciesSystemF32, t: Float, pRatio: Float, options: OptionsF32, n: FloatArray): EquilibriumF32`

**Inputs:** `system`, the species and the atom totals. `t`, the temperature in K, inside every species range. `p_ratio`, the pressure divided by the data pressure, above 0. `options`, the iteration settings. `n`, the list that receives the moles of each species. `work`, the work list.

**Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`.

### equilibriumHp

**In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

**Kotlin:**

`fun equilibriumHp(system: SpeciesSystem, hR: Double, pRatio: Double, options: Options, n: DoubleArray): Equilibrium`
`fun equilibriumHp(system: SpeciesSystemF32, hR: Float, pRatio: Float, options: OptionsF32, n: FloatArray): EquilibriumF32`

**Inputs:** `system`. `h_r`, the enthalpy divided by R in mole kelvin. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** The temperature, the total moles and the iterations. The moles are in `n`.

### equilibriumSp

**In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

**Kotlin:**

`fun equilibriumSp(system: SpeciesSystem, sR: Double, pRatio: Double, options: Options, n: DoubleArray): Equilibrium`
`fun equilibriumSp(system: SpeciesSystemF32, sR: Float, pRatio: Float, options: OptionsF32, n: FloatArray): EquilibriumF32`

**Inputs:** `system`. `s_r`, the entropy divided by R. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** The temperature, the total moles and the iterations. The moles are in `n`.

### solveDense

**In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

**Kotlin:**

`fun solveDense(a: DoubleArray, b: DoubleArray): Unit`
`fun solveDense(a: FloatArray, b: FloatArray): Unit`

**Inputs:** `n`, the number of equations, at least 1. `a`, the `n` by `n` numbers, row by row. `b`, the `n` right-hand numbers.

**Result:** Nothing. The answer replaces `b`.

### mixtureUR

**In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

**Kotlin:**

`fun mixtureUR(thermo: Array<Thermo>, n: DoubleArray, t: Double): Double`
`fun mixtureUR(thermo: Array<ThermoF32>, n: FloatArray, t: Float): Float`

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species.

**Result:** The internal energy divided by R, in mole kelvin.

### flameTemperatureHp

**In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

**Kotlin:**

`fun flameTemperatureHp(thermo: Array<Thermo>, reactants: DoubleArray, tReactants: Double, products: DoubleArray): Double`
`fun flameTemperatureHp(thermo: Array<ThermoF32>, reactants: FloatArray, tReactants: Float, products: FloatArray): Float`

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles of each species (0 or more, totals above 0). `t_reactants`, the start temperature in K, inside the common range.

**Result:** The flame temperature in K.

### flameTemperatureUv

**In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

**Kotlin:**

`fun flameTemperatureUv(thermo: Array<Thermo>, reactants: DoubleArray, tReactants: Double, products: DoubleArray): Double`
`fun flameTemperatureUv(thermo: Array<ThermoF32>, reactants: FloatArray, tReactants: Float, products: FloatArray): Float`

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles. `t_reactants`, the start temperature in K, inside the common range.

**Result:** The flame temperature in K.

### explosionPressureRatio

**In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

**Kotlin:**

`fun explosionPressureRatio(reactants: DoubleArray, tReactants: Double, products: DoubleArray, tProducts: Double): Double`
`fun explosionPressureRatio(reactants: FloatArray, tReactants: Float, products: FloatArray, tProducts: Float): Float`

**Inputs:** `reactants` and `products`, the moles (equal lengths, totals above 0). `t_reactants` and `t_products`, the temperatures in K, above 0.

**Result:** The final pressure divided by the start pressure, with no unit.

### flameTemperatureHpLoss

**In plain words:** Tells you how hot a flame gets at constant pressure when some heat leaves the flame.

**Kotlin:**

`fun flameTemperatureHpLoss(thermo: Array<Thermo>, reactants: DoubleArray, tReactants: Double, products: DoubleArray, heatLossR: Double): Double`
`fun flameTemperatureHpLoss(thermo: Array<ThermoF32>, reactants: FloatArray, tReactants: Float, products: FloatArray, heatLossR: Float): Float`

**Inputs:** As `flame_temperature_hp`, plus `heat_loss_r`, the heat removed divided by R in mole kelvin. A negative number adds heat.

**Result:** The flame temperature in K.

### preheatTemperatureHp

**In plain words:** Tells you how warm you must heat the reactants to reach a flame temperature that you want.

**Kotlin:**

`fun preheatTemperatureHp(thermo: Array<Thermo>, reactants: DoubleArray, products: DoubleArray, tFlame: Double): Double`
`fun preheatTemperatureHp(thermo: Array<ThermoF32>, reactants: FloatArray, products: FloatArray, tFlame: Float): Float`

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles. `t_flame`, the wanted flame temperature in K, inside every species range.

**Result:** The start temperature of the reactants in K.

### cjDetonation

**In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

**Kotlin:**

`fun cjDetonation(gamma: Double, qRt: Double): Detonation`
`fun cjDetonation(gamma: Float, qRt: Float): DetonationF32`
`fun cjDetonation(gamma: Measured, qRt: Measured): DetonationU`

**Inputs:** `gamma`, above 1, no unit. `q_rt`, the heat released divided by R times the start temperature, 0 or more, no unit.

**Result:** Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave.

### elementTotals

**In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

**Kotlin:**

`fun elementTotals(formula: DoubleArray, n: DoubleArray, b: DoubleArray): Unit`
`fun elementTotals(formula: FloatArray, n: FloatArray, b: FloatArray): Unit`

**Inputs:** `formula`, the atoms of each element in each species (one row for each element, one column for each species). `n`, the moles of each species (0 or more). `b`, the output list for the totals.

**Result:** The moles of atoms of each element, written into `b`.

### stoichiometricRatio

**In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

**Kotlin:**

`fun stoichiometricRatio(valence: DoubleArray, fuel: DoubleArray, oxidizer: DoubleArray): Double`
`fun stoichiometricRatio(valence: FloatArray, fuel: FloatArray, oxidizer: FloatArray): Float`

**Inputs:** `valence`, the signed charge number of each element. `fuel` and `oxidizer`, the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass).

**Result:** The units of oxidizer for each unit of fuel.

### equivalenceRatio

**In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

**Kotlin:**

`fun equivalenceRatio(valence: DoubleArray, fuel: DoubleArray, oxidizer: DoubleArray, ratio: Double): Double`
`fun equivalenceRatio(valence: FloatArray, fuel: FloatArray, oxidizer: FloatArray, ratio: Float): Float`

**Inputs:** `valence`, `fuel` and `oxidizer` as for `stoichiometric_ratio`. `ratio`, the units of oxidizer for each unit of fuel in your mixture, above 0.

**Result:** The equivalence ratio, with no unit.

### reactionHR

**In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

**Kotlin:**

`fun reactionHR(thermo: Array<Thermo>, nu: DoubleArray, t: Double): Double`
`fun reactionHR(thermo: Array<ThermoF32>, nu: FloatArray, t: Float): Float`

**Inputs:** `thermo`, the species. `nu`, the coefficient of each species (negative for reactants, positive for products). `t`, the temperature in K, inside the range of every species.

**Result:** The reaction enthalpy divided by R, in K.

### reactionLnKp

**In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

**Kotlin:**

`fun reactionLnKp(thermo: Array<Thermo>, nu: DoubleArray, t: Double): Double`
`fun reactionLnKp(thermo: Array<ThermoF32>, nu: FloatArray, t: Float): Float`

**Inputs:** `thermo`, the species. `nu`, the coefficient of each species (negative for reactants). `t`, the temperature in K, inside the range of every species.

**Result:** The natural logarithm of the equilibrium constant, with no unit.

### reactionSR

**In plain words:** Tells you how much the disorder of the energy changes in a reaction.

**Kotlin:**

`fun reactionSR(thermo: Array<Thermo>, nu: DoubleArray, t: Double): Double`
`fun reactionSR(thermo: Array<ThermoF32>, nu: FloatArray, t: Float): Float`

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K.

**Result:** The reaction entropy divided by R.

### reactionCpR

**In plain words:** Tells you how the heat of a reaction changes when the temperature rises.

**Kotlin:**

`fun reactionCpR(thermo: Array<Thermo>, nu: DoubleArray, t: Double): Double`
`fun reactionCpR(thermo: Array<ThermoF32>, nu: FloatArray, t: Float): Float`

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K.

**Result:** The reaction heat capacity divided by R.

### reactionLnKc

**In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

**Kotlin:**

`fun reactionLnKc(thermo: Array<Thermo>, nu: DoubleArray, t: Double, pRef: Double): Double`
`fun reactionLnKc(thermo: Array<ThermoF32>, nu: FloatArray, t: Float, pRef: Float): Float`

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K. `p_ref`, the reference pressure in Pa, above 0.

**Result:** The natural logarithm of the concentration equilibrium constant.

### arrheniusRate

**In plain words:** Tells you how fast a reaction goes at a given temperature.

**Kotlin:**

`fun arrheniusRate(a: Double, b: Double, eaR: Double, t: Double): Double`
`fun arrheniusRate(a: Float, b: Float, eaR: Float, t: Float): Float`
`fun arrheniusRate(a: Measured, b: Measured, eaR: Measured, t: Measured): Uncertain`

**Inputs:** `a`, the rate factor, above 0. `b`, the temperature exponent. `ea_r`, the activation energy divided by R in K. `t`, the temperature in K, above 0.

**Result:** The rate constant, in logarithmic form.

### reverseRateConstant

**In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

**Kotlin:**

`fun reverseRateConstant(kf: Double, lnKc: Double): Double`
`fun reverseRateConstant(kf: Float, lnKc: Float): Float`
`fun reverseRateConstant(kf: Measured, lnKc: Measured): Uncertain`

**Inputs:** `kf`, the forward rate constant, 0 or more. `ln_kc`, the natural logarithm of the concentration equilibrium constant.

**Result:** The reverse rate constant.

### rateOfProgress

**In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

**Kotlin:**

`fun rateOfProgress(kf: Double, kr: Double, conc: DoubleArray, nu: DoubleArray): Double`
`fun rateOfProgress(kf: Float, kr: Float, conc: FloatArray, nu: FloatArray): Float`

**Inputs:** `kf` and `kr`, the forward and reverse rate constants. `conc`, the concentrations (0 or more). `nu`, the signed coefficients, one for each concentration.

**Result:** The net rate.

### frozenGamma

**In plain words:** Tells you the gamma of a mixture at one temperature when its make-up stays fixed.

**Kotlin:**

`fun frozenGamma(thermo: Array<Thermo>, n: DoubleArray, t: Double): Double`
`fun frozenGamma(thermo: Array<ThermoF32>, n: FloatArray, t: Float): Float`

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside every species range.

**Result:** Gamma, with no unit.

### frozenSoundSpeed

**In plain words:** Tells you how fast sound moves in a mixture whose make-up stays fixed.

**Kotlin:**

`fun frozenSoundSpeed(thermo: Array<Thermo>, n: DoubleArray, molarMass: DoubleArray, t: Double): Double`
`fun frozenSoundSpeed(thermo: Array<ThermoF32>, n: FloatArray, molarMass: FloatArray, t: Float): Float`

**Inputs:** `thermo`, the species. `n`, the moles. `molar_mass`, the mass of one mole of each species in kg/mol, above 0. `t`, the temperature in K.

**Result:** The speed of sound in m/s.

### rocketFrozen

**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.

**Kotlin:**

`fun rocketFrozen(thermo: Array<Thermo>, n: DoubleArray, molarMass: DoubleArray, tC: Double, pcPe: Double): Rocket`
`fun rocketFrozen(thermo: Array<ThermoF32>, n: FloatArray, molarMass: FloatArray, tC: Float, pcPe: Float): RocketF32`

**Inputs:** `thermo`, the species. `n`, the moles in the chamber. `molar_mass` in kg/mol. `t_c`, the chamber temperature in K. `pc_pe`, the chamber pressure divided by the exit pressure, above 1.

**Result:** A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s).

### characteristicVelocity

**In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

**Kotlin:**

`fun characteristicVelocity(gamma: Double, rSpecific: Double, tC: Double): Double`
`fun characteristicVelocity(gamma: Float, rSpecific: Float, tC: Float): Float`
`fun characteristicVelocity(gamma: Measured, rSpecific: Measured, tC: Measured): Uncertain`

**Inputs:** `gamma`, above 1. `r_specific`, the gas constant for one kilogram, in J/(kg K), above 0. `t_c`, the chamber temperature in K, above 0.

**Result:** The characteristic velocity in m/s.

### thrustCoefficient

**In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

**Kotlin:**

`fun thrustCoefficient(gamma: Double, pePc: Double, paPc: Double, areaRatio: Double): Double`
`fun thrustCoefficient(gamma: Float, pePc: Float, paPc: Float, areaRatio: Float): Float`
`fun thrustCoefficient(gamma: Measured, pePc: Measured, paPc: Measured, areaRatio: Measured): Uncertain`

**Inputs:** `gamma`, above 1. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. `ambient_pc`, the outside pressure divided by the chamber pressure, 0 or more. `area_ratio`, the exit area divided by the throat area, at least 1.

**Result:** The thrust coefficient, with no unit.

### exhaustVelocity

**In plain words:** Tells you how fast the gas leaves the nozzle.

**Kotlin:**

`fun exhaustVelocity(gamma: Double, rSpecific: Double, tC: Double, pePc: Double): Double`
`fun exhaustVelocity(gamma: Float, rSpecific: Float, tC: Float, pePc: Float): Float`
`fun exhaustVelocity(gamma: Measured, rSpecific: Measured, tC: Measured, pePc: Measured): Uncertain`

**Inputs:** `gamma`, above 1. `r_specific` in J/(kg K), above 0. `t_c` in K, above 0. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1.

**Result:** The exit speed in m/s.

### areaRatioFromMach

**In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

**Kotlin:**

`fun areaRatioFromMach(gamma: Double, mach: Double): Double`
`fun areaRatioFromMach(gamma: Float, mach: Float): Float`
`fun areaRatioFromMach(gamma: Measured, mach: Measured): Uncertain`

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local area divided by the throat area.

### pressureRatioFromMach

**In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

**Kotlin:**

`fun pressureRatioFromMach(gamma: Double, mach: Double): Double`
`fun pressureRatioFromMach(gamma: Float, mach: Float): Float`
`fun pressureRatioFromMach(gamma: Measured, mach: Measured): Uncertain`

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local pressure divided by the chamber pressure.

### machFromAreaRatio

**In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

**Kotlin:**

`fun machFromAreaRatio(gamma: Double, areaRatio: Double, supersonic: Boolean): Double`
`fun machFromAreaRatio(gamma: Float, areaRatio: Float, supersonic: Boolean): Float`
`fun machFromAreaRatio(gamma: Measured, areaRatio: Measured, supersonic: Boolean): Uncertain`

**Inputs:** `gamma`, above 1. `area_ratio`, at least 1. `supersonic`, true for the faster answer and false for the slower one.

**Result:** The Mach number. At area ratio 1 it is 1.

### normalShock

**In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

**Kotlin:**

`fun normalShock(gamma: Double, mach: Double): Shock`
`fun normalShock(gamma: Float, mach: Float): ShockF32`
`fun normalShock(gamma: Measured, mach: Measured): ShockU`

**Inputs:** `gamma`, above 1. `mach`, the Mach number in front of the shock, at least 1.

**Result:** Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure.

### machFromShockPressureRatio

**In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

**Kotlin:**

`fun machFromShockPressureRatio(gamma: Double, p2P1: Double): Double`
`fun machFromShockPressureRatio(gamma: Float, p2P1: Float): Float`
`fun machFromShockPressureRatio(gamma: Measured, p2P1: Measured): Uncertain`

**Inputs:** `gamma`, above 1. `p2_p1`, the pressure behind the shock divided by the pressure in front, at least 1.

**Result:** The Mach number in front of the shock.

### rocketShifting

**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.

**Kotlin:**

`fun rocketShifting(system: SpeciesSystem, molarMass: DoubleArray, hR: Double, pcRatio: Double, pcPe: Double, options: Options, n: DoubleArray): Rocket`
`fun rocketShifting(system: SpeciesSystemF32, molarMass: FloatArray, hR: Float, pcRatio: Float, pcPe: Float, options: OptionsF32, n: FloatArray): RocketF32`

**Inputs:** `system`. `molar_mass` in kg/mol. `h_r`, the reactant enthalpy divided by R in mole kelvin. `pc_ratio`, the chamber pressure divided by the data pressure. `pc_pe`, the chamber pressure divided by the exit pressure, above 1. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** A rocket result, as for `rocket_frozen`. The exit moles are in `n`.

### reflectedShock

**In plain words:** Find the shock that returns from a closed wall. The gas starts and ends at rest at the wall.

**Kotlin:**

`fun reflectedShock(gamma: Double, mach: Double): ReflectedShock`
`fun reflectedShock(gamma: Float, mach: Float): ReflectedShockF32`
`fun reflectedShock(gamma: Measured, mach: Measured): ReflectedShockU`

**Inputs:** 

**Result:** 

### rocketFiniteArea

**In plain words:** Find the gas states and nozzle performance when the combustion chamber has a finite area.

**Kotlin:**

`fun rocketFiniteArea(system: SpeciesSystem, molarMass: DoubleArray, hR: Double, pinjRatio: Double, pinjPe: Double, acAt: Double, nInjector: DoubleArray, nCombustor: DoubleArray, nExit: DoubleArray): FiniteAreaRocket`
`fun rocketFiniteArea(system: SpeciesSystemF32, molarMass: FloatArray, hR: Float, pinjRatio: Float, pinjPe: Float, acAt: Float, nInjector: FloatArray, nCombustor: FloatArray, nExit: FloatArray): FiniteAreaRocketF32`

**Inputs:** 

**Result:** 

### rocketFiniteAreaWithOptions

**In plain words:** Find the finite-area chamber and nozzle result with your chosen solve limits.

**Kotlin:**

`fun rocketFiniteAreaWithOptions(system: SpeciesSystem, molarMass: DoubleArray, hR: Double, pinjRatio: Double, pinjPe: Double, acAt: Double, options: Options, nInjector: DoubleArray, nCombustor: DoubleArray, nExit: DoubleArray): FiniteAreaRocket`
`fun rocketFiniteAreaWithOptions(system: SpeciesSystemF32, molarMass: FloatArray, hR: Float, pinjRatio: Float, pinjPe: Float, acAt: Float, options: OptionsF32, nInjector: FloatArray, nCombustor: FloatArray, nExit: FloatArray): FiniteAreaRocketF32`

**Inputs:** 

**Result:** 

Not in this language: `Nasa7::new`, `Nasa9::new`, `Options::validate`, `System::new`

<!-- functions: end -->

## Release notes

Newest first.

- Install: build the Kotlin package from a checkout with the steps in the Install section.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
