# combustion, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-combustion/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-combustion/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-combustion/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-combustion/blob/main/vb/README.md)

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle.

This page is for the Swift package `RiceMathCombustion`. It is a thin layer over the C library of this project. It has no calculation of its own. This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

Add a path dependency on the `swift/` folder of this repository, then build it from the source folder:

1. Build the C library: `cargo build --release -p ricemath-combustion-capi`. The file `libricemath_combustion_capi.so` is then in `target/release/`.
2. In your `Package.swift`, add a path dependency on the `swift/` folder of this repository: `.package(path: "../ricemath-combustion/swift")`. Add the product `RiceMathCombustion` to your target.
3. Build with the folder of the C library: `swift build -Xlinker -L<full path>/target/release -Xlinker -rpath -Xlinker <full path>/target/release`.

## Quick start

This program asks for the area ratio of a nozzle at Mach 2 for a gas with gamma 1.4. Then it asks again with a standard deviation on one input. Last, it makes an input error on purpose.

```swift
import RiceMathCombustion

let ratio = try areaRatioFromMach(gamma: 1.4, mach: 2.0)
print("nozzle area ratio at Mach 2: \(ratio)")
let measured = try areaRatioFromMach(gamma: Measured(value: 1.4, stdDev: 0.01), mach: .exact(2.0))
print("with a standard deviation: \(measured.value) +/- \(measured.stdDev)")
do {
    _ = try areaRatioFromMach(gamma: 0.5, mach: 2.0)
} catch let error as CombustionError {
    print("kind: \(error.kind)")
    print("argument: \(error.argument)")
    print("field: \(error.field)")
    print("reason: \(error.reason)")
}
```

It prints:

```text
nozzle area ratio at Mach 2: 1.6875000000000004
with a standard deviation: 1.6875000000000004 +/- 0.007607648120782982
kind: invalidInput
argument: 1
field: gamma
reason: must be finite and above the lower bound
```

## Errors

Every function that can fail throws `CombustionError`. Read the error like this:

- `kind` is a value of `ErrorKind`: `invalidInput`, `outOfRange`, `noSolution`, `noConvergence`, `singular`, `nullPointer`, `panic`, `unknownError`, `badStdDev`, `badCorrelation` or `unavailable`.
- `argument` is the position of the input at fault, counted from 1. It is 0 when no input is at fault.
- `field` and `reason` name the input and tell why it failed.
- `expected`, `found`, `index`, `expectedValue` and `foundValue` hold more facts when the library gives them. Each one is `nil` when it is not set.

A species function must not stop the program: it cannot throw.

## Number types

Each function has a `Double` form. It also has a `Float` form with the same name. The types of the `Float` form have the suffix `Float`: `ThermoFloat`, `SystemFloat`, `OptionsFloat`, `EquilibriumFloat`, `DetonationFloat`, `RocketFloat` and `ShockFloat`. A function that has no number argument of its own (for example `equilibriumWorkLen`) has the name `equilibriumWorkLenFloat` for the `Float` form.

A species is `Thermo(tLow:tHigh:eval:)`. The function `eval` gives one property of the species at the temperature `t` in K. The first argument of `eval` is one of `Quantity.cpR`, `Quantity.hRT`, `Quantity.sR` and `Quantity.gRT`. A result that is an array (`n`, `b`, `work` and `a` of `solveDense`) is an `inout` argument: give an array of the right length and read it after the call. The `work` array must have the length that the `workLen` function of the same call gives.

## Numbers with an uncertainty

A call with `Measured(value:stdDev:)` for each input gives a `MeasuredResult`. `Measured.exact(x)` is an exact input. Read the result like this:

- `value` is the number, and `stdDev` is its standard deviation in the same unit.
- `note` is 0 when there is nothing to report. `noteKind` is 1 when an input is within 2 standard deviations of its limit. The result is valid. `noteKind` is 2 when the result is not available: `value` and `stdDev` are not a number. `noteInput` is the position of the input that the note names, counted from 0. `noteText(note:)` gives the text of a note.
- A negative or infinite standard deviation throws the kind `badStdDev`.

A function with several outputs (`cjDetonation`, `reflectedShock`, `normalShock`) gives a struct of `MeasuredResult` values. The functions with the suffix `Propagate` take arrays of values and standard deviations, an optional correlation matrix `corr` (n by n, row by row) and `gradient: true` for the partial derivatives. They give `Propagated` (or `PropagatedFloat`) with `value`, `stdDev`, `note` and `gradient`.

## Functions

The table has one line for each function. The `Float` and `Measured` forms share the line of the plain function.

