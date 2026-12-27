# combustion, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#vb)

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle. Engineers who design engines, burners and rockets use it. Students and researchers use it too.

This page is for the Java package `com.ricemath.combustion`. It calls the C library of this project with the Foreign Function and Memory API. It needs Java 22 or newer. It has no other package and no JNI code. You give the package the data of each species. The package holds no species data.

## Install

The package is not on Maven Central today. Until then, build it from the source. You need JDK 22 or later:

1. Build the C library: `cargo build --release -p ricemath-combustion-capi`. The file is then in `target/release/`.
2. Compile the classes: `mkdir -p out` and then `javac --release 22 -d out java/src/main/java/com/ricemath/combustion/*.java`.
3. Make the jar: `jar --create --file ricemath-combustion.jar -C out .`
4. Put the jar on your class path. Start Java with `-Dricemath.combustion.lib=<full path of the C library file>` and `--enable-native-access=ALL-UNNAMED`.

When the package is on Maven Central, this command installs it. The jar then contains the C library, so you do not need to install it separately.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-combustion</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle (Kotlin or Groovy):

```gradle
implementation("com.ricemath:ricemath-combustion:0.1.2")
```

The release jar contains these platforms:

| Operating system | Architecture | Resource directory |
|---|---|---|
| Linux (glibc, Ubuntu 24.04 or compatible) | x86_64 | `native/linux-x86_64/` |
| Linux (glibc, Ubuntu 24.04 or compatible) | aarch64 | `native/linux-aarch64/` |
| macOS 15 or newer | x86_64 | `native/macos-x86_64/` |
| macOS 15 or newer | aarch64 | `native/macos-aarch64/` |
| Windows | x86_64 | `native/windows-x86_64/` |

`amd64` maps to `x86_64`; `arm64` maps to `aarch64`. Windows ARM64 and Linux musl libraries are not bundled.
A missing platform produces an error that names the platform and `ricemath.combustion.lib`.
The loader checks these locations in order:

1. The file named by the system property `ricemath.combustion.lib`.
2. The file named by the environment variable `RICEMATH_COMBUSTION_LIB`.
3. `native/<os>-<arch>/<file>` in the jar.

The bundled file is copied to a private temporary directory for the process. At shutdown the
loader closes its native arena and deletes the file and directory. Java must be able to write
and load native code from its temporary directory; set `java.io.tmpdir` if necessary.
Start Java with `--enable-native-access=ALL-UNNAMED` to permit the FFM calls.

To build from a checkout without Maven or downloads:

```sh
cargo build --offline --locked --release -j 2 --manifest-path capi/Cargo.toml
mkdir -p out
javac --release 22 -d out java/src/main/java/com/ricemath/combustion/*.java
```

The example below uses those classes and an explicit C library path. The offline gate also
builds `target/java/ricemath-combustion.jar` with the current platform's C library and runs the
Java tests from that jar without a loader override. Maven's source and javadoc jars are made
by `mvn -f java/pom.xml package` after native resources have been staged under
`target/java/resources/native/`.

The Maven workflow uses the same runners as `c-release.yml`. A manual run builds and tests only.
Only a `v<version>` tag can publish, after all platforms pass, from the `maven-central` environment.
That environment must supply `MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD`,
`MAVEN_GPG_PRIVATE_KEY` (an armored signing key) and `MAVEN_GPG_PASSPHRASE`.
An existing version on Maven Central is skipped. No account or secret is created by the workflow.

## Quick start

This program asks for the area ratio of a nozzle at Mach 2 for a gas with gamma 1.4. Then it makes an input error on purpose.

```java
import com.ricemath.combustion.Combustion;
import com.ricemath.combustion.CombustionException;

public class Example {
    public static void main(String[] args) {
        double ratio = Combustion.areaRatioFromMach(1.4, 2.0);
        System.out.println("nozzle area ratio at Mach 2: " + ratio);
        try {
            Combustion.areaRatioFromMach(0.5, 2.0);
        } catch (CombustionException e) {
            System.out.println("kind: " + e.kind());
            System.out.println("argument: " + e.argument());
            System.out.println("field: " + e.field());
            System.out.println("reason: " + e.reason());
        }
    }
}
```

Run it:

```sh
javac --release 22 -cp out -d out Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.combustion.lib=target/release/libricemath_combustion_capi.so -cp out Example
```

It prints:

