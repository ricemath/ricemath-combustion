# combustion, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-combustion/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-combustion/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-combustion/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-combustion/blob/main/vb/README.md)

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle.

This page is for the PHP package `ricemath/combustion`. It calls the C library of this project with the FFI extension of PHP. It needs PHP 8.2 or newer with `ext-ffi`. It has no other package. It works with PHP 8.2 to 8.5 and with `error_reporting(E_ALL)`.

## Install

The package is not in a package index. Take it from a copy of the repository.

1. Copy the `php/` folder of the repository to your project, for example to `libs/combustion`.
2. Build the C library with cargo, in the root of the repository:

   ```sh
   cargo build --release -p ricemath-combustion-capi
   ```

   This makes `target/release/libricemath_combustion_capi.so` (`.dylib` on macOS, `ricemath_combustion_capi.dll` on Windows).
3. Tell Composer where the package is. Add a path repository to the `composer.json` of your project, and ask for the package:

   ```json
   {
       "repositories": [{"type": "path", "url": "libs/combustion"}],
       "require": {"ricemath/combustion": "*@dev"}
   }
   ```

   Then run `composer update ricemath/combustion`. Composer makes `vendor/autoload.php`.
4. Put the C library where the package can find it. The package looks in this order and uses the first file that loads:
   1. The file that the environment variable `RICEMATH_COMBUSTION_LIB` names.
   2. The folder `lib/` of the package (`libs/combustion/lib/`).
   3. The search path of the system (for example `LD_LIBRARY_PATH` or `/usr/lib`).

   When no file loads, the package throws `CombustionException` of the kind `LibraryNotFound`. The message lists each place that it tried, in order.

### The `ffi.enable` setting and a web server

PHP turns the FFI extension on only for the command line by default (`ffi.enable=preload`). A web server (PHP-FPM, Apache) then refuses `FFI::cdef`, which this package needs. To use the package in a web server, set `ffi.enable=1` in `php.ini` for that server, and install the package only from code that you trust, because FFI lets PHP code call any function of any library. The setting `ffi.enable=preload` is not enough: the package loads the C library at run time and does not support preloading. The package loads the library once for each PHP process, so each PHP-FPM worker pays the cost once.

For a script on the command line, add the setting to the command: `php -d ffi.enable=1 example.php`.

## Quick start

This program makes a plain call, a call with a standard deviation, and an input error on purpose. Save it as `example.php` next to `vendor/`.

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Combustion\Combustion;
use RiceMath\Combustion\CombustionException;
use RiceMath\Combustion\Measured;

// A plain call: the area ratio of a nozzle at Mach 2 for a gas with gamma 1.4.
$ratio = Combustion::areaRatioFromMach(1.4, 2.0);
printf("nozzle area ratio at Mach 2: %.4f\n", $ratio);

// A call with a standard deviation: the rate constant of a reaction at 1000 K.
$k = Combustion::arrheniusRateU(
    new Measured(1.0e10, 1.0e9),
    Measured::exact(0.5),
    new Measured(8000.0, 50.0),
    new Measured(1000.0, 5.0),
);
printf("rate constant: %.4e, standard deviation: %.3e, note: %d\n", $k->value, $k->stdDev, $k->note);