<!-- functions: begin, written by tools/gen_swift.py -->

| Function | Inputs | Result |
| --- | --- | --- |
| `equilibriumWorkLen` | `elements`, the number of elements. `species`, the number of species. | The length that the `work` list must have. Also: `Float`. |
| `mixtureCpR` | `thermo`, the species. `n`, the moles of each species (0 or more, total above 0). `t`, the temperature in K, above 0 and inside the range of each species. | The heat capacity divided by R, in the unit of `n` (moles). Also: `Float`. |
| `mixtureHR` | `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species. | The enthalpy divided by R, in mole kelvin. Also: `Float`. |
| `mixtureSR` | `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K. `p_ratio`, the pressure divided by the pressure of the species data, above 0, no unit. | The entropy divided by R, with the term for the mixing of the species. Also: `Float`. |
| `temperatureFromEnthalpy` | `thermo`, the species. `n`, the moles (0 or more, total above 0). `h_r`, the enthalpy divided by R in mole kelvin. It must lie between the values at the two ends of the common temperature range. | The temperature in K. Also: `Float`. |
| `temperatureFromEntropy` | `thermo`, the species. `n`, the moles. `s_r`, the entropy divided by R. `p_ratio`, the new pressure divided by the data pressure, above 0, no unit. | The temperature in K. Also: `Float`. |
| `equilibriumTp` | `system`, the species and the atom totals. `t`, the temperature in K, inside every species range. `p_ratio`, the pressure divided by the data pressure, above 0. `options`, the iteration settings. `n`, the list that receives the moles of each species. `work`, the work list. | The temperature, the total moles and the number of iterations. The moles of each species are in `n`. Also: `Float`. |
| `equilibriumHp` | `system`. `h_r`, the enthalpy divided by R in mole kelvin. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`. | The temperature, the total moles and the iterations. The moles are in `n`. Also: `Float`. |
| `equilibriumSp` | `system`. `s_r`, the entropy divided by R. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`. | The temperature, the total moles and the iterations. The moles are in `n`. Also: `Float`. |
| `equilibriumNewtonWorkLen` | Element and species counts. | See the description. Also: `Float`. |
| `equilibriumDerivativesWorkLen` | Element and species counts. | See the description. Also: `Float`. |
| `equilibriumCondensedWorkLen` | Element and species counts; the size expression must fit `usize`. | Number of float values, not bytes. No error is returned. Also: `Float`. |
| `equilibriumIonsWorkLen` | Element and species counts; the size expression must fit `usize`. | Number of float values. No error is returned. Also: `Float`. |
| `equilibriumNewtonTp` | A system, temperature in K, positive reference-pressure ratio, options, output moles and workspace. | See the description. Also: `Float`. |
| `equilibriumNewtonHp` | A system, enthalpy/R in mol K, positive reference-pressure ratio, starting temperature in K, options, output moles and workspace. | See the description. Also: `Float`. |
| `equilibriumNewtonSp` | A system, entropy/R in mol, positive reference-pressure ratio, starting temperature in K, options, output moles and workspace. | See the description. Also: `Float`. |
| `equilibriumDerivatives` | A system, temperature in K, positive reference-pressure ratio, options, output moles and workspace. | See the description. Also: `Float`. |
| `equilibriumSoundSpeed` | A system, temperature in K, positive reference-pressure ratio, species masses in kg/mol, options, output moles and derivative workspace. | See the description. Also: `Float`. |
| `equilibriumCondensedTp` | A Rust `System`, number of gas species, temperature in K, positive pressure | Equilibrium temperature, gas mole total and iteration count; `n` receives mol amounts. Also: `Float`. |
| `equilibriumIonsTp` | A Rust `System`, integer charges per species (positive for cations), electron | Gas total including electrons, temperature, iteration count and mol amounts in `n`. Also: `Float`. |
| `solveDense` | `n`, the number of equations, at least 1. `a`, the `n` by `n` numbers, row by row. `b`, the `n` right-hand numbers. | Nothing. The answer replaces `b`. Also: `Float`. |
| `mixtureUR` | `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species. | The internal energy divided by R, in mole kelvin. Also: `Float`. |
| `flameTemperatureHp` | `thermo`, the species. `reactants` and `products`, the moles of each species (0 or more, totals above 0). `t_reactants`, the start temperature in K, inside the common range. | The flame temperature in K. Also: `Float`. |
| `flameTemperatureUv` | `thermo`, the species. `reactants` and `products`, the moles. `t_reactants`, the start temperature in K, inside the common range. | The flame temperature in K. Also: `Float`. |
| `explosionPressureRatio` | `reactants` and `products`, the moles (equal lengths, totals above 0). `t_reactants` and `t_products`, the temperatures in K, above 0. | The final pressure divided by the start pressure, with no unit. Also: `Float`. |
| `flameTemperatureHpLoss` | As `flame_temperature_hp`, plus `heat_loss_r`, the heat removed divided by R in mole kelvin. A negative number adds heat. | The flame temperature in K. Also: `Float`. |
| `preheatTemperatureHp` | `thermo`, the species. `reactants` and `products`, the moles. `t_flame`, the wanted flame temperature in K, inside every species range. | The start temperature of the reactants in K. Also: `Float`. |
| `cjDetonation` | `gamma`, above 1, no unit. `q_rt`, the heat released divided by R times the start temperature, 0 or more, no unit. | Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave. Also: `Float`, `Measured` (result `MeasuredResult`), `cjDetonationPropagate` (arrays and a correlation matrix). |
| `elementTotals` | `formula`, the atoms of each element in each species (one row for each element, one column for each species). `n`, the moles of each species (0 or more). `b`, the output list for the totals. | The moles of atoms of each element, written into `b`. Also: `Float`. |
| `stoichiometricRatio` | `valence`, the signed charge number of each element. `fuel` and `oxidizer`, the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass). | The units of oxidizer for each unit of fuel. Also: `Float`. |
| `equivalenceRatio` | `valence`, `fuel` and `oxidizer` as for `stoichiometric_ratio`. `ratio`, the units of oxidizer for each unit of fuel in your mixture, above 0. | The equivalence ratio, with no unit. Also: `Float`. |
| `reactionHR` | `thermo`, the species. `nu`, the coefficient of each species (negative for reactants, positive for products). `t`, the temperature in K, inside the range of every species. | The reaction enthalpy divided by R, in K. Also: `Float`. |
| `reactionLnKp` | `thermo`, the species. `nu`, the coefficient of each species (negative for reactants). `t`, the temperature in K, inside the range of every species. | The natural logarithm of the equilibrium constant, with no unit. Also: `Float`. |
| `reactionSR` | `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K. | The reaction entropy divided by R. Also: `Float`. |
| `reactionCpR` | `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K. | The reaction heat capacity divided by R. Also: `Float`. |
| `reactionLnKc` | `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K. `p_ref`, the reference pressure in Pa, above 0. | The natural logarithm of the concentration equilibrium constant. Also: `Float`. |
| `arrheniusRate` | `a`, the rate factor, above 0. `b`, the temperature exponent. `ea_r`, the activation energy divided by R in K. `t`, the temperature in K, above 0. | The rate constant, in logarithmic form. Also: `Float`, `Measured` (result `MeasuredResult`), `arrheniusRatePropagate` (arrays and a correlation matrix). |
| `reverseRateConstant` | `kf`, the forward rate constant, 0 or more. `ln_kc`, the natural logarithm of the concentration equilibrium constant. | The reverse rate constant. Also: `Float`, `Measured` (result `MeasuredResult`), `reverseRateConstantPropagate` (arrays and a correlation matrix). |
| `rateOfProgress` | `kf` and `kr`, the forward and reverse rate constants. `conc`, the concentrations (0 or more). `nu`, the signed coefficients, one for each concentration. | The net rate. Also: `Float`. |
| `reflectedShock` | Closed-end reflected shock; ratios are region 3 over region 2. | See the description. Also: `Float`, `Measured` (result `MeasuredResult`), `reflectedShockPropagate` (arrays and a correlation matrix). |
| `rocketFiniteArea` | Equilibrium finite-area combustor and nozzle; default options. | See the description. Also: `Float`. |
| `rocketFiniteAreaWithOptions` | Equilibrium finite-area combustor and nozzle; caller options. | See the description. Also: `Float`. |
| `frozenGamma` | `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside every species range. | Gamma, with no unit. Also: `Float`. |
| `frozenSoundSpeed` | `thermo`, the species. `n`, the moles. `molar_mass`, the mass of one mole of each species in kg/mol, above 0. `t`, the temperature in K. | The speed of sound in m/s. Also: `Float`. |
| `rocketFrozen` | `thermo`, the species. `n`, the moles in the chamber. `molar_mass` in kg/mol. `t_c`, the chamber temperature in K. `pc_pe`, the chamber pressure divided by the exit pressure, above 1. | A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s). Also: `Float`. |
| `characteristicVelocity` | `gamma`, above 1. `r_specific`, the gas constant for one kilogram, in J/(kg K), above 0. `t_c`, the chamber temperature in K, above 0. | The characteristic velocity in m/s. Also: `Float`, `Measured` (result `MeasuredResult`), `characteristicVelocityPropagate` (arrays and a correlation matrix). |
| `thrustCoefficient` | `gamma`, above 1. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. `ambient_pc`, the outside pressure divided by the chamber pressure, 0 or more. `area_ratio`, the exit area divided by the throat area, at least 1. | The thrust coefficient, with no unit. Also: `Float`, `Measured` (result `MeasuredResult`), `thrustCoefficientPropagate` (arrays and a correlation matrix). |
| `exhaustVelocity` | `gamma`, above 1. `r_specific` in J/(kg K), above 0. `t_c` in K, above 0. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. | The exit speed in m/s. Also: `Float`, `Measured` (result `MeasuredResult`), `exhaustVelocityPropagate` (arrays and a correlation matrix). |
| `areaRatioFromMach` | `gamma`, above 1. `mach`, above 0. | The local area divided by the throat area. Also: `Float`, `Measured` (result `MeasuredResult`), `areaRatioFromMachPropagate` (arrays and a correlation matrix). |
| `pressureRatioFromMach` | `gamma`, above 1. `mach`, above 0. | The local pressure divided by the chamber pressure. Also: `Float`, `Measured` (result `MeasuredResult`), `pressureRatioFromMachPropagate` (arrays and a correlation matrix). |
| `machFromAreaRatio` | `gamma`, above 1. `area_ratio`, at least 1. `supersonic`, true for the faster answer and false for the slower one. | The Mach number. At area ratio 1 it is 1. Also: `Float`, `Measured` (result `MeasuredResult`), `machFromAreaRatioPropagate` (arrays and a correlation matrix). |
| `normalShock` | `gamma`, above 1. `mach`, the Mach number in front of the shock, at least 1. | Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure. Also: `Float`, `Measured` (result `MeasuredResult`), `normalShockPropagate` (arrays and a correlation matrix). |
| `machFromShockPressureRatio` | `gamma`, above 1. `p2_p1`, the pressure behind the shock divided by the pressure in front, at least 1. | The Mach number in front of the shock. Also: `Float`, `Measured` (result `MeasuredResult`), `machFromShockPressureRatioPropagate` (arrays and a correlation matrix). |
| `rocketShifting` | `system`. `molar_mass` in kg/mol. `h_r`, the reactant enthalpy divided by R in mole kelvin. `pc_ratio`, the chamber pressure divided by the data pressure. `pc_pe`, the chamber pressure divided by the exit pressure, above 1. `options`. `n` and `work` as for `equilibrium_tp`. | A rocket result, as for `rocket_frozen`. The exit moles are in `n`. Also: `Float`. |
| `falloffRateLindemann` | Lindemann falloff rate constant. | See the description. Also: `Float`, `Measured` (result `MeasuredResult`), `falloffRateLindemannPropagate` (arrays and a correlation matrix). |
| `falloffRateTroe` | Troe falloff rate constant; `has_t2` is 0 or 1 and `t2` is read only when 1. | See the description. Also: `Float`, `Measured` (result `MeasuredResult`), `falloffRateTroePropagate` (arrays and a correlation matrix). |
| `falloffRateSri` | SRI falloff rate constant. | See the description. Also: `Float`, `Measured` (result `MeasuredResult`), `falloffRateSriPropagate` (arrays and a correlation matrix). |
| `errorKind` | Returns the low-byte error kind. | See the description. |
| `errorKindName` | Returns a static nul-terminated error kind name. | See the description. |
| `version` | Returns the static nul-terminated core version. | See the description. |
| `noteText` | The i64 form of rm_combustion_mach_from_shock_pressure_ratio; rounded result. | See the description. |

### equilibriumWorkLen

**In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

**Swift:**

`func equilibriumWorkLen(elements: Int, species: Int) throws -> Int`

**Inputs:** `elements`, the number of elements. `species`, the number of species.

**Result:** The length that the `work` list must have.

### mixtureCpR

**In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

**Swift:**

`func mixtureCpR(thermo: [Thermo], n: [Double], t: Double) throws -> Double`

**Inputs:** `thermo`, the species. `n`, the moles of each species (0 or more, total above 0). `t`, the temperature in K, above 0 and inside the range of each species.

**Result:** The heat capacity divided by R, in the unit of `n` (moles).

### mixtureHR

**In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

**Swift:**

`func mixtureHR(thermo: [Thermo], n: [Double], t: Double) throws -> Double`

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species.

**Result:** The enthalpy divided by R, in mole kelvin.

### mixtureSR

**In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

**Swift:**

`func mixtureSR(thermo: [Thermo], n: [Double], t: Double, pRatio: Double) throws -> Double`

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K. `p_ratio`, the pressure divided by the pressure of the species data, above 0, no unit.

**Result:** The entropy divided by R, with the term for the mixing of the species.

### temperatureFromEnthalpy

**In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

**Swift:**

`func temperatureFromEnthalpy(thermo: [Thermo], n: [Double], hR: Double) throws -> Double`

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `h_r`, the enthalpy divided by R in mole kelvin. It must lie between the values at the two ends of the common temperature range.

**Result:** The temperature in K.

### temperatureFromEntropy

**In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

**Swift:**

`func temperatureFromEntropy(thermo: [Thermo], n: [Double], sR: Double, pRatio: Double) throws -> Double`

**Inputs:** `thermo`, the species. `n`, the moles. `s_r`, the entropy divided by R. `p_ratio`, the new pressure divided by the data pressure, above 0, no unit.

**Result:** The temperature in K.

### equilibriumTp

**In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

**Swift:**

`func equilibriumTp(system: System, t: Double, pRatio: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Equilibrium`

**Inputs:** `system`, the species and the atom totals. `t`, the temperature in K, inside every species range. `p_ratio`, the pressure divided by the data pressure, above 0. `options`, the iteration settings. `n`, the list that receives the moles of each species. `work`, the work list.

**Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`.

### equilibriumHp

**In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

**Swift:**

`func equilibriumHp(system: System, hR: Double, pRatio: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Equilibrium`

**Inputs:** `system`. `h_r`, the enthalpy divided by R in mole kelvin. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** The temperature, the total moles and the iterations. The moles are in `n`.

### equilibriumSp

**In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

**Swift:**

`func equilibriumSp(system: System, sR: Double, pRatio: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Equilibrium`

**Inputs:** `system`. `s_r`, the entropy divided by R. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** The temperature, the total moles and the iterations. The moles are in `n`.

### equilibriumNewtonWorkLen

**In plain words:** Count Newton work values.

**Swift:**

`func equilibriumNewtonWorkLen(elements: Int, species: Int) throws -> Int`

**Inputs:** Element and species counts.

**Result:** See the description.

### equilibriumDerivativesWorkLen

**In plain words:** Count derivative work values.

**Swift:**

`func equilibriumDerivativesWorkLen(elements: Int, species: Int) throws -> Int`

**Inputs:** Element and species counts.

**Result:** See the description.

### equilibriumCondensedWorkLen

**In plain words:** Tells you how much work memory to reserve for phase equilibrium.

**Swift:**

`func equilibriumCondensedWorkLen(elements: Int, species: Int) throws -> Int`

**Inputs:** Element and species counts; the size expression must fit `usize`.

**Result:** Number of float values, not bytes. No error is returned.

### equilibriumIonsWorkLen

**In plain words:** Tells you how much work memory to reserve for ion equilibrium.

**Swift:**

`func equilibriumIonsWorkLen(elements: Int, species: Int) throws -> Int`

**Inputs:** Element and species counts; the size expression must fit `usize`.

**Result:** Number of float values. No error is returned.

### equilibriumNewtonTp

**In plain words:** Solve at fixed temperature and pressure.

**Swift:**

`func equilibriumNewtonTp(system: System, t: Double, pRatio: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Equilibrium`

**Inputs:** A system, temperature in K, positive reference-pressure ratio, options, output moles and workspace.

**Result:** See the description.

### equilibriumNewtonHp

**In plain words:** Solve at fixed enthalpy and pressure.

**Swift:**

`func equilibriumNewtonHp(system: System, hR: Double, pRatio: Double, tStart: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Equilibrium`

**Inputs:** A system, enthalpy/R in mol K, positive reference-pressure ratio, starting temperature in K, options, output moles and workspace.

**Result:** See the description.

### equilibriumNewtonSp

**In plain words:** Solve at fixed entropy and pressure.

**Swift:**

`func equilibriumNewtonSp(system: System, sR: Double, pRatio: Double, tStart: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Equilibrium`

**Inputs:** A system, entropy/R in mol, positive reference-pressure ratio, starting temperature in K, options, output moles and workspace.

**Result:** See the description.

### equilibriumDerivatives

**In plain words:** Find heat capacity and sound gamma at equilibrium.

**Swift:**

`func equilibriumDerivatives(system: System, t: Double, pRatio: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> EquilibriumDerivatives`

**Inputs:** A system, temperature in K, positive reference-pressure ratio, options, output moles and workspace.

**Result:** See the description.

### equilibriumSoundSpeed

**In plain words:** Find sound speed at equilibrium.

**Swift:**

`func equilibriumSoundSpeed(system: System, t: Double, pRatio: Double, molarMass: [Double], options: Options, n: inout [Double], work: inout [Double]) throws -> Double`

**Inputs:** A system, temperature in K, positive reference-pressure ratio, species masses in kg/mol, options, output moles and derivative workspace.

**Result:** See the description.

### equilibriumCondensedTp

**In plain words:** Finds the gas and solid or liquid amounts at a given temperature and pressure.

**Swift:**

`func equilibriumCondensedTp(system: System, gasSpecies: Int, t: Double, pRatio: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Equilibrium`

**Inputs:** A Rust `System`, number of gas species, temperature in K, positive pressure

**Result:** Equilibrium temperature, gas mole total and iteration count; `n` receives mol amounts.

### equilibriumIonsTp

**In plain words:** Finds charged gas amounts while keeping total charge zero.

**Swift:**

`func equilibriumIonsTp(system: System, charges: [Double], electron: Int, t: Double, pRatio: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Equilibrium`

**Inputs:** A Rust `System`, integer charges per species (positive for cations), electron

**Result:** Gas total including electrons, temperature, iteration count and mol amounts in `n`.

### solveDense

**In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

**Swift:**

`func solveDense(n: Int, a: inout [Double], b: inout [Double]) throws -> Void`

**Inputs:** `n`, the number of equations, at least 1. `a`, the `n` by `n` numbers, row by row. `b`, the `n` right-hand numbers.

**Result:** Nothing. The answer replaces `b`.

### mixtureUR

**In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

**Swift:**

`func mixtureUR(thermo: [Thermo], n: [Double], t: Double) throws -> Double`

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species.

**Result:** The internal energy divided by R, in mole kelvin.

### flameTemperatureHp

**In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

**Swift:**

`func flameTemperatureHp(thermo: [Thermo], reactants: [Double], tReactants: Double, products: [Double]) throws -> Double`

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles of each species (0 or more, totals above 0). `t_reactants`, the start temperature in K, inside the common range.

**Result:** The flame temperature in K.

### flameTemperatureUv

**In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

**Swift:**

`func flameTemperatureUv(thermo: [Thermo], reactants: [Double], tReactants: Double, products: [Double]) throws -> Double`

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles. `t_reactants`, the start temperature in K, inside the common range.

**Result:** The flame temperature in K.

### explosionPressureRatio

**In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

**Swift:**

`func explosionPressureRatio(reactants: [Double], tReactants: Double, products: [Double], tProducts: Double) throws -> Double`

**Inputs:** `reactants` and `products`, the moles (equal lengths, totals above 0). `t_reactants` and `t_products`, the temperatures in K, above 0.

**Result:** The final pressure divided by the start pressure, with no unit.

### flameTemperatureHpLoss

**In plain words:** Tells you how hot a flame gets at constant pressure when some heat leaves the flame.

**Swift:**

`func flameTemperatureHpLoss(thermo: [Thermo], reactants: [Double], tReactants: Double, products: [Double], heatLossR: Double) throws -> Double`

**Inputs:** As `flame_temperature_hp`, plus `heat_loss_r`, the heat removed divided by R in mole kelvin. A negative number adds heat.

**Result:** The flame temperature in K.

### preheatTemperatureHp

**In plain words:** Tells you how warm you must heat the reactants to reach a flame temperature that you want.

**Swift:**

`func preheatTemperatureHp(thermo: [Thermo], reactants: [Double], products: [Double], tFlame: Double) throws -> Double`

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles. `t_flame`, the wanted flame temperature in K, inside every species range.

**Result:** The start temperature of the reactants in K.

### cjDetonation

**In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

**Swift:**

`func cjDetonation(gamma: Double, qRt: Double) throws -> Detonation`

**Inputs:** `gamma`, above 1, no unit. `q_rt`, the heat released divided by R times the start temperature, 0 or more, no unit.

**Result:** Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave.

### elementTotals

**In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

**Swift:**

`func elementTotals(formula: [Double], n: [Double], b: inout [Double]) throws -> Void`

**Inputs:** `formula`, the atoms of each element in each species (one row for each element, one column for each species). `n`, the moles of each species (0 or more). `b`, the output list for the totals.

**Result:** The moles of atoms of each element, written into `b`.

### stoichiometricRatio

**In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

**Swift:**

`func stoichiometricRatio(valence: [Double], fuel: [Double], oxidizer: [Double]) throws -> Double`

**Inputs:** `valence`, the signed charge number of each element. `fuel` and `oxidizer`, the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass).