```text
nozzle area ratio at Mach 2: 1.6875000000000004
kind: INVALID_INPUT
argument: 1
field: gamma
reason: must be finite and above the lower bound
```

## Errors

Every method that can fail throws `CombustionException`. It is an unchecked exception. Read the error like this:

- `kind()` is a value of the enum `ErrorKind`: `INVALID_INPUT`, `OUT_OF_RANGE`, `NO_SOLUTION`, `NO_CONVERGENCE`, `SINGULAR`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` or `LIBRARY_NOT_FOUND` (the C library file was not found).
- `argument()` is the position of the input at fault, counted from 1. It is 0 when no input is at fault.
- `field()` and `reason()` name the input and tell why it failed.
- `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()` give the numbers of the library. `hasExpected()`, `hasFound()`, `hasIndex()`, `hasExpectedValue()` and `hasFoundValue()` tell if the library set them. An unset number is 0.

The package never gives you a status code of the C library as a number. The process does not stop on a bad input.

If your species callback throws an exception, the package stops the solve and throws that same exception again from the method.

## Number types

Each function has a `double` form. Where the C library has an `f32` form, the method has an overload that takes `float` arguments and the types with the suffix `F32`: `ThermoF32`, `SpeciesSystemF32`, `OptionsF32`, `EquilibriumF32`, `DetonationF32`, `RocketF32` and `ShockF32`. The method `equilibriumWorkLenF32` has its own name because its arguments are the same in both forms.

A species is a `Thermo(tLow, tHigh, eval)`. The function `eval(quantity, t)` gives one property of the species at the temperature `t` in K. The `quantity` is one of `Combustion.Quantity.CP_R` (heat capacity divided by R), `H_RT` (enthalpy divided by R times T), `S_R` (entropy divided by R) and `G_RT` (Gibbs energy divided by R times T).

An array argument that is also a result (`n`, `b`, and `a` of `solveDense`) is changed in place. The equilibrium methods take `n` as the first guess and write the moles into it. They make the work space themselves.

## Functions

Each method is a `public static` method of `com.ricemath.combustion.Combustion`. The equilibrium methods return a record of the type `Equilibrium`; `rocketFrozen` and `rocketShifting` return `Rocket`; `cjDetonation` returns `Detonation`; `normalShock` returns `Shock`.

### mixtureCpR

**In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

**Java:** `double Combustion.mixtureCpR(Thermo[] thermo, double[] n, double t)`

**Inputs:** `thermo`, the species. `n`, the moles of each species (0 or more, total above 0). `t`, the temperature in K, above 0 and inside the range of each species.

**Result:** The heat capacity divided by R, in the unit of `n` (moles).

**It fails when:** `n` has the wrong length or a bad number, `t` is not valid, or `t` is outside the range of a species.

### mixtureHR

**In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

**Java:** `double Combustion.mixtureHR(Thermo[] thermo, double[] n, double t)`

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species.

**Result:** The enthalpy divided by R, in mole kelvin.

**It fails when:** `n` is not valid, `t` is not valid, or `t` is outside a species range.

### mixtureSR

**In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

**Java:** `double Combustion.mixtureSR(Thermo[] thermo, double[] n, double t, double pRatio)`

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K. `p_ratio`, the pressure divided by the pressure of the species data, above 0, no unit.

**Result:** The entropy divided by R, with the term for the mixing of the species.

**It fails when:** `n`, `t` or `p_ratio` is not valid, or `t` is outside a species range.

### temperatureFromEnthalpy

**In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

**Java:** `double Combustion.temperatureFromEnthalpy(Thermo[] thermo, double[] n, double hR)`

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `h_r`, the enthalpy divided by R in mole kelvin. It must lie between the values at the two ends of the common temperature range.

**Result:** The temperature in K.

**It fails when:** `n` or `h_r` is not valid, the species ranges do not overlap, `h_r` is outside the range, or the search does not finish in 200 steps.

### temperatureFromEntropy

**In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

**Java:** `double Combustion.temperatureFromEntropy(Thermo[] thermo, double[] n, double sR, double pRatio)`

**Inputs:** `thermo`, the species. `n`, the moles. `s_r`, the entropy divided by R. `p_ratio`, the new pressure divided by the data pressure, above 0, no unit.

**Result:** The temperature in K.

**It fails when:** an input is not valid, the species ranges do not overlap, `s_r` is outside the range, or the search does not finish in 200 steps.

### elementTotals

**In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

**Java:** `void Combustion.elementTotals(double[] formula, double[] n, double[] b)`
`void Combustion.elementTotals(float[] formula, float[] n, float[] b)`

**Inputs:** `formula`, the atoms of each element in each species (one row for each element, one column for each species). `n`, the moles of each species (0 or more). `b`, the output list for the totals.

**Result:** The moles of atoms of each element, written into `b`.

**It fails when:** `b` is empty, `n` has a bad number or the wrong size for `formula`, or a formula number is not finite.

### stoichiometricRatio

**In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

**Java:** `double Combustion.stoichiometricRatio(double[] valence, double[] fuel, double[] oxidizer)`
`float Combustion.stoichiometricRatio(float[] valence, float[] fuel, float[] oxidizer)`

**Inputs:** `valence`, the signed charge number of each element. `fuel` and `oxidizer`, the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass).

**Result:** The units of oxidizer for each unit of fuel.

**It fails when:** the lists differ in length, a number is not finite, or the fuel and oxidizer sums have the wrong sign.

### equivalenceRatio

**In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

**Java:** `double Combustion.equivalenceRatio(double[] valence, double[] fuel, double[] oxidizer, double ratio)`
`float Combustion.equivalenceRatio(float[] valence, float[] fuel, float[] oxidizer, float ratio)`

**Inputs:** `valence`, `fuel` and `oxidizer` as for `stoichiometric_ratio`. `ratio`, the units of oxidizer for each unit of fuel in your mixture, above 0.

**Result:** The equivalence ratio, with no unit.

**It fails when:** the lists differ in length, a number is not finite, the fuel and oxidizer sums have the wrong sign, or `ratio` is not above 0.

### reactionHR

**In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

**Java:** `double Combustion.reactionHR(Thermo[] thermo, double[] nu, double t)`

**Inputs:** `thermo`, the species. `nu`, the coefficient of each species (negative for reactants, positive for products). `t`, the temperature in K, inside the range of every species.

**Result:** The reaction enthalpy divided by R, in K.

**It fails when:** `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range.