// An input error on purpose: gamma must be above 1.
try {
    Combustion::areaRatioFromMach(0.5, 2.0);
} catch (CombustionException $e) {
    echo "kind: {$e->kind->name}\n";
    echo "argument: {$e->argument}\n";
    echo "field: {$e->field}\n";
    echo "reason: {$e->reason}\n";
}
```

Run it:

```sh
RICEMATH_COMBUSTION_LIB=target/release/libricemath_combustion_capi.so php -d ffi.enable=1 example.php
```

It prints:

```text
nozzle area ratio at Mach 2: 1.6875
rate constant: 1.0608e+8, standard deviation: 1.269e+7, note: 0
kind: InvalidInput
argument: 1
field: gamma
reason: must be finite and above the lower bound
```

## Errors

Every method that can fail throws `CombustionException`. It extends `RuntimeException`. Read the error like this:

- `$e->kind` is a case of the enum `ErrorKind`: `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence`, `Singular`, `NullPointer`, `Panic`, `UnknownError`, `BadStdDev`, `BadCorrelation`, `Unavailable` or `LibraryNotFound` (the C library file was not found).
- `$e->argument` is the position of the input at fault, counted from 1. It is 0 when no input is at fault.
- `$e->field` and `$e->reason` name the input and tell why it failed.
- `$e->expected`, `$e->found`, `$e->index`, `$e->expectedValue` and `$e->foundValue` give the numbers of the library. A number that the library did not set is `null`.

The package never gives you a status code of the C library as a number. A list with the wrong length, or an object of the wrong class, throws `InvalidArgumentException` or `TypeError` before the C library runs. If your species callback throws an exception, the package stops the solve and throws that same exception again from the method.

## Number types

Each function has a `double` form. Where the C library has an `f32` form, the method has the suffix `F32` (for example `areaRatioFromMachF32`). The `F32` method takes the same PHP numbers and gives PHP numbers; the library computes in single precision.

A species is `new Thermo($tLow, $tHigh, $eval)`. The function `$eval(int $quantity, float $t): float` gives one property of the species at the temperature `$t` in K. The `quantity` is 0 for the heat capacity divided by R, 1 for the enthalpy divided by R times T, 2 for the entropy divided by R, and 3 for the Gibbs energy divided by R times T. A problem is `new System($thermo, $formula, $b)`: the list of species, the formula matrix (elements by species, row by row) and the element totals. The solver settings are `new Options($tol, $maxIter)`.

A list argument that is also a result (`$n`, `$b` of `elementTotals`, and `$a` and `$b` of `solveDense`) is passed by reference and is changed in place. The equilibrium methods take `$n` as the first guess and write the moles into it. They make the work space themselves.

## Numbers with a standard deviation

The methods with the suffix `U` and the methods with the suffix `Propagate` give a result and its standard deviation. A plain call does not change.

- `new Measured($value, $stdDev)` is one input. The standard deviation has the unit of the value. `Measured::exact($value)` is an exact input (standard deviation 0).
- A `U` method takes one `Measured` for each input, in the order of the plain function. It returns a `MeasuredOut` with `value`, `stdDev` and `note`. A method with several results (`cjDetonationU`, `reflectedShockU`, `normalShockU`) returns an object with one `MeasuredOut` for each result.
- The `note` is 0 when there is nothing to report. A note of the kind 1 (`near_limit`) says that an input is within 2 standard deviations of its limit. The result is valid. A note of the kind 2 (`unavailable`) says that the value and the standard deviation are `NAN`. Read the position of the input in `intdiv($note, 256) - 1`, and read the text with `Combustion::noteText($note)`.
- A `Propagate` method takes the list of values, the list of standard deviations, and a correlation matrix (`null` is no correlation; a list of n times n numbers, row by row, is a matrix). With `gradient: true` it also gives the partial derivatives. It returns a `Propagated` object with the lists `values`, `stdDevs`, `notes` and `gradient`.
- A standard deviation that is negative, infinite or `NAN` throws the kind `BadStdDev`. A wrong correlation matrix throws `BadCorrelation`.

## Functions

Each function is a `public static` method of `RiceMath\Combustion\Combustion`. Names follow the C names in camelCase: `rm_combustion_mixture_cp_r` is `mixtureCpR`. The column "Other forms" gives the `F32` form, the `U` form and the `Propagate` form of the same function. A result that holds several numbers is a readonly object: `Equilibrium`, `EquilibriumDerivatives`, `Detonation`, `Rocket`, `Shock`, `ReflectedShock` and `FiniteAreaRocket` (each with an `F32` form).

<!-- generated:table begin -->

| Function | Other forms | Inputs and units | Result and unit |
| --- | --- | --- | --- |
| `equilibriumWorkLen` | `equilibriumWorkLenF32` | `elements`, the number of elements. `species`, the number of species. | The length that the `work` list must have. |
| `mixtureCpR` | `mixtureCpRF32` | `thermo`, the species. `n`, the moles of each species (0 or more, total above 0). `t`, the temperature in K, above 0 and inside the range of each species. | The heat capacity divided by R, in the unit of `n` (moles). |
| `mixtureHR` | `mixtureHRF32` | `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species. | The enthalpy divided by R, in mole kelvin. |
| `mixtureSR` | `mixtureSRF32` | `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K. `p_ratio`, the pressure divided by the pressure of the species data, above 0, no unit. | The entropy divided by R, with the term for the mixing of the species. |
| `temperatureFromEnthalpy` | `temperatureFromEnthalpyF32` | `thermo`, the species. `n`, the moles (0 or more, total above 0). `h_r`, the enthalpy divided by R in mole kelvin. It must lie between the values at the two ends of the common temperature range. | The temperature in K. |
| `temperatureFromEntropy` | `temperatureFromEntropyF32` | `thermo`, the species. `n`, the moles. `s_r`, the entropy divided by R. `p_ratio`, the new pressure divided by the data pressure, above 0, no unit. | The temperature in K. |
| `equilibriumTp` | `equilibriumTpF32` | `system`, the species and the atom totals. `t`, the temperature in K, inside every species range. `p_ratio`, the pressure divided by the data pressure, above 0. `options`, the iteration settings. `n`, the list that receives the moles of each species. `work`, the work list. | The temperature, the total moles and the number of iterations. The moles of each species are in `n`. |
| `equilibriumHp` | `equilibriumHpF32` | `system`. `h_r`, the enthalpy divided by R in mole kelvin. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`. | The temperature, the total moles and the iterations. The moles are in `n`. |
| `equilibriumSp` | `equilibriumSpF32` | `system`. `s_r`, the entropy divided by R. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`. | The temperature, the total moles and the iterations. The moles are in `n`. |
| `equilibriumNewtonWorkLen` | `equilibriumNewtonWorkLenF32` | Element and species counts. | see the description of the function |
| `equilibriumDerivativesWorkLen` | `equilibriumDerivativesWorkLenF32` | Element and species counts. | see the description of the function |
| `equilibriumCondensedWorkLen` | `equilibriumCondensedWorkLenF32` | Element and species counts; the size expression must fit `usize`. **Result:** Number of float values, not bytes. No error is returned. **Example:** `equilibrium_condensed::equilibrium_condensed_work_len(2, 3)` returns 68. | Number of float values, not bytes. No error is returned. **Example:** `equilibrium_condensed::equilibrium_condensed_work_len(2, 3)` returns 68. |
| `equilibriumIonsWorkLen` | `equilibriumIonsWorkLenF32` | Element and species counts; the size expression must fit `usize`. **Result:** Number of float values. No error is returned. **Example:** `equilibrium_ions::equilibrium_ions_work_len(1, 3)` returns 54. | Number of float values. No error is returned. **Example:** `equilibrium_ions::equilibrium_ions_work_len(1, 3)` returns 54. |
| `equilibriumNewtonTp` | `equilibriumNewtonTpF32` | A system, temperature in K, positive reference-pressure ratio, options, output moles and workspace. | see the description of the function |
| `equilibriumNewtonHp` | `equilibriumNewtonHpF32` | A system, enthalpy/R in mol K, positive reference-pressure ratio, starting temperature in K, options, output moles and workspace. | see the description of the function |
| `equilibriumNewtonSp` | `equilibriumNewtonSpF32` | A system, entropy/R in mol, positive reference-pressure ratio, starting temperature in K, options, output moles and workspace. | see the description of the function |
| `equilibriumDerivatives` | `equilibriumDerivativesF32` | A system, temperature in K, positive reference-pressure ratio, options, output moles and workspace. | see the description of the function |
| `equilibriumSoundSpeed` | `equilibriumSoundSpeedF32` | A system, temperature in K, positive reference-pressure ratio, species masses in kg/mol, options, output moles and derivative workspace. | see the description of the function |
| `equilibriumCondensedTp` | `equilibriumCondensedTpF32` | A Rust `System`, number of gas species, temperature in K, positive pressure ratio, options, output moles and work memory. Gas species come first; each remaining species is a pure condensed phase. Temperature must be inside every species data range. **Result:** Equilibrium temperature, gas mole total and iteration count; `n` receives mol amounts. **Errors:** Invalid counts, pressure, options or slice sizes; temperature outside data; singular constraints or failure to converge. See the Rust API for ordered checks. **Example:** `equilibrium_condensed::equilibrium_condensed_tp(&system, gas_count, 1200.0, 1.0, &Options::default(), &mut n, &mut work)`. Use the default options first, then change tolerance or iteration limit as needed. | Equilibrium temperature, gas mole total and iteration count; `n` receives mol amounts. **Errors:** Invalid counts, pressure, options or slice sizes; temperature outside data; singular constraints or failure to converge. See the Rust API for ordered checks. **Example:** `equilibrium_condensed::equilibrium_condensed_tp(&system, gas_count, 1200.0, 1.0, &Options::default(), &mut n, &mut work)`. Use the default options first, then change tolerance or iteration limit as needed. |
| `equilibriumIonsTp` | `equilibriumIonsTpF32` | A Rust `System`, integer charges per species (positive for cations), electron index, temperature in K, positive pressure ratio, options, output moles and work memory. The electron is atomless with charge -1; all species data come from the caller. **Result:** Gas total including electrons, temperature, iteration count and mol amounts in `n`. **Errors:** Invalid charges or electron, invalid temperature, pressure, options or slices, singular constraints or failure to converge. Temperature must fit all species data. **Example:** `equilibrium_ions::equilibrium_ions_tp(&system, &[0.0, 1.0, -1.0], 2, 1500.0, 1.0, &Options::default(), &mut n, &mut work)`. Start with default options; adjust tolerance or the iteration limit afterwards. | Gas total including electrons, temperature, iteration count and mol amounts in `n`. **Errors:** Invalid charges or electron, invalid temperature, pressure, options or slices, singular constraints or failure to converge. Temperature must fit all species data. **Example:** `equilibrium_ions::equilibrium_ions_tp(&system, &[0.0, 1.0, -1.0], 2, 1500.0, 1.0, &Options::default(), &mut n, &mut work)`. Start with default options; adjust tolerance or the iteration limit afterwards. |
| `solveDense` | `solveDenseF32` | `n`, the number of equations, at least 1. `a`, the `n` by `n` numbers, row by row. `b`, the `n` right-hand numbers. | Nothing. The answer replaces `b`. |
| `mixtureUR` | `mixtureURF32` | `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species. | The internal energy divided by R, in mole kelvin. |
| `flameTemperatureHp` | `flameTemperatureHpF32` | `thermo`, the species. `reactants` and `products`, the moles of each species (0 or more, totals above 0). `t_reactants`, the start temperature in K, inside the common range. | The flame temperature in K. |
| `flameTemperatureUv` | `flameTemperatureUvF32` | `thermo`, the species. `reactants` and `products`, the moles. `t_reactants`, the start temperature in K, inside the common range. | The flame temperature in K. |
| `explosionPressureRatio` | `explosionPressureRatioF32` | `reactants` and `products`, the moles (equal lengths, totals above 0). `t_reactants` and `t_products`, the temperatures in K, above 0. | The final pressure divided by the start pressure, with no unit. |
| `flameTemperatureHpLoss` | `flameTemperatureHpLossF32` | As `flame_temperature_hp`, plus `heat_loss_r`, the heat removed divided by R in mole kelvin. A negative number adds heat. | The flame temperature in K. |
| `preheatTemperatureHp` | `preheatTemperatureHpF32` | `thermo`, the species. `reactants` and `products`, the moles. `t_flame`, the wanted flame temperature in K, inside every species range. | The start temperature of the reactants in K. |
| `cjDetonation` | `cjDetonationF32`, `cjDetonationU`, `cjDetonationPropagate`, `cjDetonationF32U`, `cjDetonationF32Propagate` | `gamma`, above 1, no unit. `q_rt`, the heat released divided by R times the start temperature, 0 or more, no unit. | Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave. |
| `elementTotals` | `elementTotalsF32` | `formula`, the atoms of each element in each species (one row for each element, one column for each species). `n`, the moles of each species (0 or more). `b`, the output list for the totals. | The moles of atoms of each element, written into `b`. |
| `stoichiometricRatio` | `stoichiometricRatioF32` | `valence`, the signed charge number of each element. `fuel` and `oxidizer`, the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass). | The units of oxidizer for each unit of fuel. |
| `equivalenceRatio` | `equivalenceRatioF32` | `valence`, `fuel` and `oxidizer` as for `stoichiometric_ratio`. `ratio`, the units of oxidizer for each unit of fuel in your mixture, above 0. | The equivalence ratio, with no unit. |
| `reactionHR` | `reactionHRF32` | `thermo`, the species. `nu`, the coefficient of each species (negative for reactants, positive for products). `t`, the temperature in K, inside the range of every species. | The reaction enthalpy divided by R, in K. |
| `reactionLnKp` | `reactionLnKpF32` | `thermo`, the species. `nu`, the coefficient of each species (negative for reactants). `t`, the temperature in K, inside the range of every species. | The natural logarithm of the equilibrium constant, with no unit. |
| `reactionSR` | `reactionSRF32` | `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K. | The reaction entropy divided by R. |
| `reactionCpR` | `reactionCpRF32` | `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K. | The reaction heat capacity divided by R. |
| `reactionLnKc` | `reactionLnKcF32` | `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K. `p_ref`, the reference pressure in Pa, above 0. | The natural logarithm of the concentration equilibrium constant. |
| `arrheniusRate` | `arrheniusRateF32`, `arrheniusRateU`, `arrheniusRatePropagate`, `arrheniusRateF32U`, `arrheniusRateF32Propagate` | `a`, the rate factor, above 0. `b`, the temperature exponent. `ea_r`, the activation energy divided by R in K. `t`, the temperature in K, above 0. | The rate constant, in logarithmic form. |
| `reverseRateConstant` | `reverseRateConstantF32`, `reverseRateConstantU`, `reverseRateConstantPropagate`, `reverseRateConstantF32U`, `reverseRateConstantF32Propagate` | `kf`, the forward rate constant, 0 or more. `ln_kc`, the natural logarithm of the concentration equilibrium constant. | The reverse rate constant. |
| `rateOfProgress` | `rateOfProgressF32` | `kf` and `kr`, the forward and reverse rate constants. `conc`, the concentrations (0 or more). `nu`, the signed coefficients, one for each concentration. | The net rate. |
| `reflectedShock` | `reflectedShockF32`, `reflectedShockU`, `reflectedShockPropagate`, `reflectedShockF32U`, `reflectedShockF32Propagate` | Closed-end reflected shock; ratios are region 3 over region 2. | see the description of the function |
| `rocketFiniteArea` | `rocketFiniteAreaF32` | Equilibrium finite-area combustor and nozzle; default options. | see the description of the function |
| `rocketFiniteAreaWithOptions` | `rocketFiniteAreaWithOptionsF32` | Equilibrium finite-area combustor and nozzle; caller options. | see the description of the function |
| `frozenGamma` | `frozenGammaF32` | `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside every species range. | Gamma, with no unit. |
| `frozenSoundSpeed` | `frozenSoundSpeedF32` | `thermo`, the species. `n`, the moles. `molar_mass`, the mass of one mole of each species in kg/mol, above 0. `t`, the temperature in K. | The speed of sound in m/s. |
| `rocketFrozen` | `rocketFrozenF32` | `thermo`, the species. `n`, the moles in the chamber. `molar_mass` in kg/mol. `t_c`, the chamber temperature in K. `pc_pe`, the chamber pressure divided by the exit pressure, above 1. | A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s). |
| `characteristicVelocity` | `characteristicVelocityF32`, `characteristicVelocityU`, `characteristicVelocityPropagate`, `characteristicVelocityF32U`, `characteristicVelocityF32Propagate` | `gamma`, above 1. `r_specific`, the gas constant for one kilogram, in J/(kg K), above 0. `t_c`, the chamber temperature in K, above 0. | The characteristic velocity in m/s. |
| `thrustCoefficient` | `thrustCoefficientF32`, `thrustCoefficientU`, `thrustCoefficientPropagate`, `thrustCoefficientF32U`, `thrustCoefficientF32Propagate` | `gamma`, above 1. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. `ambient_pc`, the outside pressure divided by the chamber pressure, 0 or more. `area_ratio`, the exit area divided by the throat area, at least 1. | The thrust coefficient, with no unit. |
| `exhaustVelocity` | `exhaustVelocityF32`, `exhaustVelocityU`, `exhaustVelocityPropagate`, `exhaustVelocityF32U`, `exhaustVelocityF32Propagate` | `gamma`, above 1. `r_specific` in J/(kg K), above 0. `t_c` in K, above 0. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. | The exit speed in m/s. |
| `areaRatioFromMach` | `areaRatioFromMachF32`, `areaRatioFromMachU`, `areaRatioFromMachPropagate`, `areaRatioFromMachF32U`, `areaRatioFromMachF32Propagate` | `gamma`, above 1. `mach`, above 0. | The local area divided by the throat area. |
| `pressureRatioFromMach` | `pressureRatioFromMachF32`, `pressureRatioFromMachU`, `pressureRatioFromMachPropagate`, `pressureRatioFromMachF32U`, `pressureRatioFromMachF32Propagate` | `gamma`, above 1. `mach`, above 0. | The local pressure divided by the chamber pressure. |
| `machFromAreaRatio` | `machFromAreaRatioF32`, `machFromAreaRatioU`, `machFromAreaRatioPropagate`, `machFromAreaRatioF32U`, `machFromAreaRatioF32Propagate` | `gamma`, above 1. `area_ratio`, at least 1. `supersonic`, true for the faster answer and false for the slower one. | The Mach number. At area ratio 1 it is 1. |
| `normalShock` | `normalShockF32`, `normalShockU`, `normalShockPropagate`, `normalShockF32U`, `normalShockF32Propagate` | `gamma`, above 1. `mach`, the Mach number in front of the shock, at least 1. | Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure. |
| `machFromShockPressureRatio` | `machFromShockPressureRatioF32`, `machFromShockPressureRatioU`, `machFromShockPressureRatioPropagate`, `machFromShockPressureRatioF32U`, `machFromShockPressureRatioF32Propagate` | `gamma`, above 1. `p2_p1`, the pressure behind the shock divided by the pressure in front, at least 1. | The Mach number in front of the shock. |
| `rocketShifting` | `rocketShiftingF32` | `system`. `molar_mass` in kg/mol. `h_r`, the reactant enthalpy divided by R in mole kelvin. `pc_ratio`, the chamber pressure divided by the data pressure. `pc_pe`, the chamber pressure divided by the exit pressure, above 1. `options`. `n` and `work` as for `equilibrium_tp`. | A rocket result, as for `rocket_frozen`. The exit moles are in `n`. |
| `falloffRateLindemann` | `falloffRateLindemannF32`, `falloffRateLindemannU`, `falloffRateLindemannPropagate`, `falloffRateLindemannF32U`, `falloffRateLindemannF32Propagate` | Lindemann falloff rate constant. | see the description of the function |
| `falloffRateTroe` | `falloffRateTroeF32`, `falloffRateTroeU`, `falloffRateTroePropagate`, `falloffRateTroeF32U`, `falloffRateTroeF32Propagate` | Troe falloff rate constant; `has_t2` is 0 or 1 and `t2` is read only when 1. | see the description of the function |
| `falloffRateSri` | `falloffRateSriF32`, `falloffRateSriU`, `falloffRateSriPropagate`, `falloffRateSriF32U`, `falloffRateSriF32Propagate` | SRI falloff rate constant. | see the description of the function |
| `errorKind` | none | Returns the low-byte error kind. | see the description of the function |
| `errorKindName` | none | Returns a static nul-terminated error kind name. | see the description of the function |
| `version` | none | Returns the static nul-terminated core version. | see the description of the function |
| `noteText` | none |  | see the description of the function |