**Result:** The units of oxidizer for each unit of fuel.

### equivalenceRatio

**In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

**Swift:**

`func equivalenceRatio(valence: [Double], fuel: [Double], oxidizer: [Double], ratio: Double) throws -> Double`

**Inputs:** `valence`, `fuel` and `oxidizer` as for `stoichiometric_ratio`. `ratio`, the units of oxidizer for each unit of fuel in your mixture, above 0.

**Result:** The equivalence ratio, with no unit.

### reactionHR

**In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

**Swift:**

`func reactionHR(thermo: [Thermo], nu: [Double], t: Double) throws -> Double`

**Inputs:** `thermo`, the species. `nu`, the coefficient of each species (negative for reactants, positive for products). `t`, the temperature in K, inside the range of every species.

**Result:** The reaction enthalpy divided by R, in K.

### reactionLnKp

**In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

**Swift:**

`func reactionLnKp(thermo: [Thermo], nu: [Double], t: Double) throws -> Double`

**Inputs:** `thermo`, the species. `nu`, the coefficient of each species (negative for reactants). `t`, the temperature in K, inside the range of every species.

**Result:** The natural logarithm of the equilibrium constant, with no unit.

### reactionSR

**In plain words:** Tells you how much the disorder of the energy changes in a reaction.

**Swift:**