### reactionLnKp

**In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

**Java:** `double Combustion.reactionLnKp(Thermo[] thermo, double[] nu, double t)`

**Inputs:** `thermo`, the species. `nu`, the coefficient of each species (negative for reactants). `t`, the temperature in K, inside the range of every species.

**Result:** The natural logarithm of the equilibrium constant, with no unit.

**It fails when:** `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range.

### mixtureUR

**In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

**Java:** `double Combustion.mixtureUR(Thermo[] thermo, double[] n, double t)`

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside the range of each species.

**Result:** The internal energy divided by R, in mole kelvin.

**It fails when:** `n` or `t` is not valid, or `t` is outside a species range.

### flameTemperatureHp

**In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

**Java:** `double Combustion.flameTemperatureHp(Thermo[] thermo, double[] reactants, double tReactants, double[] products)`

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles of each species (0 or more, totals above 0). `t_reactants`, the start temperature in K, inside the common range.

**Result:** The flame temperature in K.

**It fails when:** an input is not valid, the species ranges do not overlap, the heat target is not reached in the range, or the search does not finish.

### flameTemperatureUv

**In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

**Java:** `double Combustion.flameTemperatureUv(Thermo[] thermo, double[] reactants, double tReactants, double[] products)`

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles. `t_reactants`, the start temperature in K, inside the common range.

**Result:** The flame temperature in K.

**It fails when:** an input is not valid, the species ranges do not overlap, the energy target is not reached in the range, or the search does not finish.

### explosionPressureRatio

**In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

**Java:** `double Combustion.explosionPressureRatio(double[] reactants, double tReactants, double[] products, double tProducts)`
`float Combustion.explosionPressureRatio(float[] reactants, float tReactants, float[] products, float tProducts)`

**Inputs:** `reactants` and `products`, the moles (equal lengths, totals above 0). `t_reactants` and `t_products`, the temperatures in K, above 0.

**Result:** The final pressure divided by the start pressure, with no unit.

**It fails when:** a list or a temperature is not valid, or the lists differ in length.

### flameTemperatureHpLoss

**In plain words:** Tells you how hot a flame gets at constant pressure when some heat leaves the flame.

**Java:** `double Combustion.flameTemperatureHpLoss(Thermo[] thermo, double[] reactants, double tReactants, double[] products, double heatLossR)`

**Inputs:** As `flame_temperature_hp`, plus `heat_loss_r`, the heat removed divided by R in mole kelvin. A negative number adds heat.

**Result:** The flame temperature in K.

**It fails when:** an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps.

### preheatTemperatureHp

**In plain words:** Tells you how warm you must heat the reactants to reach a flame temperature that you want.

**Java:** `double Combustion.preheatTemperatureHp(Thermo[] thermo, double[] reactants, double[] products, double tFlame)`

**Inputs:** `thermo`, the species. `reactants` and `products`, the moles. `t_flame`, the wanted flame temperature in K, inside every species range.

**Result:** The start temperature of the reactants in K.

**It fails when:** an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps.

### cjDetonation

**In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

**Java:** `Detonation Combustion.cjDetonation(double gamma, double qRt)`
`DetonationF32 Combustion.cjDetonation(float gamma, float qRt)`

**Inputs:** `gamma`, above 1, no unit. `q_rt`, the heat released divided by R times the start temperature, 0 or more, no unit.

**Result:** Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave.

**It fails when:** `gamma` or `q_rt` is not valid, or the result is not finite.

### equilibriumWorkLen

**In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

**Java:** `long Combustion.equilibriumWorkLen(long elements, long species)`

**Inputs:** `elements`, the number of elements. `species`, the number of species.

**Result:** The length that the `work` list must have.

**It fails when:** it does not fail.

### equilibriumTp

**In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

**Java:** `Equilibrium Combustion.equilibriumTp(SpeciesSystem system, double t, double pRatio, Options options, double[] n)`

**Inputs:** `system`, the species and the atom totals. `t`, the temperature in K, inside every species range. `p_ratio`, the pressure divided by the data pressure, above 0. `options`, the iteration settings. `n`, the list that receives the moles of each species. `work`, the work list.

**Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`.