<!-- generated:table end -->

Descriptions of the functions:

<!-- generated:sections begin -->

### equilibriumWorkLen

**In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

**PHP:** `Combustion::equilibriumWorkLen(int $elements, int $species)`

### mixtureCpR

**In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

**PHP:** `Combustion::mixtureCpR(array $thermo, array $n, float $t)`

### mixtureHR

**In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

**PHP:** `Combustion::mixtureHR(array $thermo, array $n, float $t)`

### mixtureSR

**In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

**PHP:** `Combustion::mixtureSR(array $thermo, array $n, float $t, float $p_ratio)`

### temperatureFromEnthalpy

**In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

**PHP:** `Combustion::temperatureFromEnthalpy(array $thermo, array $n, float $h_r)`

### temperatureFromEntropy

**In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

**PHP:** `Combustion::temperatureFromEntropy(array $thermo, array $n, float $s_r, float $p_ratio)`

### equilibriumTp

**In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

**PHP:** `Combustion::equilibriumTp(System $system, float $t, float $p_ratio, Options $options, array &$n)`

### equilibriumHp

**In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

**PHP:** `Combustion::equilibriumHp(System $system, float $h_r, float $p_ratio, Options $options, array &$n)`

### equilibriumSp

**In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

**PHP:** `Combustion::equilibriumSp(System $system, float $s_r, float $p_ratio, Options $options, array &$n)`