`func reactionSR(thermo: [Thermo], nu: [Double], t: Double) throws -> Double`

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K.

**Result:** The reaction entropy divided by R.

### reactionCpR

**In plain words:** Tells you how the heat of a reaction changes when the temperature rises.

**Swift:**

`func reactionCpR(thermo: [Thermo], nu: [Double], t: Double) throws -> Double`

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K.

**Result:** The reaction heat capacity divided by R.

### reactionLnKc

**In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

**Swift:**

`func reactionLnKc(thermo: [Thermo], nu: [Double], t: Double, pRef: Double) throws -> Double`

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K. `p_ref`, the reference pressure in Pa, above 0.

**Result:** The natural logarithm of the concentration equilibrium constant.

### arrheniusRate

**In plain words:** Tells you how fast a reaction goes at a given temperature.

**Swift:**

`func arrheniusRate(a: Double, b: Double, eaR: Double, t: Double) throws -> Double`

**Inputs:** `a`, the rate factor, above 0. `b`, the temperature exponent. `ea_r`, the activation energy divided by R in K. `t`, the temperature in K, above 0.

**Result:** The rate constant, in logarithmic form.

### reverseRateConstant

**In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

**Swift:**

`func reverseRateConstant(kf: Double, lnKc: Double) throws -> Double`

