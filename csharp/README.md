# combustion, for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-combustion/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-combustion/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-combustion/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-combustion/blob/main/vb/README.md)

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle. Engineers who design engines, burners and rockets use it. Students use it to learn.

This page is for the assembly `RiceMath.Combustion`. It targets .NET 10 (`net10.0`). It calls the C library of this project through `LibraryImport` P/Invoke. It has no other package. You give the library the data of each species. The library holds no species data. F# and Visual Basic programs call the same assembly.

## Install

You need the .NET 10 SDK.

```sh
dotnet add package RiceMath.Combustion --version 0.1.2
```

If the registry does not have this version, build it from the source:

1. Build the C library with `cargo build --release -p ricemath-combustion-capi`. The file is then in `target/release/`.
2. Build the assembly with `dotnet build csharp/src/RiceMath.Combustion.csproj`.
3. Add a reference to it in your project with `dotnet add reference csharp/src/RiceMath.Combustion.csproj`.
4. Set the environment variable `RICEMATH_COMBUSTION_LIB` to the full path of the C library file. The file is `libricemath_combustion_capi.so` on Linux, `libricemath_combustion_capi.dylib` on macOS and `ricemath_combustion_capi.dll` on Windows.

To build and test the package for your platform, run `bash csharp/pack.sh` after you build the C library. It makes `target/csharp/pkg/RiceMath.Combustion.<version>.nupkg`, checks its metadata and runs the test replay (the same program as the examples below) against that package from a local folder.

The package holds the file `runtimes/<rid>/native/` for these platforms: `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`. The platform `win-arm64` is not built (the release workflows have no Windows Arm runner build), so on that platform build the C library yourself and set `RICEMATH_COMBUSTION_LIB`.

The assembly looks for the C library in this order: the file named by `RICEMATH_COMBUSTION_LIB`; the file `runtimes/<system>/native/` next to the assembly (for example `runtimes/linux-x64/native/`); the system search path. When none works, the error names the variable and the file name that it expected.

## Quick start

A species is a `Thermo` value: the lowest and highest temperature in K, and a function that gives its values. The function gets a `ThermoKind` (`CpR`, `HRt`, `SR` or `GRt`) and the temperature in K. This example uses a gas with a constant heat capacity.

```csharp
using RiceMath.Combustion;

// Air-like gas: cp/R = 3.5, so that gamma = 1.4.
var area = Combustion.AreaRatioFromMach(1.4, 2.0);
Console.WriteLine($"area ratio at Mach 2: {area}");

var shock = Combustion.NormalShock(1.4, 2.0);
Console.WriteLine($"Mach behind the shock: {shock.Mach:F4}");
Console.WriteLine($"pressure ratio: {shock.PRatio}");

var gas = new Thermo(200.0, 6000.0, (kind, t) => kind == ThermoKind.CpR ? 3.5 : 0.0);
var cp = Combustion.MixtureCpR([gas], [2.0], 1000.0);
Console.WriteLine($"cp/R of 2 mol: {cp}");
```

Output:

```text
area ratio at Mach 2: 1.6875
Mach behind the shock: 0.5774
pressure ratio: 4.5
cp/R of 2 mol: 7
```

## Numbers with an uncertainty

Plain calls do not change: same signature, same result bits, no new argument. If you also know the standard deviation of an input, pass a `Measured` for each real argument, in the order of the plain method. `Measured.Exact(x)` is an exact input. The result is an `Uncertain` with `Value`, `StdDev` and `Gradient`. `Value` has the same bits as the plain result. A multi-output method returns a record of `Uncertain` values.

```csharp
using System.Globalization;
using RiceMath.Combustion;

var plain = Combustion.ArrheniusRate(1e10, 0.5, 8000.0, 1000.0);
var k = Combustion.ArrheniusRate(Measured.Exact(1e10), Measured.Exact(0.5), Measured.Exact(8000.0), new Measured(1000.0, 10.0));
Console.WriteLine($"plain: k = {plain.ToString("0.000000e+0", CultureInfo.InvariantCulture)}");
Console.WriteLine($"uncertain: k = {k.Value.ToString("0.000000e+0", CultureInfo.InvariantCulture)} +/- {k.StdDev.ToString("0.000e+0", CultureInfo.InvariantCulture)}");

var near = Combustion.ExhaustVelocity(Measured.Exact(1.4), Measured.Exact(300.0), Measured.Exact(3000.0), new Measured(0.99, 0.01));
Console.WriteLine($"warning: {near.Warnings[0]}");
```

Output:

```text
plain: k = 1.060826e+8
uncertain: k = 1.060826e+8 +/- 9.017e+6
warning: near_limit: input pe_pc is within 2 standard deviations of its limit; the result is valid
```

A warning is not a failure: you get the full result, and `Warnings` and `ToString()` show it. If a jump of the function lies within 2 standard deviations, that output is unavailable: `IsAvailable` is false, and reading `Value`, `StdDev` or `Gradient` throws `CombustionException` (kind `Unavailable`) with the reason. A `Measured` with a negative, infinite or NaN `StdDev` throws kind `BadStdDev`. For linked inputs, each method has a `Propagate` form (for example `ArrheniusRatePropagate`) that takes spans of values and standard deviations and a row-major correlation matrix (`default` for independent inputs). Plain calls do not change.