### equilibriumNewtonWorkLen

**In plain words:** Count Newton work values.

**PHP:** `Combustion::equilibriumNewtonWorkLen(int $elements, int $species)`

### equilibriumDerivativesWorkLen

**In plain words:** Count derivative work values.

**PHP:** `Combustion::equilibriumDerivativesWorkLen(int $elements, int $species)`

### equilibriumCondensedWorkLen

**In plain words:** Tells you how much work memory to reserve for phase equilibrium.

**PHP:** `Combustion::equilibriumCondensedWorkLen(int $elements, int $species)`

### equilibriumIonsWorkLen

**In plain words:** Tells you how much work memory to reserve for ion equilibrium.

**PHP:** `Combustion::equilibriumIonsWorkLen(int $elements, int $species)`

### equilibriumNewtonTp

**In plain words:** Solve at fixed temperature and pressure.

**PHP:** `Combustion::equilibriumNewtonTp(System $system, float $t, float $p_ratio, Options $options, array &$n)`

### equilibriumNewtonHp

**In plain words:** Solve at fixed enthalpy and pressure.

**PHP:** `Combustion::equilibriumNewtonHp(System $system, float $h_r, float $p_ratio, float $t_start, Options $options, array &$n)`

### equilibriumNewtonSp

**In plain words:** Solve at fixed entropy and pressure.