**Inputs:** `kf`, the forward rate constant, 0 or more. `ln_kc`, the natural logarithm of the concentration equilibrium constant.

**Result:** The reverse rate constant.

### rateOfProgress

**In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

**Swift:**

`func rateOfProgress(kf: Double, kr: Double, conc: [Double], nu: [Double]) throws -> Double`

**Inputs:** `kf` and `kr`, the forward and reverse rate constants. `conc`, the concentrations (0 or more). `nu`, the signed coefficients, one for each concentration.

**Result:** The net rate.

### reflectedShock

**In plain words:** Find the shock that returns from a closed wall. The gas starts and ends at rest at the wall.

**Swift:**

`func reflectedShock(gamma: Double, mach: Double) throws -> ReflectedShock`

**Inputs:** Closed-end reflected shock; ratios are region 3 over region 2.

**Result:** See the description.

### rocketFiniteArea

**In plain words:** Find the gas states and nozzle performance when the combustion chamber has a finite area.

**Swift:**

`func rocketFiniteArea(system: System, molarMass: [Double], hR: Double, pinjRatio: Double, pinjPe: Double, acAt: Double, nInjector: inout [Double], nCombustor: inout [Double], nExit: inout [Double], work: inout [Double]) throws -> FiniteAreaRocket`

**Inputs:** Equilibrium finite-area combustor and nozzle; default options.