## Errors

When the C library rejects an input, the method throws `CombustionException`. The process does not stop. The exception has these properties: `Kind` (`InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence`, `Singular`, `NullPointer`, `Panic` or `Unknown`), `ArgumentPosition` (the 1-based number of the argument at fault, or 0), `Field` (the name of the input), `Reason` (a short text), and `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` (numbers that the library gives, or `null`). A status code never reaches your program as a number.

```csharp
try
{
    Combustion.AreaRatioFromMach(1.4, -1.0);
}
catch (CombustionException e)
{
    Console.WriteLine($"{e.Kind}: argument {e.ArgumentPosition} ({e.Field}): {e.Reason}");
}
```

Output:

```text
InvalidInput: argument 2 (mach): must be finite and greater than 0
```

When your own species function throws an exception, the library stops the solve and throws the same exception again in C#. The exception does not cross the C call.

## Number types

The methods take `double`. Where the C library has a single-precision form, the method has an overload with `float`, and the records have the type with the suffix `F32` (for example `ThermoF32`, `OptionsF32`, `EquilibriumF32`). Five methods that give a workspace length have no `float` argument; their single-precision form has the suffix `F32` (for example `EquilibriumWorkLenF32`). A slice is a `ReadOnlySpan<double>` or `Span<double>` (or the `float` form). A method returns a `readonly record struct` where the C library returns a struct. A method that the C library gives an output buffer (`n` and the workspace) takes the buffer as a `Span`; a solver writes its result in `n`.

## F# example

```fsharp
open RiceMath.Combustion

let area = Combustion.AreaRatioFromMach(1.4, 2.0)
printfn "area ratio at Mach 2: %g" area
```

Output: `area ratio at Mach 2: 1.6875`

## Visual Basic example

```vb
Imports RiceMath.Combustion

Module Example
    Sub Main()
        Dim area As Double = Combustion.AreaRatioFromMach(1.4, 2.0)
        Console.WriteLine("area ratio at Mach 2: " & area.ToString(Globalization.CultureInfo.InvariantCulture))
    End Sub
End Module
```

Output: `area ratio at Mach 2: 1.6875`

## Functions

### Version

`Combustion.Version()` returns the version text of the loaded C library. It takes no arguments.


Each method is a `public static` method of `RiceMath.Combustion.Combustion`.

### EquilibriumCondensedWorkLen

**In plain words:** Tells you how much work memory to reserve for phase equilibrium.

**C#:** `long Combustion.EquilibriumCondensedWorkLen(int elements, int species)` (and an overload with `float`)

**Inputs:** `elements`, the number of elements. `species`, the number of species.

**Result:** The length that the `work` list must have.

**It fails when:** it does not fail.

### EquilibriumCondensedTp

**In plain words:** Finds the gas and solid or liquid amounts at a given temperature and pressure.

**C#:** `Equilibrium Combustion.EquilibriumCondensedTp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, int gasSpecies, double t, double pRatio, Options options, Span<double> n, Span<double> work)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `formula`, the atoms of each element in each species (one row for each element, one column for each species). `b`, the total moles of each element. `gas_species`, the number of gas species: the gas species come first, and each other species is a pure solid or liquid. `t`, the temperature in K, inside every species range. `p_ratio`, the pressure divided by the data pressure, above 0. `options`, the tolerance and iteration limit. `n`, the list that receives the moles of each species. `work`, the work list, with the length from the work-length method. Take the length of `work` from `EquilibriumCondensedWorkLen`.

**Result:** The temperature in K, the total moles and the number of iterations. The moles of each species are in `n`.

**It fails when:** an input or a list size is not valid, the temperature is outside a species range, the matrix cannot be solved, or the iteration does not settle.

### EquilibriumIonsWorkLen

**In plain words:** Tells you how much work memory to reserve for ion equilibrium.

**C#:** `long Combustion.EquilibriumIonsWorkLen(int elements, int species)` (and an overload with `float`)

**Inputs:** `elements`, the number of elements. `species`, the number of species.

**Result:** The length that the `work` list must have.

**It fails when:** it does not fail.

### EquilibriumIonsTp

**In plain words:** Finds charged gas amounts while keeping total charge zero.

**C#:** `Equilibrium Combustion.EquilibriumIonsTp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, ReadOnlySpan<double> charges, int electron, double t, double pRatio, Options options, Span<double> n, Span<double> work)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `formula`, the atoms of each element in each species (one row for each element, one column for each species). `b`, the total moles of each element. `charges`, the charge of each species (positive for a cation). `electron`, the index of the electron: it has no atoms and the charge -1. `t`, the temperature in K, inside every species range. `p_ratio`, the pressure divided by the data pressure, above 0. `options`, the tolerance and iteration limit. `n`, the list that receives the moles of each species. `work`, the work list, with the length from the work-length method. Take the length of `work` from `EquilibriumIonsWorkLen`.

**Result:** The temperature in K, the total moles (with the electrons) and the number of iterations. The moles of each species are in `n`.