**PHP:** `Combustion::equilibriumNewtonSp(System $system, float $s_r, float $p_ratio, float $t_start, Options $options, array &$n)`

### equilibriumDerivatives

**In plain words:** Find heat capacity and sound gamma at equilibrium.

**PHP:** `Combustion::equilibriumDerivatives(System $system, float $t, float $p_ratio, Options $options, array &$n)`

### equilibriumSoundSpeed

**In plain words:** Find sound speed at equilibrium.

**PHP:** `Combustion::equilibriumSoundSpeed(System $system, float $t, float $p_ratio, array $molar_mass, Options $options, array &$n)`

### equilibriumCondensedTp

**In plain words:** Finds the gas and solid or liquid amounts at a given temperature and pressure.

**PHP:** `Combustion::equilibriumCondensedTp(System $system, int $gas_species, float $t, float $p_ratio, Options $options, array &$n)`

### equilibriumIonsTp

**In plain words:** Finds charged gas amounts while keeping total charge zero.

**PHP:** `Combustion::equilibriumIonsTp(System $system, array $charges, int $electron, float $t, float $p_ratio, Options $options, array &$n)`

### solveDense

**In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

**PHP:** `Combustion::solveDense(int $n, array &$a, array &$b)`

### mixtureUR

**In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

**PHP:** `Combustion::mixtureUR(array $thermo, array $n, float $t)`

