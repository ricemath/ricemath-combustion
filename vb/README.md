# combustion, for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-combustion/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-combustion/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-combustion/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-combustion/blob/main/vb/README.md)

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle. Engineers who design engines, burners and rockets use it. Students use it to learn.

This page is for VB.NET on .NET 10 or newer. A Visual Basic program calls the assembly `RiceMath.Combustion` of the page [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md). There is no second package. The assembly calls the C library of this project. You give the library the data of each species. The library holds no species data. VBA in Office (macros in Word or Excel) is not covered here. For Excel, see the page [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md).

## Install

```sh
dotnet add package RiceMath.Combustion --version 0.1.2
```

If the registry does not have this version, build it from the source. You need the .NET 10 SDK:

1. Build the C library with `cargo build --release -p ricemath-combustion-capi`. The file is then in `target/release/`.
2. Add a project reference to `csharp/src/RiceMath.Combustion.csproj` in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="path/to/csharp/src/RiceMath.Combustion.csproj" />
</ItemGroup>
```

3. Set the environment variable `RICEMATH_COMBUSTION_LIB` to the full path of the C library file. The file is `libricemath_combustion_capi.so` on Linux, `libricemath_combustion_capi.dylib` on macOS and `ricemath_combustion_capi.dll` on Windows.

The project `vb/example/Example.vbproj` is a working example of such a reference.

## Quick start

This program calls a plain function, a function that gives a structure, a function with a measured number, and a function that rejects its input.

```vb
Imports System.Globalization
Imports RiceMath.Combustion

Module Example
    Sub Main()
        Dim inv As CultureInfo = CultureInfo.InvariantCulture
        Dim area As Double = Combustion.AreaRatioFromMach(1.4, 2.0)
        Console.WriteLine("area ratio at Mach 2: " & area.ToString("F4", inv))

        Dim shock As Shock = Combustion.NormalShock(1.4, 2.0)
        Console.WriteLine("Mach behind the shock: " & shock.Mach.ToString("F4", inv))

        Dim k As Uncertain = Combustion.ArrheniusRate(Measured.Exact(1.0E+10), Measured.Exact(0.5), Measured.Exact(8000.0), New Measured(1000.0, 10.0))
        Console.WriteLine("k = " & k.Value.ToString("0.000000e+0", inv) & " +/- " & k.StdDev.ToString("0.000e+0", inv))

        Try
            Combustion.AreaRatioFromMach(1.4, -1.0)
        Catch e As CombustionException
            Console.WriteLine(e.Kind.ToString() & ": argument " & e.ArgumentPosition.ToString(inv) & " (" & e.Field & "): " & e.Reason)
        End Try
    End Sub