**Result:** See the description.

### rocketFiniteAreaWithOptions

**In plain words:** Find the finite-area chamber and nozzle result with your chosen solve limits.

**Swift:**

`func rocketFiniteAreaWithOptions(system: System, molarMass: [Double], hR: Double, pinjRatio: Double, pinjPe: Double, acAt: Double, options: Options, nInjector: inout [Double], nCombustor: inout [Double], nExit: inout [Double], work: inout [Double]) throws -> FiniteAreaRocket`

**Inputs:** Equilibrium finite-area combustor and nozzle; caller options.

**Result:** See the description.

### frozenGamma

**In plain words:** Tells you the gamma of a mixture at one temperature when its make-up stays fixed.

**Swift:**

`func frozenGamma(thermo: [Thermo], n: [Double], t: Double) throws -> Double`

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside every species range.

**Result:** Gamma, with no unit.

### frozenSoundSpeed

**In plain words:** Tells you how fast sound moves in a mixture whose make-up stays fixed.

**Swift:**

`func frozenSoundSpeed(thermo: [Thermo], n: [Double], molarMass: [Double], t: Double) throws -> Double`

**Inputs:** `thermo`, the species. `n`, the moles. `molar_mass`, the mass of one mole of each species in kg/mol, above 0. `t`, the temperature in K.