**It fails when:** a charge or the electron index is not valid, an input or a list size is not valid, the temperature is outside a species range, the matrix cannot be solved, or the iteration does not settle.

### MixtureCpR

**In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

**C#:** `double Combustion.MixtureCpR(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, double t)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `n`, the moles of each species (0 or more, total above 0). `t`, the temperature in K, above 0 and inside the range of each species.

**Result:** The heat capacity divided by R, in the unit of `n` (moles).

**It fails when:** `n` has the wrong length or a bad number, `t` is not valid, or `t` is outside the range of a species.

### MixtureHR

**In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

**C#:** `double Combustion.MixtureHR(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, double t)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species.

**Result:** The enthalpy divided by R, in mole kelvin.

**It fails when:** `n` is not valid, `t` is not valid, or `t` is outside a species range.

### MixtureSR

**In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

**C#:** `double Combustion.MixtureSR(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, double t, double pRatio)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K. `p_ratio`, the pressure divided by the pressure of the species data, above 0, no unit.

**Result:** The entropy divided by R, with the term for the mixing of the species.

**It fails when:** `n`, `t` or `p_ratio` is not valid, or `t` is outside a species range.

### TemperatureFromEnthalpy

**In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

**C#:** `double Combustion.TemperatureFromEnthalpy(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, double hR)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `h_r`, the enthalpy divided by R in mole kelvin. It must lie between the values at the two ends of the common temperature range.

**Result:** The temperature in K.

**It fails when:** `n` or `h_r` is not valid, the species ranges do not overlap, `h_r` is outside the range, or the search does not finish in 200 steps.

### TemperatureFromEntropy

**In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

**C#:** `double Combustion.TemperatureFromEntropy(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, double sR, double pRatio)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `n`, the moles. `s_r`, the entropy divided by R. `p_ratio`, the new pressure divided by the data pressure, above 0, no unit.

**Result:** The temperature in K.

**It fails when:** an input is not valid, the species ranges do not overlap, `s_r` is outside the range, or the search does not finish in 200 steps.

### ElementTotals

**In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

**C#:** `void Combustion.ElementTotals(ReadOnlySpan<double> formula, ReadOnlySpan<double> n, Span<double> b)` (and an overload with `float`)

**Inputs:** `formula`, the atoms of each element in each species (one row for each element, one column for each species). `n`, the moles of each species (0 or more). `b`, the output list for the totals.

**Result:** The moles of atoms of each element, written into `b`.

**It fails when:** `b` is empty, `n` has a bad number or the wrong size for `formula`, or a formula number is not finite.

### StoichiometricRatio

**In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

**C#:** `double Combustion.StoichiometricRatio(ReadOnlySpan<double> valence, ReadOnlySpan<double> fuel, ReadOnlySpan<double> oxidizer)` (and an overload with `float`)

**Inputs:** `valence`, the signed charge number of each element. `fuel` and `oxidizer`, the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass).

**Result:** The units of oxidizer for each unit of fuel.

**It fails when:** the lists differ in length, a number is not finite, or the fuel and oxidizer sums have the wrong sign.

### EquivalenceRatio

**In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

**C#:** `double Combustion.EquivalenceRatio(ReadOnlySpan<double> valence, ReadOnlySpan<double> fuel, ReadOnlySpan<double> oxidizer, double ratio)` (and an overload with `float`)

**Inputs:** `valence`, `fuel` and `oxidizer` as for `stoichiometric_ratio`. `ratio`, the units of oxidizer for each unit of fuel in your mixture, above 0.

**Result:** The equivalence ratio, with no unit.

**It fails when:** the lists differ in length, a number is not finite, the fuel and oxidizer sums have the wrong sign, or `ratio` is not above 0.

### ReactionHR

**In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

**C#:** `double Combustion.ReactionHR(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> nu, double t)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `nu`, the coefficient of each species (negative for reactants, positive for products). `t`, the temperature in K, inside the range of every species.

**Result:** The reaction enthalpy divided by R, in K.

**It fails when:** `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range.

### ReactionLnKp

**In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

**C#:** `double Combustion.ReactionLnKp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> nu, double t)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `nu`, the coefficient of each species (negative for reactants). `t`, the temperature in K, inside the range of every species.

**Result:** The natural logarithm of the equilibrium constant, with no unit.

**It fails when:** `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range.

### MixtureUR

**In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

**C#:** `double Combustion.MixtureUR(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, double t)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species.

**Result:** The internal energy divided by R, in mole kelvin.

**It fails when:** `n` or `t` is not valid, or `t` is outside a species range.

### FlameTemperatureHp

**In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

**C#:** `double Combustion.FlameTemperatureHp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> reactants, double tReactants, ReadOnlySpan<double> products)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles of each species (0 or more, totals above 0). `t_reactants`, the start temperature in K, inside the common range.

**Result:** The flame temperature in K.

**It fails when:** an input is not valid, the species ranges do not overlap, the heat target is not reached in the range, or the search does not finish.

### FlameTemperatureUv

**In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

**C#:** `double Combustion.FlameTemperatureUv(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> reactants, double tReactants, ReadOnlySpan<double> products)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles. `t_reactants`, the start temperature in K, inside the common range.