End Module
```

Output:

```text
area ratio at Mach 2: 1.6875
Mach behind the shock: 0.5774
k = 1.060826e+8 +/- 9.017e+6
InvalidInput: argument 2 (mach): must be finite and greater than 0
```

## Errors

When the C library rejects an input, the method throws `CombustionException`. The process does not stop. Catch it with `Try` and `Catch e As CombustionException`. The exception has these properties: `Kind` (`InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence`, `Singular`, `NullPointer`, `Panic` or `Unknown`), `ArgumentPosition` (the number of the argument at fault, counted from 1, or 0), `Field` (the name of the input), and `Reason` (a short text). A status code never reaches your program as a number.

## Numbers with an uncertainty

If you know the standard deviation of an input, pass a `Measured` for each real argument, in the order of the plain method. `New Measured(value, stdDev)` makes one. `Measured.Exact(x)` is an exact input. The result is an `Uncertain` with `Value`, `StdDev` and `Gradient`. `Value` is the same number as the plain result. A method with more than one output returns a structure of `Uncertain` values.

A result can have a note. `Warnings` lists the notes, for example `near_limit: input pe_pc is within 2 standard deviations of its limit; the result is valid`. A note is not a failure: you get the full result. If a jump of the function lies within 2 standard deviations, the output is unavailable. `IsAvailable` is then `False`, and reading `Value`, `StdDev` or `Gradient` throws `CombustionException` with kind `Unavailable`. A `Measured` with a negative, infinite or NaN standard deviation throws kind `BadStdDev`.

## Functions

Each function is a `Shared` method of `RiceMath.Combustion.Combustion`. The page [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) has the inputs, the result and the failure cases of each one. Each function with a `Double` input has a form with `Single`. A function with a standard deviation takes `Measured` values.

| Function | What it does |
| --- | --- |
| `EquilibriumCondensedWorkLen` | Tells you how much work memory to reserve for phase equilibrium. |
| `EquilibriumCondensedTp` | Finds the gas and solid or liquid amounts at a given temperature and pressure. |
| `EquilibriumIonsWorkLen` | Tells you how much work memory to reserve for ion equilibrium. |
| `EquilibriumIonsTp` | Finds charged gas amounts while keeping total charge zero. |
| `MixtureCpR` | Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant. |
| `MixtureHR` | Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure. |
| `MixtureSR` | Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same. |
| `TemperatureFromEnthalpy` | Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same. |
| `TemperatureFromEntropy` | Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same. |
| `ElementTotals` | Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium. |
| `StoichiometricRatio` | Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture. |
| `EquivalenceRatio` | Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture. |
| `ReactionHR` | Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat. |
| `ReactionLnKp` | Tells you which side of a reaction the balance favors. A large result means more products at equilibrium. |
| `MixtureUR` | Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels. |
| `FlameTemperatureHp` | Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners. |
| `FlameTemperatureUv` | Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels. |
| `ExplosionPressureRatio` | Tells you how many times the pressure rises when a mixture burns in a closed vessel. |
| `FlameTemperatureHpLoss` | Tells you how hot a flame gets at constant pressure when some heat leaves the flame. |
| `PreheatTemperatureHp` | Tells you how warm you must heat the reactants to reach a flame temperature that you want. |
| `CjDetonation` | Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound. |
| `EquilibriumWorkLen` | Tells you how much work space the equilibrium functions need. Ask it before you make the work list. |
| `EquilibriumTp` | Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled. |
| `EquilibriumHp` | Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart. |
| `EquilibriumSp` | Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure. |
| `SolveDense` | Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too. |
| `CharacteristicVelocity` | Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle. |
| `ThrustCoefficient` | Tells you how much a nozzle multiplies the chamber pressure into thrust. |
| `ExhaustVelocity` | Tells you how fast the gas leaves the nozzle. |
| `AreaRatioFromMach` | Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number. |
| `PressureRatioFromMach` | Tells you how far the pressure drops in a nozzle at a given Mach number. |
| `MachFromAreaRatio` | Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose. |
| `NormalShock` | Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state. |
| `MachFromShockPressureRatio` | Tells you how fast a shock moves when you know how much it raises the pressure. |
| `FrozenGamma` | Tells you the gamma of a mixture at one temperature when its make-up stays fixed. |
| `FrozenSoundSpeed` | Tells you how fast sound moves in a mixture whose make-up stays fixed. |
| `RocketFrozen` | Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape. |
| `RocketShifting` | Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case. |
| `ReactionSR` | Tells you how much the disorder of the energy changes in a reaction. |
| `ReactionCpR` | Tells you how the heat of a reaction changes when the temperature rises. |
| `ReactionLnKc` | Tells you which side of a reaction the balance favors, in terms of concentration and not pressure. |
| `ArrheniusRate` | Tells you how fast a reaction goes at a given temperature. |
| `ReverseRateConstant` | Tells you how fast a reaction runs backward when you know its forward speed and its balance. |
| `RateOfProgress` | Tells you how fast a reaction moves forward, net of the backward movement. |
| `ReflectedShock` | Find the shock that returns from a closed wall. The gas starts and ends at rest at the wall. |
| `RocketFiniteArea` | Find the gas states and nozzle performance when the combustion chamber has a finite area. |
| `RocketFiniteAreaWithOptions` | Find the finite-area chamber and nozzle result with your chosen solve limits. |
| `EquilibriumNewtonWorkLen` | Count Newton work values. |
| `EquilibriumDerivativesWorkLen` | Count derivative work values. |
| `EquilibriumNewtonTp` | Solve at fixed temperature and pressure. |
| `EquilibriumNewtonHp` | Solve at fixed enthalpy and pressure. |
| `EquilibriumNewtonSp` | Solve at fixed entropy and pressure. |
| `EquilibriumDerivatives` | Find heat capacity and sound gamma at equilibrium. |
| `EquilibriumSoundSpeed` | Find sound speed at equilibrium. |

Not in this language: `Nasa7::new`, `Nasa9::new`, `System::new`, `Options::validate`.

## Release notes

For release history, see the project changelog.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