### flameTemperatureHp

**In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

**PHP:** `Combustion::flameTemperatureHp(array $thermo, array $reactants, float $t_reactants, array $products)`

### flameTemperatureUv

**In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

**PHP:** `Combustion::flameTemperatureUv(array $thermo, array $reactants, float $t_reactants, array $products)`

### explosionPressureRatio

**In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

**PHP:** `Combustion::explosionPressureRatio(array $reactants, float $t_reactants, array $products, float $t_products)`

### flameTemperatureHpLoss

**In plain words:** Tells you how hot a flame gets at constant pressure when some heat leaves the flame.

**PHP:** `Combustion::flameTemperatureHpLoss(array $thermo, array $reactants, float $t_reactants, array $products, float $heat_loss_r)`

### preheatTemperatureHp

**In plain words:** Tells you how warm you must heat the reactants to reach a flame temperature that you want.

**PHP:** `Combustion::preheatTemperatureHp(array $thermo, array $reactants, array $products, float $t_flame)`

### cjDetonation

**In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

**PHP:** `Combustion::cjDetonation(float $gamma, float $q_rt)`

### elementTotals

**In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

**PHP:** `Combustion::elementTotals(array $formula, array $n, array &$b)`

### stoichiometricRatio

**In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

**PHP:** `Combustion::stoichiometricRatio(array $valence, array $fuel, array $oxidizer)`