**Result:** The flame temperature in K.

**It fails when:** an input is not valid, the species ranges do not overlap, the energy target is not reached in the range, or the search does not finish.

### ExplosionPressureRatio

**In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

**C#:** `double Combustion.ExplosionPressureRatio(ReadOnlySpan<double> reactants, double tReactants, ReadOnlySpan<double> products, double tProducts)` (and an overload with `float`)

**Inputs:** `reactants` and `products`, the moles (equal lengths, totals above 0). `t_reactants` and `t_products`, the temperatures in K, above 0.

**Result:** The final pressure divided by the start pressure, with no unit.

**It fails when:** a list or a temperature is not valid, or the lists differ in length.

### FlameTemperatureHpLoss

**In plain words:** Tells you how hot a flame gets at constant pressure when some heat leaves the flame.

**C#:** `double Combustion.FlameTemperatureHpLoss(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> reactants, double tReactants, ReadOnlySpan<double> products, double heatLossR)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles of each species. `t_reactants`, the start temperature in K. `heat_loss_r`, the heat that leaves, divided by R, in mol K. A negative number adds heat.

**Result:** The flame temperature in K.

**It fails when:** an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps.

### PreheatTemperatureHp

**In plain words:** Tells you how warm you must heat the reactants to reach a flame temperature that you want.

**C#:** `double Combustion.PreheatTemperatureHp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> reactants, ReadOnlySpan<double> products, double tFlame)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles of each species. `t_flame`, the flame temperature that you want, in K, inside every species range.

**Result:** The start temperature of the reactants in K.

**It fails when:** an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps.

### CjDetonation

**In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

**C#:** `Detonation Combustion.CjDetonation(double gamma, double qRt)` (and an overload with `float`)

**Inputs:** `gamma`, above 1, no unit. `q_rt`, the heat that the reaction releases divided by R times the start temperature, 0 or more, no unit.

**Result:** A record with `Mach`, the Mach number of the wave, and `PRatio`, `RhoRatio` and `TRatio`, the ratios of pressure, density and temperature behind the wave.

**It fails when:** `gamma` or `q_rt` is not valid, or the result is not finite.

### EquilibriumWorkLen

**In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

**C#:** `long Combustion.EquilibriumWorkLen(int elements, int species)`

**Inputs:** `elements`, the number of elements. `species`, the number of species.

**Result:** The length that the `work` list must have.

**It fails when:** it does not fail.

### EquilibriumTp

**In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

**C#:** `Equilibrium Combustion.EquilibriumTp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, double t, double pRatio, Options options, Span<double> n, Span<double> work)` (and an overload with `float`)

**Inputs:** `system`, the species and the atom totals. `t`, the temperature in K, inside every species range. `p_ratio`, the pressure divided by the data pressure, above 0. `options`, the iteration settings. `n`, the list that receives the moles of each species. `work`, the work list.

**Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`.

**It fails when:** an input or a list size is not valid, the temperature ranges do not overlap, the iteration does not settle in the limit, or the matrix cannot be solved.

### EquilibriumHp

**In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

**C#:** `Equilibrium Combustion.EquilibriumHp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, double hR, double pRatio, Options options, Span<double> n, Span<double> work)` (and an overload with `float`)

**Inputs:** `system`. `h_r`, the enthalpy divided by R in mole kelvin. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** The temperature, the total moles and the iterations. The moles are in `n`.

**It fails when:** an input is not valid, `h_r` is outside the range of the data, or the inner solve fails.

### EquilibriumSp

**In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

**C#:** `Equilibrium Combustion.EquilibriumSp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, double sR, double pRatio, Options options, Span<double> n, Span<double> work)` (and an overload with `float`)

**Inputs:** `system`. `s_r`, the entropy divided by R. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** The temperature, the total moles and the iterations. The moles are in `n`.

**It fails when:** an input is not valid, `s_r` is outside the range of the data, or the inner solve fails.

### SolveDense

**In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

**C#:** `void Combustion.SolveDense(int n, Span<double> a, Span<double> b)` (and an overload with `float`)

**Inputs:** `n`, the number of equations, at least 1. `a`, the `n` by `n` numbers, row by row. `b`, the `n` right-hand numbers.

**Result:** Nothing. The answer replaces `b`.

**It fails when:** a size is wrong, a number is not finite, or the matrix is singular (has no single answer).

### CharacteristicVelocity

**In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

**C#:** `double Combustion.CharacteristicVelocity(double gamma, double rSpecific, double tC)` (and an overload with `float`)

**Inputs:** `gamma`, above 1. `r_specific`, the gas constant for one kilogram, in J/(kg K), above 0. `t_c`, the chamber temperature in K, above 0.

**Result:** The characteristic velocity in m/s.

**It fails when:** an input is not finite or not in its range.

### ThrustCoefficient

**In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

**C#:** `double Combustion.ThrustCoefficient(double gamma, double pePc, double paPc, double areaRatio)` (and an overload with `float`)

**Inputs:** `gamma`, above 1. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. `ambient_pc`, the outside pressure divided by the chamber pressure, 0 or more. `area_ratio`, the exit area divided by the throat area, at least 1.

**Result:** The thrust coefficient, with no unit.

**It fails when:** an input is not finite or not in its range.

### ExhaustVelocity

**In plain words:** Tells you how fast the gas leaves the nozzle.

**C#:** `double Combustion.ExhaustVelocity(double gamma, double rSpecific, double tC, double pePc)` (and an overload with `float`)

**Inputs:** `gamma`, above 1. `r_specific` in J/(kg K), above 0. `t_c` in K, above 0. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1.

**Result:** The exit speed in m/s.

**It fails when:** an input is not finite or not in its range.

### AreaRatioFromMach

**In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

**C#:** `double Combustion.AreaRatioFromMach(double gamma, double mach)` (and an overload with `float`)

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local area divided by the throat area.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

### PressureRatioFromMach

**In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

**C#:** `double Combustion.PressureRatioFromMach(double gamma, double mach)` (and an overload with `float`)

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local pressure divided by the chamber pressure.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

### MachFromAreaRatio

**In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

**C#:** `double Combustion.MachFromAreaRatio(double gamma, double areaRatio, bool supersonic)` (and an overload with `float`)

**Inputs:** `gamma`, above 1. `area_ratio`, at least 1. `supersonic`, true for the faster answer and false for the slower one.

**Result:** The Mach number. At area ratio 1 it is 1.

**It fails when:** an input is not valid, the search has no answer in its range, or the search does not finish.

### NormalShock

**In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

**C#:** `Shock Combustion.NormalShock(double gamma, double mach)` (and an overload with `float`)

**Inputs:** `gamma`, above 1, no unit. `mach`, the Mach number in front of the shock, at least 1.

**Result:** A record with `Mach`, the Mach number behind the shock, and `PRatio`, `RhoRatio` and `TRatio`, the ratios of pressure, density and temperature.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

### MachFromShockPressureRatio

**In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

**C#:** `double Combustion.MachFromShockPressureRatio(double gamma, double p2P1)` (and an overload with `float`)

**Inputs:** `gamma`, above 1. `p2_p1`, the pressure behind the shock divided by the pressure in front, at least 1.

**Result:** The Mach number in front of the shock.

**It fails when:** `gamma` or `p2_p1` is not finite or not in its range.

### FrozenGamma

**In plain words:** Tells you the gamma of a mixture at one temperature when its make-up stays fixed.

**C#:** `double Combustion.FrozenGamma(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, double t)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside every species range.

**Result:** Gamma, with no unit.

**It fails when:** `n` or `t` is not valid, or `t` is outside a species range.

### FrozenSoundSpeed

**In plain words:** Tells you how fast sound moves in a mixture whose make-up stays fixed.

**C#:** `double Combustion.FrozenSoundSpeed(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, ReadOnlySpan<double> molarMass, double t)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `n`, the moles. `molar_mass`, the mass of one mole of each species in kg/mol, above 0. `t`, the temperature in K.

**Result:** The speed of sound in m/s.

**It fails when:** `n`, `molar_mass` or `t` is not valid, or `t` is outside a species range.

### RocketFrozen

**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.

**C#:** `Rocket Combustion.RocketFrozen(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, ReadOnlySpan<double> molarMass, double tC, double pcPe)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `n`, the moles in the chamber. `molar_mass` in kg/mol. `t_c`, the chamber temperature in K. `pc_pe`, the chamber pressure divided by the exit pressure, above 1.

**Result:** A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s).

**It fails when:** an input is not valid, a temperature is outside a species range, or an inner search fails.

### RocketShifting

**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.

**C#:** `Rocket Combustion.RocketShifting(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, ReadOnlySpan<double> molarMass, double hR, double pcRatio, double pcPe, Options options, Span<double> n, Span<double> work)` (and an overload with `float`)

**Inputs:** `system`. `molar_mass` in kg/mol. `h_r`, the reactant enthalpy divided by R in mole kelvin. `pc_ratio`, the chamber pressure divided by the data pressure. `pc_pe`, the chamber pressure divided by the exit pressure, above 1. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** A rocket result, as for `rocket_frozen`. The exit moles are in `n`.

**It fails when:** an input is not valid, an equilibrium solve fails, or the throat search fails.

### ReactionSR

**In plain words:** Tells you how much the disorder of the energy changes in a reaction.

**C#:** `double Combustion.ReactionSR(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> nu, double t)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `nu`, the signed coefficients, one for each species. `t`, the temperature in K, inside every species range.

**Result:** The reaction entropy divided by R.

**It fails when:** `nu` or `t` is not valid, or `t` is outside a species range.

### ReactionCpR

**In plain words:** Tells you how the heat of a reaction changes when the temperature rises.

**C#:** `double Combustion.ReactionCpR(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> nu, double t)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `nu`, the signed coefficients, one for each species. `t`, the temperature in K, inside every species range.

**Result:** The reaction heat capacity divided by R.

**It fails when:** `nu` or `t` is not valid, or `t` is outside a species range.

### ReactionLnKc

**In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