**Result:** The speed of sound in m/s.

### rocketFrozen

**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.

**Swift:**

`func rocketFrozen(thermo: [Thermo], n: [Double], molarMass: [Double], tC: Double, pcPe: Double) throws -> Rocket`

**Inputs:** `thermo`, the species. `n`, the moles in the chamber. `molar_mass` in kg/mol. `t_c`, the chamber temperature in K. `pc_pe`, the chamber pressure divided by the exit pressure, above 1.

**Result:** A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s).

### characteristicVelocity

**In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

**Swift:**

`func characteristicVelocity(gamma: Double, rSpecific: Double, tC: Double) throws -> Double`

**Inputs:** `gamma`, above 1. `r_specific`, the gas constant for one kilogram, in J/(kg K), above 0. `t_c`, the chamber temperature in K, above 0.

**Result:** The characteristic velocity in m/s.

### thrustCoefficient

**In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

**Swift:**

`func thrustCoefficient(gamma: Double, pePc: Double, paPc: Double, areaRatio: Double) throws -> Double`

**Inputs:** `gamma`, above 1. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. `ambient_pc`, the outside pressure divided by the chamber pressure, 0 or more. `area_ratio`, the exit area divided by the throat area, at least 1.

**Result:** The thrust coefficient, with no unit.