**It fails when:** an input or a list size is not valid, the temperature ranges do not overlap, the iteration does not settle in the limit, or the matrix cannot be solved.

### equilibriumHp

**In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

**Java:** `Equilibrium Combustion.equilibriumHp(SpeciesSystem system, double hR, double pRatio, Options options, double[] n)`

**Inputs:** `system`. `h_r`, the enthalpy divided by R in mole kelvin. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** The temperature, the total moles and the iterations. The moles are in `n`.

**It fails when:** an input is not valid, `h_r` is outside the range of the data, or the inner solve fails.

### equilibriumSp

**In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

**Java:** `Equilibrium Combustion.equilibriumSp(SpeciesSystem system, double sR, double pRatio, Options options, double[] n)`

**Inputs:** `system`. `s_r`, the entropy divided by R. `p_ratio`, the pressure ratio, above 0. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** The temperature, the total moles and the iterations. The moles are in `n`.

**It fails when:** an input is not valid, `s_r` is outside the range of the data, or the inner solve fails.

### solveDense

**In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

**Java:** `void Combustion.solveDense(double[] a, double[] b)`
`void Combustion.solveDense(float[] a, float[] b)`

**Inputs:** `n`, the number of equations, at least 1. `a`, the `n` by `n` numbers, row by row. `b`, the `n` right-hand numbers.

**Result:** Nothing. The answer replaces `b`.

**It fails when:** a size is wrong, a number is not finite, or the matrix is singular (has no single answer).

### characteristicVelocity

**In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

**Java:** `double Combustion.characteristicVelocity(double gamma, double rSpecific, double tC)`
`float Combustion.characteristicVelocity(float gamma, float rSpecific, float tC)`

**Inputs:** `gamma`, above 1. `r_specific`, the gas constant for one kilogram, in J/(kg K), above 0. `t_c`, the chamber temperature in K, above 0.

**Result:** The characteristic velocity in m/s.

**It fails when:** an input is not finite or not in its range.

### thrustCoefficient

**In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

**Java:** `double Combustion.thrustCoefficient(double gamma, double pePc, double paPc, double areaRatio)`
`float Combustion.thrustCoefficient(float gamma, float pePc, float paPc, float areaRatio)`

**Inputs:** `gamma`, above 1. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. `ambient_pc`, the outside pressure divided by the chamber pressure, 0 or more. `area_ratio`, the exit area divided by the throat area, at least 1.

**Result:** The thrust coefficient, with no unit.

**It fails when:** an input is not finite or not in its range.

### exhaustVelocity

**In plain words:** Tells you how fast the gas leaves the nozzle.