### equivalenceRatio

**In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

**PHP:** `Combustion::equivalenceRatio(array $valence, array $fuel, array $oxidizer, float $ratio)`

### reactionHR

**In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

**PHP:** `Combustion::reactionHR(array $thermo, array $nu, float $t)`

### reactionLnKp

**In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

**PHP:** `Combustion::reactionLnKp(array $thermo, array $nu, float $t)`

### reactionSR

**In plain words:** Tells you how much the disorder of the energy changes in a reaction.

**PHP:** `Combustion::reactionSR(array $thermo, array $nu, float $t)`

### reactionCpR

**In plain words:** Tells you how the heat of a reaction changes when the temperature rises.

**PHP:** `Combustion::reactionCpR(array $thermo, array $nu, float $t)`

### reactionLnKc

**In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

**PHP:** `Combustion::reactionLnKc(array $thermo, array $nu, float $t, float $p_ref)`

### arrheniusRate

**In plain words:** Tells you how fast a reaction goes at a given temperature.

**PHP:** `Combustion::arrheniusRate(float $a, float $b, float $ea_r, float $t)`

### reverseRateConstant

**In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

**PHP:** `Combustion::reverseRateConstant(float $kf, float $ln_kc)`

### rateOfProgress

**In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

**PHP:** `Combustion::rateOfProgress(float $kf, float $kr, array $conc, array $nu)`