**C#:** `double Combustion.ReactionLnKc(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> nu, double t, double pRef)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `nu`, the signed coefficients, one for each species. `t`, the temperature in K, inside every species range. `p_ref`, the reference pressure in Pa, above 0.

**Result:** The natural logarithm of the concentration equilibrium constant.

**It fails when:** `nu`, `p_ref` or `t` is not valid, or `t` is outside a species range.

### ArrheniusRate

**In plain words:** Tells you how fast a reaction goes at a given temperature.

**C#:** `double Combustion.ArrheniusRate(double a, double b, double eaR, double t)` (and an overload with `float`)

**Inputs:** `a`, the pre-exponential factor, 0 or more. `b`, the temperature exponent. `ea_r`, the activation energy divided by R, in K. `t`, the temperature in K, above 0.

**Result:** The rate constant k = a * t^b * exp(-ea_r / t), in the unit of `a`.

**It fails when:** an input is not valid or the result is not finite.

### ReverseRateConstant

**In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

**C#:** `double Combustion.ReverseRateConstant(double kf, double lnKc)` (and an overload with `float`)

**Inputs:** `kf`, the forward rate constant, 0 or more. `ln_kc`, the natural logarithm of the concentration equilibrium constant.

**Result:** The reverse rate constant.

**It fails when:** an input is not valid or the result is not finite.

### RateOfProgress

**In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

**C#:** `double Combustion.RateOfProgress(double kf, double kr, ReadOnlySpan<double> conc, ReadOnlySpan<double> nu)` (and an overload with `float`)

**Inputs:** `kf` and `kr`, the forward and reverse rate constants. `conc`, the concentrations (0 or more). `nu`, the signed coefficients, one for each concentration.

**Result:** The net rate.

**It fails when:** an input is not valid, the lists differ in length, or the result is not finite.

### ReflectedShock

**In plain words:** Find the shock that returns from a closed wall. The gas starts and ends at rest at the wall.

**C#:** `ReflectedShock Combustion.ReflectedShock(double gamma, double mach)` (and an overload with `float`)

**Inputs:** `gamma`, above 1. `mach`, the Mach number of the first shock, at least 1.

**Result:** A record with `Mach`, the Mach number of the returning shock, and `PRatio`, `RhoRatio` and `TRatio`, the ratios of pressure, density and temperature at the wall, compared with the gas behind the first shock.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

### RocketFiniteArea

**In plain words:** Find the gas states and nozzle performance when the combustion chamber has a finite area.

**C#:** `FiniteAreaRocket Combustion.RocketFiniteArea(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, ReadOnlySpan<double> molarMass, double hR, double pinjRatio, double pinjPe, double acAt, Span<double> nInjector, Span<double> nCombustor, Span<double> nExit, Span<double> work)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `formula`, the atoms of each element in each species (one row for each element, one column for each species). `b`, the total moles of each element. `molar_mass`, the mass of one mole of each species in kg/mol, above 0. `h_r`, the enthalpy divided by R, in mol K. `pinj_ratio`, the injector pressure divided by the data pressure, above 0. `pinj_pe`, the injector pressure divided by the exit pressure, above 1. `ac_at`, the combustor area divided by the throat area, at least 1. `n_injector`, `n_combustor` and `n_exit`, the lists that receive the moles of each species at the injector, at the end of the combustor and at the exit. `work`, the work list, with the length from `EquilibriumWorkLen`. It uses the default options.

**Result:** A record with the states `Injector` and `Combustor` (`T`, `PRatio`, `Velocity`, `NTotal`), `PInfRatio`, and `Rocket` (the nozzle result).

**It fails when:** an input or a list size is not valid, a temperature is outside a species range, the solve does not settle, or the matrix cannot be solved.

### RocketFiniteAreaWithOptions

**In plain words:** Find the finite-area chamber and nozzle result with your chosen solve limits.

**C#:** `FiniteAreaRocket Combustion.RocketFiniteAreaWithOptions(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, ReadOnlySpan<double> molarMass, double hR, double pinjRatio, double pinjPe, double acAt, Options options, Span<double> nInjector, Span<double> nCombustor, Span<double> nExit, Span<double> work)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `formula`, the atoms of each element in each species (one row for each element, one column for each species). `b`, the total moles of each element. `molar_mass`, the mass of one mole of each species in kg/mol, above 0. `h_r`, the enthalpy divided by R, in mol K. `pinj_ratio`, the injector pressure divided by the data pressure, above 0. `pinj_pe`, the injector pressure divided by the exit pressure, above 1. `ac_at`, the combustor area divided by the throat area, at least 1. `n_injector`, `n_combustor` and `n_exit`, the lists that receive the moles of each species at the injector, at the end of the combustor and at the exit. `work`, the work list, with the length from `EquilibriumWorkLen`. `options`, the tolerance and iteration limit.

**Result:** A record with the states `Injector` and `Combustor` (`T`, `PRatio`, `Velocity`, `NTotal`), `PInfRatio`, and `Rocket` (the nozzle result).

**It fails when:** an input or a list size is not valid, a temperature is outside a species range, the solve does not settle, or the matrix cannot be solved.

### EquilibriumNewtonWorkLen