**Java:** `double Combustion.exhaustVelocity(double gamma, double rSpecific, double tC, double pePc)`
`float Combustion.exhaustVelocity(float gamma, float rSpecific, float tC, float pePc)`

**Inputs:** `gamma`, above 1. `r_specific` in J/(kg K), above 0. `t_c` in K, above 0. `pe_pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1.

**Result:** The exit speed in m/s.

**It fails when:** an input is not finite or not in its range.

### areaRatioFromMach

**In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

**Java:** `double Combustion.areaRatioFromMach(double gamma, double mach)`
`float Combustion.areaRatioFromMach(float gamma, float mach)`

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local area divided by the throat area.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

### pressureRatioFromMach

**In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

**Java:** `double Combustion.pressureRatioFromMach(double gamma, double mach)`
`float Combustion.pressureRatioFromMach(float gamma, float mach)`

**Inputs:** `gamma`, above 1. `mach`, above 0.

**Result:** The local pressure divided by the chamber pressure.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

### machFromAreaRatio

**In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

**Java:** `double Combustion.machFromAreaRatio(double gamma, double areaRatio, boolean supersonic)`
`float Combustion.machFromAreaRatio(float gamma, float areaRatio, boolean supersonic)`

**Inputs:** `gamma`, above 1. `area_ratio`, at least 1. `supersonic`, true for the faster answer and false for the slower one.

**Result:** The Mach number. At area ratio 1 it is 1.

**It fails when:** an input is not valid, the search has no answer in its range, or the search does not finish.

### normalShock

**In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

**Java:** `Shock Combustion.normalShock(double gamma, double mach)`
`ShockF32 Combustion.normalShock(float gamma, float mach)`

**Inputs:** `gamma`, above 1. `mach`, the Mach number in front of the shock, at least 1.

**Result:** Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure.

**It fails when:** `gamma` or `mach` is not finite or not in its range.

### machFromShockPressureRatio

**In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

**Java:** `double Combustion.machFromShockPressureRatio(double gamma, double p2P1)`
`float Combustion.machFromShockPressureRatio(float gamma, float p2P1)`

**Inputs:** `gamma`, above 1. `p2_p1`, the pressure behind the shock divided by the pressure in front, at least 1.

**Result:** The Mach number in front of the shock.

**It fails when:** `gamma` or `p2_p1` is not finite or not in its range.

### frozenGamma

**In plain words:** Tells you the gamma of a mixture at one temperature when its make-up stays fixed.

**Java:** `double Combustion.frozenGamma(Thermo[] thermo, double[] n, double t)`

**Inputs:** `thermo`, the species. `n`, the moles (0 or more, total above 0). `t`, the temperature in K, inside every species range.

**Result:** Gamma, with no unit.

**It fails when:** `n` or `t` is not valid, or `t` is outside a species range.

### frozenSoundSpeed

**In plain words:** Tells you how fast sound moves in a mixture whose make-up stays fixed.

**Java:** `double Combustion.frozenSoundSpeed(Thermo[] thermo, double[] n, double[] molarMass, double t)`

**Inputs:** `thermo`, the species. `n`, the moles. `molar_mass`, the mass of one mole of each species in kg/mol, above 0. `t`, the temperature in K.

**Result:** The speed of sound in m/s.

**It fails when:** `n`, `molar_mass` or `t` is not valid, or `t` is outside a species range.

### rocketFrozen

**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.

**Java:** `Rocket Combustion.rocketFrozen(Thermo[] thermo, double[] n, double[] molarMass, double tC, double pcPe)`

**Inputs:** `thermo`, the species. `n`, the moles in the chamber. `molar_mass` in kg/mol. `t_c`, the chamber temperature in K. `pc_pe`, the chamber pressure divided by the exit pressure, above 1.

**Result:** A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s).

**It fails when:** an input is not valid, a temperature is outside a species range, or an inner search fails.

### rocketShifting

**In plain words:** Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.

**Java:** `Rocket Combustion.rocketShifting(SpeciesSystem system, double[] molarMass, double hR, double pcRatio, double pcPe, Options options, double[] n)`

**Inputs:** `system`. `molar_mass` in kg/mol. `h_r`, the reactant enthalpy divided by R in mole kelvin. `pc_ratio`, the chamber pressure divided by the data pressure. `pc_pe`, the chamber pressure divided by the exit pressure, above 1. `options`. `n` and `work` as for `equilibrium_tp`.

**Result:** A rocket result, as for `rocket_frozen`. The exit moles are in `n`.

**It fails when:** an input is not valid, an equilibrium solve fails, or the throat search fails.

### reactionSR

**In plain words:** Tells you how much the disorder of the energy changes in a reaction.

**Java:** `double Combustion.reactionSR(Thermo[] thermo, double[] nu, double t)`

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K.

**Result:** The reaction entropy divided by R.

**It fails when:** `nu` or `t` is not valid, or `t` is outside a species range.

### reactionCpR

**In plain words:** Tells you how the heat of a reaction changes when the temperature rises.

**Java:** `double Combustion.reactionCpR(Thermo[] thermo, double[] nu, double t)`

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K.

**Result:** The reaction heat capacity divided by R.

**It fails when:** `nu` or `t` is not valid, or `t` is outside a species range.

### reactionLnKc

**In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

**Java:** `double Combustion.reactionLnKc(Thermo[] thermo, double[] nu, double t, double pRef)`

**Inputs:** `thermo`, the species. `nu`, the signed coefficients. `t`, the temperature in K. `p_ref`, the reference pressure in Pa, above 0.

**Result:** The natural logarithm of the concentration equilibrium constant.

**It fails when:** `nu`, `p_ref` or `t` is not valid, or `t` is outside a species range.

### arrheniusRate

**In plain words:** Tells you how fast a reaction goes at a given temperature.

**Java:** `double Combustion.arrheniusRate(double a, double b, double eaR, double t)`
`float Combustion.arrheniusRate(float a, float b, float eaR, float t)`

**Inputs:** `a`, the rate factor, above 0. `b`, the temperature exponent. `ea_r`, the activation energy divided by R in K. `t`, the temperature in K, above 0.

**Result:** The rate constant, in logarithmic form.

**It fails when:** an input is not valid or the result is not finite.

### reverseRateConstant

**In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

**Java:** `double Combustion.reverseRateConstant(double kf, double lnKc)`
`float Combustion.reverseRateConstant(float kf, float lnKc)`

**Inputs:** `kf`, the forward rate constant, 0 or more. `ln_kc`, the natural logarithm of the concentration equilibrium constant.

**Result:** The reverse rate constant.

**It fails when:** an input is not valid or the result is not finite.

### rateOfProgress

**In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

**Java:** `double Combustion.rateOfProgress(double kf, double kr, double[] conc, double[] nu)`
`float Combustion.rateOfProgress(float kf, float kr, float[] conc, float[] nu)`

**Inputs:** `kf` and `kr`, the forward and reverse rate constants. `conc`, the concentrations (0 or more). `nu`, the signed coefficients, one for each concentration.

**Result:** The net rate.

**It fails when:** an input is not valid, the lists differ in length, or the result is not finite.

### falloffRateLindemann

**In plain words:** Tells you the rate constant of a reaction whose speed depends on the pressure, by the Lindemann form.

**Java:** `double Combustion.falloffRateLindemann(double k0, double kinf, double m)`

**Inputs:** `k0`, the low-pressure rate constant. `kinf`, the high-pressure rate constant. `m`, the concentration of the collision partner.

**Result:** The rate constant at that pressure.

**It fails when:** an input is not valid.

### falloffRateTroe

**In plain words:** Tells you the rate constant of a pressure-dependent reaction, by the Troe form.

**Java:** `double Combustion.falloffRateTroe(double k0, double kinf, double m, double t, double a, double t3, double t1)` and the same with a last argument `double t2` for the fourth Troe term.

**Inputs:** `k0`, `kinf` and `m` as for the Lindemann form. `t`, the temperature in K. `a`, `t3`, `t1` and optional `t2`, the Troe numbers.

**Result:** The rate constant at that pressure and temperature.

**It fails when:** an input is not valid.

### falloffRateSri

**In plain words:** Tells you the rate constant of a pressure-dependent reaction, by the SRI form.

**Java:** `double Combustion.falloffRateSri(double k0, double kinf, double m, double t, double a, double b, double c, double d, double e)`

**Inputs:** `k0`, `kinf` and `m` as for the Lindemann form. `t`, the temperature in K. `a`, `b`, `c`, `d` and `e`, the SRI numbers.

**Result:** The rate constant at that pressure and temperature.

**It fails when:** an input is not valid.

## Functions without a Java method

These functions of the C header have no Java method, for the reason that is given:

- `rm_combustion_error_kind`: it turns a status code into a kind. The package turns each status code into an `ErrorKind` itself, and never gives a status code to the caller.
- `rm_combustion_error_kind_name`: it gives the text of a status code. Use `ErrorKind.name()` or the message of the exception.

`rm_combustion_version` is `Combustion.version()`. The `work` arguments of the equilibrium and rocket functions and the length arguments are not in the Java methods: the package makes them.

## Release notes

Newest first. Only the changes that a Java user can see are here.

- Unreleased: the Java package is in the repository. It is not on Maven Central yet. Build it from a checkout.
- The first Java version has a method for each function of the C library, a record for each struct result, and `CombustionException` with `ErrorKind`.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-combustion/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-combustion/issues). The source of this package is at [github.com/ricemath/ricemath-combustion/tree/main/java](https://github.com/ricemath/ricemath-combustion/tree/main/java).

## Reflected shock and finite-area chamber

### reflected_shock

**In plain words:** Find the shock that returns from a closed wall. The gas starts and ends at rest at the wall.

```java
var r = Combustion.reflectedShock(1.4, 1.0);
// r.mach() = r.pRatio() = r.rhoRatio() = r.tRatio() = 1.0
```

Give dimensionless finite `gamma > 1` and incident `mach >= 1`. The result holds
reflected Mach relative to region 2 and pressure, density and temperature ratios
of region 3 to region 2. Invalid inputs name `gamma` first, then `mach`.
The single precision form uses `float` arguments.

### rocket_finite_area

**In plain words:** Find the gas states and nozzle performance when the combustion chamber has a finite area.

```java
var r = Combustion.rocketFiniteArea(system, mass, 10500, 10, 10, 2, ni, nc, ne);
```

Give a species system, masses in kg/mol, enthalpy divided by R in mol K,
positive injector/reference pressure, injector/exit pressure above one, and
combustor/throat area at least one. Each composition buffer has one slot per species.
Java provides the work buffer.
The result holds injector and combustor states (K, static/reference pressure, m/s, mol),
fictitious stagnation/reference pressure, and a Rocket record. The three buffers hold
the station compositions. Nozzle `t_chamber`, `pt_pc` and `cstar` use fictitious
stagnation conditions. The exit must be below throat pressure.

For a single species with constant cp/R of 3.5, a temperature range of 100 to 6000 K,
formula and element total of one, and mass 0.028 kg/mol, this call gives
`injector.t = 3000 K`, `injector.velocity = 0 m/s`, and each composition is one mole.
The reference replay tests check this example in both precisions.

Invalid masses, scalar inputs, options or buffer lengths give input errors. Species
range errors, no-solution errors and iteration-limit errors propagate.
This form uses default tolerance and 200 iterations.

### rocket_finite_area_with_options

**In plain words:** Find the finite-area chamber and nozzle result with your chosen solve limits.

```java
var r = Combustion.rocketFiniteAreaWithOptions(system, mass, 10500, 10, 10, 2, options, ni, nc, ne);
```

Give a species system, masses in kg/mol, enthalpy divided by R in mol K,
positive injector/reference pressure, injector/exit pressure above one, and
combustor/throat area at least one. Each composition buffer has one slot per species.
Java provides the work buffer.
The result holds injector and combustor states (K, static/reference pressure, m/s, mol),
fictitious stagnation/reference pressure, and a Rocket record. The three buffers hold
the station compositions. Nozzle `t_chamber`, `pt_pc` and `cstar` use fictitious
stagnation conditions. The exit must be below throat pressure.

For a single species with constant cp/R of 3.5, a temperature range of 100 to 6000 K,
formula and element total of one, and mass 0.028 kg/mol, this call gives
`injector.t = 3000 K`, `injector.velocity = 0 m/s`, and each composition is one mole.
The reference replay tests check this example in both precisions.

Invalid masses, scalar inputs, options or buffer lengths give input errors. Species
range errors, no-solution errors and iteration-limit errors propagate.
This form takes tolerance and maximum iterations in `options`.

## Extended equilibrium

Each plain call below returns the shown value. `EquilibriumReplayTest` checks
these examples and the four reference tables in `tests/data/` through the C library.
All methods also have a float overload; work counts use the `F32` method suffix.

For the gas examples, `system` has one synthetic species with cp/R = 3.5,
h/(R T) = 3.5 and s/R = 3.5 ln(T), one atom per species and one mole of atoms.
Use `double[] n = {0};` and `var options = new Options(Math.sqrt(Math.ulp(1.0)), 200);`.

| Plain call | Result |
|---|---|
| `Combustion.equilibriumNewtonWorkLen(1, 1)` | 14 float values |
| `Combustion.equilibriumDerivativesWorkLen(1, 1)` | 14 float values |
| `Combustion.equilibriumCondensedWorkLen(2, 3)` | 68 float values |
| `Combustion.equilibriumIonsWorkLen(1, 3)` | 54 float values |
| `Combustion.equilibriumNewtonTp(system, 1500, 1, options, n)` | t = 1500 K; total = 1 mol |
| `Combustion.equilibriumNewtonHp(system, 5250, 1, 1000, options, n)` | t = 1500 K |
| `Combustion.equilibriumNewtonSp(system, 3.5 * Math.log(1500), 1, 1000, options, n)` | t = 1500 K |
| `Combustion.equilibriumDerivatives(system, 1500, 1, options, n)` | cp/R = 3.5 mol; cv/R = 2.5 mol; gamma_s = 1.4 |
| `Combustion.equilibriumSoundSpeed(system, 1500, 1, new double[] {.028}, options, n)` | 789.6738 m/s |
| `Combustion.equilibriumCondensedTp(phases, 2, 1000, 1, options, amounts)` | amounts[2] = 1.418023 mol |
| `Combustion.equilibriumIonsTp(ions, new double[] {0, 1, -1}, 2, 1000, 1, options, amounts)` | amounts[1] = 1.037191 mol |

The phase example has X(g), Y(g), X(s) with constant g/(R T) values 0, 0, -1,
formula `{1, 0, 1, 0, 1, 0}` and totals `{2, 1}`. The ion example has X, X+, e-
with constant g/(R T) values 0, 1, 0, formula `{1, 1, 0}` and total `{2}`.
Both examples use zero cp/R and h/(R T), s/R = -g/(R T), and three output amounts.

Inputs use K for temperature, a positive reference-pressure ratio, mol for atom
totals, mol K for enthalpy/R and mol for entropy/R. HP and SP take a starting
temperature in K. Molar masses are in kg/mol. Gas species come before pure phases;
charges are integers and the electron index starts at zero. Solvers write `n`.
Derivatives return an `EquilibriumDerivatives` record with `equilibrium`, `cpR`,
`cvR`, `dlnvDlnt`, `dlnvDlnp`, `gamma` and `gammaS`.

After the plain call, adjust `options` to change tolerance or iteration limit.
Invalid inputs, temperatures outside species ranges, singular constraints and
nonconvergence raise `CombustionException`. Callback exceptions return to Java
after the C call. Workspace is automatic and does not cross the Java API.

## Numbers with an uncertainty

More in the [guide](https://github.com/ricemath/ricemath-combustion/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Plain calls do not change: same signatures, same result types, same result bits. This section is
only for callers who want a standard deviation with each number.

A plain call and an uncertain call, side by side:

```java
double k = Combustion.arrheniusRate(1.0e10, 0.5, 8000.0, 1000.0);

