# combustion, for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#vb)

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle. Engineers who design engines, burners and rockets use it. Students use it to learn.

This page is for the assembly `RiceMath.Combustion`. It targets .NET 10 (`net10.0`). It calls the C library of this project through `LibraryImport` P/Invoke. It has no other package. You give the library the data of each species. The library holds no species data. F# and Visual Basic programs call the same assembly.

## Install

You need the .NET 10 SDK.

The package is not on NuGet today. Until then, build it from the source:

1. Build the C library with `cargo build --release -p ricemath-combustion-capi`. The file is then in `target/release/`.
2. Build the assembly with `dotnet build csharp/src/RiceMath.Combustion.csproj`.
3. Add a reference to it in your project with `dotnet add reference csharp/src/RiceMath.Combustion.csproj`.
4. Set the environment variable `RICEMATH_COMBUSTION_LIB` to the full path of the C library file. The file is `libricemath_combustion_capi.so` on Linux, `libricemath_combustion_capi.dylib` on macOS and `ricemath_combustion_capi.dll` on Windows.

When the package is on NuGet, this command installs it:

```
dotnet add package RiceMath.Combustion
```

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

Each method is a `public static` method of `RiceMath.Combustion.Combustion`.

### AreaRatioFromMach

**In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

**C#:** `double Combustion.AreaRatioFromMach(double gamma, double mach)` (and an overload with `float`)

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local area divided by the throat area.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

### CharacteristicVelocity

**In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

**C#:** `double Combustion.CharacteristicVelocity(double gamma, double rSpecific, double tC)` (and an overload with `float`)

**Inputs:** `gamma`, above 1. `r_specific`, the gas constant for one kilogram, in J/(kg K), above 0. `t_c`, the chamber temperature in K, above 0.

**Result:** The characteristic velocity in m/s.

**It fails when:** an input is not finite or not in its range.

### ElementTotals

**In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

**C#:** `void Combustion.ElementTotals(ReadOnlySpan<double> formula, ReadOnlySpan<double> n, Span<double> b)` (and an overload with `float`)

**Inputs:** `formula`, the atoms of each element in each species (one row for each element, one column for each species). `n`, the moles of each species (0 or more). `b`, the output list for the totals.

**Result:** The moles of atoms of each element, written into `b`.

**It fails when:** `b` is empty, `n` has a bad number or the wrong size for `formula`, or a formula number is not finite.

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

### EquilibriumTp

**In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

**C#:** `Equilibrium Combustion.EquilibriumTp(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> formula, ReadOnlySpan<double> b, double t, double pRatio, Options options, Span<double> n, Span<double> work)` (and an overload with `float`)

**Inputs:** `system`, the species and the atom totals. `t`, the temperature in K, inside every species range. `p_ratio`, the pressure divided by the data pressure, above 0. `options`, the iteration settings. `n`, the list that receives the moles of each species. `work`, the work list.

**Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`.

**It fails when:** an input or a list size is not valid, the temperature ranges do not overlap, the iteration does not settle in the limit, or the matrix cannot be solved.

### EquilibriumWorkLen

**In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

**C#:** `long Combustion.EquilibriumWorkLen(int elements, int species)`

**Inputs:** `elements`, the number of elements. `species`, the number of species.

**Result:** The length that the `work` list must have.

**It fails when:** it does not fail.

### EquivalenceRatio

**In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

**C#:** `double Combustion.EquivalenceRatio(ReadOnlySpan<double> valence, ReadOnlySpan<double> fuel, ReadOnlySpan<double> oxidizer, double ratio)` (and an overload with `float`)

**Inputs:** `valence`, `fuel` and `oxidizer` as for `stoichiometric_ratio`. `ratio`, the units of oxidizer for each unit of fuel in your mixture, above 0.

**Result:** The equivalence ratio, with no unit.

**It fails when:** the lists differ in length, a number is not finite, the fuel and oxidizer sums have the wrong sign, or `ratio` is not above 0.

### ExhaustVelocity

**In plain words:** Tells you how fast the gas leaves the nozzle.

**C#:** `double Combustion.ExhaustVelocity(double gamma, double rSpecific, double tC, double pePc)` (and an overload with `float`)

**Inputs:** `gamma`, above 1. `r_specific` in J/(kg K), above 0. `t_c` in K, above 0. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1.

**Result:** The exit speed in m/s.

**It fails when:** an input is not finite or not in its range.

### ExplosionPressureRatio

**In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

**C#:** `double Combustion.ExplosionPressureRatio(ReadOnlySpan<double> reactants, double tReactants, ReadOnlySpan<double> products, double tProducts)` (and an overload with `float`)

**Inputs:** `reactants` and `products`, the moles (equal lengths, totals above 0). `t_reactants` and `t_products`, the temperatures in K, above 0.

**Result:** The final pressure divided by the start pressure, with no unit.

**It fails when:** a list or a temperature is not valid, or the lists differ in length.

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

### MachFromAreaRatio

**In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

**C#:** `double Combustion.MachFromAreaRatio(double gamma, double areaRatio, bool supersonic)` (and an overload with `float`)

**Inputs:** `gamma`, above 1. `area_ratio`, at least 1. `supersonic`, true for the faster answer and false for the slower one.

**Result:** The Mach number. At area ratio 1 it is 1.

**It fails when:** an input is not valid, the search has no answer in its range, or the search does not finish.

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

### MixtureUR

**In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

**C#:** `double Combustion.MixtureUR(ReadOnlySpan<Thermo> thermo, ReadOnlySpan<double> n, double t)` (and an overload with `float`)

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species.

**Result:** The internal energy divided by R, in mole kelvin.

**It fails when:** `n` or `t` is not valid, or `t` is outside a species range.

### PressureRatioFromMach

**In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

**C#:** `double Combustion.PressureRatioFromMach(double gamma, double mach)` (and an overload with `float`)

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local pressure divided by the chamber pressure.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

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

### SolveDense

**In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

**C#:** `void Combustion.SolveDense(int n, Span<double> a, Span<double> b)` (and an overload with `float`)

**Inputs:** `n`, the number of equations, at least 1. `a`, the `n` by `n` numbers, row by row. `b`, the `n` right-hand numbers.

**Result:** Nothing. The answer replaces `b`.

**It fails when:** a size is wrong, a number is not finite, or the matrix is singular (has no single answer).

### StoichiometricRatio

**In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

**C#:** `double Combustion.StoichiometricRatio(ReadOnlySpan<double> valence, ReadOnlySpan<double> fuel, ReadOnlySpan<double> oxidizer)` (and an overload with `float`)

**Inputs:** `valence`, the signed charge number of each element. `fuel` and `oxidizer`, the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass).

**Result:** The units of oxidizer for each unit of fuel.

**It fails when:** the lists differ in length, a number is not finite, or the fuel and oxidizer sums have the wrong sign.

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

### ThrustCoefficient

**In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

**C#:** `double Combustion.ThrustCoefficient(double gamma, double pePc, double paPc, double areaRatio)` (and an overload with `float`)

**Inputs:** `gamma`, above 1. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. `ambient_pc`, the outside pressure divided by the chamber pressure, 0 or more. `area_ratio`, the exit area divided by the throat area, at least 1.

**Result:** The thrust coefficient, with no unit.

**It fails when:** an input is not finite or not in its range.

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