### reflectedShock

**In plain words:** Find the shock that returns from a closed wall. The gas starts and ends at rest at the wall.

**PHP:** `Combustion::reflectedShock(float $gamma, float $mach)`

### rocketFiniteArea

**In plain words:** Find the gas states and nozzle performance when the combustion chamber has a finite area.

**PHP:** `Combustion::rocketFiniteArea(System $system, array $molar_mass, float $h_r, float $pinj_ratio, float $pinj_pe, float $ac_at, array &$n_injector, array &$n_combustor, array &$n_exit)`

### rocketFiniteAreaWithOptions

**In plain words:** Find the finite-area chamber and nozzle result with your chosen solve limits.

**PHP:** `Combustion::rocketFiniteAreaWithOptions(System $system, array $molar_mass, float $h_r, float $pinj_ratio, float $pinj_pe, float $ac_at, Options $options, array &$n_injector, array &$n_combustor, array &$n_exit)`

### frozenGamma

**In plain words:** Tells you the gamma of a mixture at one temperature when its make-up stays fixed.

**PHP:** `Combustion::frozenGamma(array $thermo, array $n, float $t)`

### frozenSoundSpeed

**In plain words:** Tells you how fast sound moves in a mixture whose make-up stays fixed.

**PHP:** `Combustion::frozenSoundSpeed(array $thermo, array $n, array $molar_mass, float $t)`

### rocketFrozen

**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.

**PHP:** `Combustion::rocketFrozen(array $thermo, array $n, array $molar_mass, float $t_c, float $pc_pe)`

### characteristicVelocity

**In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

**PHP:** `Combustion::characteristicVelocity(float $gamma, float $r_specific, float $t_c)`

### thrustCoefficient

**In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

**PHP:** `Combustion::thrustCoefficient(float $gamma, float $pe_pc, float $pa_pc, float $area_ratio)`

### exhaustVelocity

**In plain words:** Tells you how fast the gas leaves the nozzle.

**PHP:** `Combustion::exhaustVelocity(float $gamma, float $r_specific, float $t_c, float $pe_pc)`

### areaRatioFromMach

**In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

**PHP:** `Combustion::areaRatioFromMach(float $gamma, float $mach)`

### pressureRatioFromMach

**In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

**PHP:** `Combustion::pressureRatioFromMach(float $gamma, float $mach)`

### machFromAreaRatio

**In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

**PHP:** `Combustion::machFromAreaRatio(float $gamma, float $area_ratio, int $supersonic)`

### normalShock

**In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

**PHP:** `Combustion::normalShock(float $gamma, float $mach)`

### machFromShockPressureRatio

**In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

**PHP:** `Combustion::machFromShockPressureRatio(float $gamma, float $p2_p1)`

### rocketShifting

**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.

**PHP:** `Combustion::rocketShifting(System $system, array $molar_mass, float $h_r, float $pc_ratio, float $pc_pe, Options $options, array &$n)`


<!-- generated:sections end -->

## Release notes

Newest first. Only the changes that a PHP user can see are here.

- Unreleased: the PHP package is in the repository. It is not in a package index. Build it from a checkout, as the Install section says.
- The first PHP version has a static method for each function of the C library, a readonly class for each struct result, and one exception class, `CombustionException`, with the enum `ErrorKind`.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-combustion/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-combustion/issues). The source of this package is at [github.com/ricemath/ricemath-combustion/tree/main/php](https://github.com/ricemath/ricemath-combustion/tree/main/php).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