**In plain words:** Count Newton work values.

**C#:** `long Combustion.EquilibriumNewtonWorkLen(int elements, int species)` (and an overload with `float`)

**Inputs:** `elements`, the number of elements. `species`, the number of species.

**Result:** The length that the `work` list must have.

**It fails when:** it does not fail.

### EquilibriumDerivativesWorkLen

**In plain words:** Count derivative work values.

**C#:** `long Combustion.EquilibriumDerivativesWorkLen(int elements, int species)` (and an overload with `float`)

**Inputs:** `elements`, the number of elements. `species`, the number of species.

**Result:** The length that the `work` list must have.

**It fails when:** it does not fail.

### EquilibriumNewtonTp

**In plain words:** Solve at fixed temperature and pressure.

**C#:** `Equilibrium Combustion.EquilibriumNewtonTp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, double t, double pRatio, Options options, Span<double> n, Span<double> work)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `formula`, the atoms of each element in each species (one row for each element, one column for each species). `b`, the total moles of each element. `t`, the temperature in K, inside every species range. `p_ratio`, the pressure divided by the data pressure, above 0. `options`, the tolerance and iteration limit. `n`, the list that receives the moles of each species. `work`, the work list, with the length from the work-length method. Take the length of `work` from `EquilibriumNewtonWorkLen`.

**Result:** The temperature in K, the total moles and the number of iterations. The moles of each species are in `n`.

**It fails when:** an input or a list size is not valid, the temperature is outside a species range, the matrix cannot be solved, or the iteration does not settle.

### EquilibriumNewtonHp

**In plain words:** Solve at fixed enthalpy and pressure.

**C#:** `Equilibrium Combustion.EquilibriumNewtonHp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, double hR, double pRatio, double tStart, Options options, Span<double> n, Span<double> work)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `formula`, the atoms of each element in each species (one row for each element, one column for each species). `b`, the total moles of each element. `h_r`, the enthalpy divided by R, in mol K. `p_ratio`, the pressure divided by the data pressure, above 0. `t_start`, the first guess of the temperature in K, inside every species range. `options`, the tolerance and iteration limit. `n`, the list that receives the moles of each species. `work`, the work list, with the length from the work-length method. Take the length of `work` from `EquilibriumNewtonWorkLen`.

**Result:** The temperature in K, the total moles and the number of iterations. The moles of each species are in `n`.

**It fails when:** an input or a list size is not valid, the temperature is outside a species range, the matrix cannot be solved, or the iteration does not settle.

### EquilibriumNewtonSp

**In plain words:** Solve at fixed entropy and pressure.

**C#:** `Equilibrium Combustion.EquilibriumNewtonSp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, double sR, double pRatio, double tStart, Options options, Span<double> n, Span<double> work)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `formula`, the atoms of each element in each species (one row for each element, one column for each species). `b`, the total moles of each element. `s_r`, the entropy divided by R, in mol. `p_ratio`, the pressure divided by the data pressure, above 0. `t_start`, the first guess of the temperature in K, inside every species range. `options`, the tolerance and iteration limit. `n`, the list that receives the moles of each species. `work`, the work list, with the length from the work-length method. Take the length of `work` from `EquilibriumNewtonWorkLen`.

**Result:** The temperature in K, the total moles and the number of iterations. The moles of each species are in `n`.

**It fails when:** an input or a list size is not valid, the temperature is outside a species range, the matrix cannot be solved, or the iteration does not settle.

### EquilibriumDerivatives

**In plain words:** Find heat capacity and sound gamma at equilibrium.

**C#:** `EquilibriumDerivatives Combustion.EquilibriumDerivatives(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, double t, double pRatio, Options options, Span<double> n, Span<double> work)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `formula`, the atoms of each element in each species (one row for each element, one column for each species). `b`, the total moles of each element. `t`, the temperature in K, inside every species range. `p_ratio`, the pressure divided by the data pressure, above 0. `options`, the tolerance and iteration limit. `n`, the list that receives the moles of each species. `work`, the work list, with the length from the work-length method. Take the length of `work` from `EquilibriumDerivativesWorkLen`.

**Result:** A record with the `Equilibrium` result, `CpR` and `CvR` (in mol), `DlnvDlnt` and `DlnvDlnp` (the log-volume derivatives), and `Gamma` and `GammaS` (no unit). The moles of each species are in `n`.

**It fails when:** an input or a list size is not valid, the temperature is outside a species range, the matrix cannot be solved, or the iteration does not settle.

### EquilibriumSoundSpeed

**In plain words:** Find sound speed at equilibrium.

**C#:** `double Combustion.EquilibriumSoundSpeed(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, double t, double pRatio, ReadOnlySpan<double> molarMass, Options options, Span<double> n, Span<double> work)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `formula`, the atoms of each element in each species (one row for each element, one column for each species). `b`, the total moles of each element. `t`, the temperature in K, inside every species range. `p_ratio`, the pressure divided by the data pressure, above 0. `molar_mass`, the mass of one mole of each species in kg/mol, above 0. `options`, the tolerance and iteration limit. `n`, the list that receives the moles of each species. `work`, the work list, with the length from the work-length method. Take the length of `work` from `EquilibriumDerivativesWorkLen`.