### exhaustVelocity

**In plain words:** Tells you how fast the gas leaves the nozzle.

**Swift:**

`func exhaustVelocity(gamma: Double, rSpecific: Double, tC: Double, pePc: Double) throws -> Double`

**Inputs:** `gamma`, above 1. `r_specific` in J/(kg K), above 0. `t_c` in K, above 0. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1.

**Result:** The exit speed in m/s.

### areaRatioFromMach

**In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

**Swift:**

`func areaRatioFromMach(gamma: Double, mach: Double) throws -> Double`

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local area divided by the throat area.

### pressureRatioFromMach

**In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

**Swift:**

`func pressureRatioFromMach(gamma: Double, mach: Double) throws -> Double`

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local pressure divided by the chamber pressure.

### machFromAreaRatio

**In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

**Swift:**

`func machFromAreaRatio(gamma: Double, areaRatio: Double, supersonic: Bool) throws -> Double`

**Inputs:** `gamma`, above 1. `area_ratio`, at least 1. `supersonic`, true for the faster answer and false for the slower one.

**Result:** The Mach number. At area ratio 1 it is 1.

### normalShock

**In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

**Swift:**

`func normalShock(gamma: Double, mach: Double) throws -> Shock`

**Inputs:** `gamma`, above 1. `mach`, the Mach number in front of the shock, at least 1.

**Result:** Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure.

### machFromShockPressureRatio

**In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

**Swift:**

`func machFromShockPressureRatio(gamma: Double, p2P1: Double) throws -> Double`

**Inputs:** `gamma`, above 1. `p2_p1`, the pressure behind the shock divided by the pressure in front, at least 1.

**Result:** The Mach number in front of the shock.

### rocketShifting

**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.

**Swift:**

`func rocketShifting(system: System, molarMass: [Double], hR: Double, pcRatio: Double, pcPe: Double, options: Options, n: inout [Double], work: inout [Double]) throws -> Rocket`

**Inputs:** `system`. `molar_mass` in kg/mol. `h_r`, the reactant enthalpy divided by R in mole kelvin. `pc_ratio`, the chamber pressure divided by the data pressure. `pc_pe`, the chamber pressure divided by the exit pressure, above 1. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** A rocket result, as for `rocket_frozen`. The exit moles are in `n`.

Not in this language: `Nasa7::new`, `Nasa9::new`, `Options::validate`, `System::new`

<!-- functions: end -->

## Release notes

For release history, see the project changelog.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