Uncertain u = Combustion.arrheniusRate(
        new Measured(1.0e10, 1.0e9), Measured.exact(0.5), new Measured(8000.0, 50.0), new Measured(1000.0, 5.0));
double value = u.value();      // the same bits as k
double stdDev = u.stdDev();    // same unit as the value
double[] gradient = u.gradient(); // partial derivatives, in the order of the arguments
```

Each input is one `Measured(value, stdDev)`, in the order of the plain function; `Measured.exact(x)` is
an exact input (std_dev 0). The method `arrheniusRatePropagate(double[] value, double[] stdDev, double[][] corr)`
(one `...Propagate` method for each function) takes arrays and a correlation matrix (null is the identity).
A function with several outputs (`cjDetonation`, `reflectedShock`, `normalShock`) returns a record of
`Uncertain` values; `Uncertain.warnings()` is empty or lists each near_limit warning, which names the input
that is within 2 standard deviations of its limit (it is not a failure; `toString` shows it and the library writes one
`System.Logger` WARNING). An output that is unavailable has `isAvailable()` false; reading it throws
`CombustionException` (kind `UNAVAILABLE`) with the reason. A std_dev that is negative, infinite or NaN throws
kind `BAD_STD_DEV`; a wrong correlation matrix throws `BAD_CORRELATION`. The overloads take `double` numbers
only; the `float` plain methods are unchanged.

## Technical notes

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