**Result:** The sound speed in m/s.

**It fails when:** a molar mass is not above 0, or an input or a list size is not valid, the temperature is outside a species range, the matrix cannot be solved, or the iteration does not settle.

Not in this language: `Nasa7::new`, `Nasa9::new`, `System::new`, `Options::validate`.

## Examples of the shock, reaction, flame and equilibrium functions

One example for each group of functions. It uses gases with a constant heat capacity.

```csharp
using RiceMath.Combustion;

// Shocks and detonation.
var det = Combustion.CjDetonation(1.4, 10.0);
var back = Combustion.ReflectedShock(1.4, 2.0);
var mach = Combustion.MachFromShockPressureRatio(1.4, 4.5);
Console.WriteLine($"CJ Mach: {det.Mach:F4}");
Console.WriteLine($"reflected Mach: {back.Mach:F4}");
Console.WriteLine($"Mach from pressure ratio 4.5: {mach:F4}");

// Reactions: A -> B, with two species.
Thermo a = new(100.0, 6000.0, (kind, t) => kind switch { ThermoKind.CpR => 3.5, ThermoKind.SR => 10.0, ThermoKind.GRt => 1.0, _ => 3.5 });
Thermo b = new(100.0, 6000.0, (kind, t) => kind switch { ThermoKind.CpR => 2.5, ThermoKind.SR => 12.0, ThermoKind.GRt => 3.0, _ => 2.5 });
double[] nu = [-1.0, 1.0];
Console.WriteLine($"reaction cp/R: {Combustion.ReactionCpR([a, b], nu, 1000.0):F4}");
Console.WriteLine($"reaction s/R: {Combustion.ReactionSR([a, b], nu, 1000.0):F4}");
Console.WriteLine($"reaction ln Kc: {Combustion.ReactionLnKc([a, b], nu, 1000.0, 101325.0):F4}");
var kr = Combustion.ReverseRateConstant(2.0, Math.Log(2.0));
Console.WriteLine($"reverse rate constant: {kr:F4}");
Console.WriteLine($"rate of progress: {Combustion.RateOfProgress(2.0, kr, [3.0, 1.0], nu):F4}");

// Flames: one species with cp/R = 3.5.
Thermo gas = new(100.0, 6000.0, (kind, t) => kind == ThermoKind.CpR ? 3.5 : kind == ThermoKind.HRt ? 3.5 : 0.0);
Console.WriteLine($"flame with loss: {Combustion.FlameTemperatureHpLoss([gas], [1.0], 300.0, [1.0], 175.0):F4}");
Console.WriteLine($"preheat: {Combustion.PreheatTemperatureHp([gas], [2.0], [1.0], 600.0):F4}");

// Equilibrium: one fixed gas (one element, one species).
var gasEq = new Thermo(200.0, 6000.0, (kind, t) => kind switch { ThermoKind.CpR => 3.5, ThermoKind.HRt => 3.5, ThermoKind.SR => 3.5 * Math.Log(t), _ => 3.5 - 3.5 * Math.Log(t) });
double[] formula = [1.0];
double[] bTotals = [1.0];
var options = new Options(1e-10, 100);
double[] n = new double[1];
double[] work = new double[Combustion.EquilibriumNewtonWorkLen(1, 1)];
var eq = Combustion.EquilibriumNewtonTp([gasEq], formula, bTotals, 1500.0, 1.0, options, n, work);
Console.WriteLine($"Newton TP: T = {eq.T:F1} K, n = {n[0]:F4}");
double[] workD = new double[Combustion.EquilibriumDerivativesWorkLen(1, 1)];
var der = Combustion.EquilibriumDerivatives([gasEq], formula, bTotals, 1500.0, 1.0, options, n, workD);
Console.WriteLine($"gamma_s: {der.GammaS:F4}");
double speed = Combustion.EquilibriumSoundSpeed([gasEq], formula, bTotals, 1500.0, 1.0, [0.028], options, n, workD);
Console.WriteLine($"sound speed: {speed:F4} m/s");
```

Output:

```text
CJ Mach: 3.9561
reflected Mach: 1.7321
Mach from pressure ratio 4.5: 2.0000
reaction cp/R: -1.0000
reaction s/R: 2.0000
reaction ln Kc: -2.0000
reverse rate constant: 1.0000
rate of progress: 5.0000
flame with loss: 250.0000
preheat: 300.0000
Newton TP: T = 1500.0 K, n = 1.0000
gamma_s: 1.4000
sound speed: 789.6738 m/s
```

## Functions of the C library without a C# method

| Function | Reason |
| --- | --- |
| `rm_combustion_error_kind` | The library turns each status code into an exception kind itself, so no number reaches your code. |

## Release notes

- 0.1: first release of the .NET assembly. It has a method for each function of the C library (the one exception is in the table above), the exception type `CombustionException`, and the loader with the variable `RICEMATH_COMBUSTION_LIB`.

The source of this page is at [https://github.com/ricemath/ricemath-combustion/tree/main/csharp](https://github.com/ricemath/ricemath-combustion/tree/main/csharp).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
