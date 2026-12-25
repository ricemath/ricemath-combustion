# combustion, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#vb)

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle. Engineers who design engines, burners and rockets use it. Students and researchers use it too. For example, you can ask: "If I burn hydrogen in oxygen at a set pressure, how hot is the flame, and how much water is in it?" You give the library the data of each gas. The library does the sums and gives you the answer.

This page is for the Go package `ricemath.com/combustion`. You give the package the data of each species. The package holds no species data.

## Install

Install the Go module v0.1.2 with `go get ricemath.com/combustion@v0.1.2`.

To build it from a checkout of the repository instead:

```sh
git clone https://github.com/ricemath/ricemath-combustion
cd ricemath-combustion/go
go test ./...
```

To use the package in your own module, point your `go.mod` at the checkout:

```sh
go mod edit -require=ricemath.com/combustion@v0.1.2
go mod edit -replace=ricemath.com/combustion=/path/to/ricemath-combustion/go
```

- Go version: 1.24 or newer (the `go` line of `go/go.mod`).
- The package uses the standard library only. It needs no cgo and no other module.
- Platforms: any platform that Go supports. The checks build it for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x.

Import line:

```go
import combustion "ricemath.com/combustion"
```

## Quick start

This program solves two linear equations and prints the answer.

```go
package main

import (
	"fmt"

	combustion "ricemath.com/combustion"
)

func main() {
	a := []float64{2, 1, 1, 3}
	rhs := []float64{5, 10}
	if err := combustion.SolveDense(2, a, rhs); err != nil {
		panic(err)
	}
	fmt.Printf("x = %.6g %.6g\n", rhs[0], rhs[1])
}
```

Output:

```text
x = 1 3
```

This program shows an error. The matrix has two equal rows in proportion, so the system is singular (it has no single answer).

```go
package main

import (
	"errors"
	"fmt"

	combustion "ricemath.com/combustion"
)

func main() {
	err := combustion.SolveDense(2, []float64{1, 2, 2, 4}, []float64{1, 2})
	var singular *combustion.SingularError
	fmt.Println(errors.Is(err, combustion.ErrSingular), errors.As(err, &singular))
	fmt.Println(err)
}
```

Output:

```text
true true
the linear system is singular
```

## Functions

Each function takes `float32` or `float64` through the type set `Float`. Pressures are ratios with no unit. The examples use two made-up species with a constant heat capacity. They are not data of real gases. The calls print numbers with `%.6g`, so the output is short.

- [`NewNasa7`](#newnasa7)
- [`NewNasa9`](#newnasa9)
- [`NewSystem`](#newsystem)
- [`MixtureCpR`](#mixturecpr)
- [`MixtureHR`](#mixturehr)
- [`MixtureSR`](#mixturesr)
- [`TemperatureFromEnthalpy`](#temperaturefromenthalpy)
- [`TemperatureFromEntropy`](#temperaturefromentropy)
- [`ElementTotals`](#elementtotals)
- [`StoichiometricRatio`](#stoichiometricratio)
- [`EquivalenceRatio`](#equivalenceratio)
- [`ReactionHR`](#reactionhr)
- [`ReactionLnKp`](#reactionlnkp)
- [`MixtureUR`](#mixtureur)
- [`FlameTemperatureHp`](#flametemperaturehp)
- [`FlameTemperatureUv`](#flametemperatureuv)
- [`ExplosionPressureRatio`](#explosionpressureratio)
- [`FlameTemperatureHpLoss`](#flametemperaturehploss)
- [`PreheatTemperatureHp`](#preheattemperaturehp)
- [`CjDetonation`](#cjdetonation)
- [`EquilibriumWorkLen`](#equilibriumworklen)
- [`EquilibriumTp`](#equilibriumtp)
- [`EquilibriumHp`](#equilibriumhp)
- [`EquilibriumSp`](#equilibriumsp)
- [`SolveDense`](#solvedense)
- [`CharacteristicVelocity`](#characteristicvelocity)
- [`ThrustCoefficient`](#thrustcoefficient)
- [`ExhaustVelocity`](#exhaustvelocity)
- [`AreaRatioFromMach`](#arearatiofrommach)
- [`PressureRatioFromMach`](#pressureratiofrommach)
- [`MachFromAreaRatio`](#machfromarearatio)
- [`NormalShock`](#normalshock)
- [`MachFromShockPressureRatio`](#machfromshockpressureratio)
- [`FrozenGamma`](#frozengamma)
- [`FrozenSoundSpeed`](#frozensoundspeed)
- [`RocketFrozen`](#rocketfrozen)
- [`RocketShifting`](#rocketshifting)
- [`ReflectedShock`](#reflectedshock)
- [`RocketFiniteArea`](#rocketfinitearea)
- [`RocketFiniteAreaWithOptions`](#rocketfiniteareawithoptions)
- [`ReactionSR`](#reactionsr)
- [`ReactionCpR`](#reactioncpr)
- [`ReactionLnKc`](#reactionlnkc)
- [`ArrheniusRate`](#arrheniusrate)
- [`ReverseRateConstant`](#reverserateconstant)
- [`RateOfProgress`](#rateofprogress)
- [`FalloffRateLindemann`](#falloffratelindemann)
- [`FalloffRateTroe`](#falloffratetroe)
- [`FalloffRateSri`](#falloffratesri)
- [`DefaultOptions`](#defaultoptions)

### `NewNasa7`

- **In plain words:** Builds the heat data of one species from the 7-term NASA numbers. You need it before you can use any mixture function with that species. The library holds no species data. You supply the numbers.

- **Call:** `NewNasa7(tLow, tMid, tHigh, low, high)` returns `(Nasa7[T], error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `tLow` | `T` | K | The lowest temperature. | Above 0. |
  | `tMid` | `T` | K | The middle temperature. | Above `tLow`. |
  | `tHigh` | `T` | K | The highest temperature. | Above `tMid`. |
  | `low` | `[7]T` | none | The 7 numbers for the low interval. | Finite. |
  | `high` | `[7]T` | none | The 7 numbers for the high interval. | Finite. |

- **Result:** A species object that you can use in all mixture, reaction, flame and equilibrium functions. The Go type is `(Nasa7[T], error)`.
- **Errors:** The error is not `nil` when a temperature is not finite or not in rising order, or a number is not finite. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
sp, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
lo, hi := sp.TRange()
cp, err := sp.CpR(500)
if err != nil {
	panic(err)
}
fmt.Println(err, lo, hi, cp)
```

Output:

```text
<nil> 200 3000 3.5
```

- **Method:** It stores the numbers for two temperature intervals; it does not check that the two intervals join smoothly.

### `NewNasa9`

- **In plain words:** Builds the heat data of one species from the 9-term NASA numbers. Use it when your data has 9 numbers for each temperature interval and not 7.

- **Call:** `NewNasa9(bounds, coefficients)` returns `(Nasa9[T], error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `bounds` | `[]T` | K | The rising temperature bounds. | Above 0, rising. |
  | `coefficients` | `[][9]T` | none | 9 numbers for each interval. | 1 to 3 intervals; finite. |

- **Result:** A species object with the same use as the one from `Nasa7::new`. The Go type is `(Nasa9[T], error)`.
- **Errors:** The error is not `nil` when a bound is not finite, not above 0 or not rising, the number of intervals is not 1 to 3, or a number is not finite. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
sp, err := combustion.NewNasa9([]float64{200, 3000}, [][9]float64{{0, 0, 3.5, 0, 0, 0, 0, -1000, 5}})
if err != nil {
	panic(err)
}
lo, hi := sp.TRange()
cp, err := sp.CpR(500)
if err != nil {
	panic(err)
}
fmt.Println(err, lo, hi, cp)
```

Output:

```text
<nil> 200 3000 3.5
```

- **Method:** It stores the intervals and picks the interval of the temperature when you ask for a value.

### `NewSystem`

- **In plain words:** Groups the species, their atoms and the total amount of each atom. You need it for the equilibrium and rocket functions.

- **Call:** `NewSystem(thermo, formula, b)` returns `(System[T], error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `formula` | `[]T` | atoms | The number of atoms of each element in each species, row by row for each element. | Finite, 0 or more. |
  | `b` | `[]T` | mol | The total moles of each element. | Finite, 0 or more; the sum is above 0. |

- **Result:** A system object that the equilibrium functions read. The Go type is `(System[T], error)`.
- **Errors:** The error is not `nil` when a list is empty, a size does not match, or a number is not valid. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
sys, err := combustion.NewSystem(thermo, []float64{1, 2}, []float64{3})
fmt.Println(err, sys.Elements(), sys.Species())
```

Output:

```text
<nil> 1 2
```

- **Method:** It checks the sizes and the numbers and then keeps views of your lists.

### `MixtureCpR`

- **In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

- **Call:** `MixtureCpR(thermo, n, t)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | `[]T` | mol | The moles of each species. | 0 or more; the total is above 0; same length as `thermo`. |
  | `t` | `T` | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The heat capacity divided by R, in the unit of `n` (moles). The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when `n` has the wrong length or a bad number, `t` is not valid, or `t` is outside the range of a species. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
v, err := combustion.MixtureCpR(thermo, []float64{1, 2}, 500)
fmt.Println(v, err)
```

Output:

```text
12.5 <nil>
```

- **Method:** It adds the heat capacity of each species, weighted by its moles.

### `MixtureHR`

- **In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

- **Call:** `MixtureHR(thermo, n, t)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | `[]T` | mol | The moles of each species. | 0 or more; the total is above 0; same length as `thermo`. |
  | `t` | `T` | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The enthalpy divided by R, in mole kelvin. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when `n` is not valid, `t` is not valid, or `t` is outside a species range. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
v, err := combustion.MixtureHR(thermo, []float64{1, 2}, 500)
fmt.Println(v, err)
```

Output:

```text
-750 <nil>
```

- **Method:** It adds the enthalpy of each species, weighted by its moles.

### `MixtureSR`

- **In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

- **Call:** `MixtureSR(thermo, n, t, pRatio)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | `[]T` | mol | The moles of each species. | 0 or more; the total is above 0; same length as `thermo`. |
  | `t` | `T` | K | The temperature. | Finite and above 0; inside the range of each species. |
  | `pRatio` | `T` | none | The pressure divided by the pressure of the species data. | Finite and above 0. |

- **Result:** The entropy divided by R, with the term for the mixing of the species. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when `n`, `t` or `pRatio` is not valid, or `t` is outside a species range. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
v, err := combustion.MixtureSR(thermo, []float64{1, 2}, 500, 1)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
96.5921 <nil>
```

- **Method:** It adds the entropy of each species, the mixing term and the pressure term.

### `TemperatureFromEnthalpy`

- **In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

- **Call:** `TemperatureFromEnthalpy(thermo, n, hR)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | `[]T` | mol | The moles of each species. | 0 or more; the total is above 0; same length as `thermo`. |
  | `hR` | `T` | mol K | The enthalpy divided by R. | Finite. |

- **Result:** The temperature in K. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when `n` or `hR` is not valid, the species ranges do not overlap, `hR` is outside the range, or the search does not finish in 200 steps. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
v, err := combustion.TemperatureFromEnthalpy(thermo, []float64{1, 2}, 6000)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
1040 <nil>
```

- **Method:** It searches the temperature range with a bracketing root search.

### `TemperatureFromEntropy`

- **In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

- **Call:** `TemperatureFromEntropy(thermo, n, sR, pRatio)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | `[]T` | mol | The moles of each species. | 0 or more; the total is above 0; same length as `thermo`. |
  | `sR` | `T` | mol | The entropy divided by R. | Finite. |
  | `pRatio` | `T` | none | The pressure divided by the pressure of the species data. | Finite and above 0. |

- **Result:** The temperature in K. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when an input is not valid, the species ranges do not overlap, `sR` is outside the range, or the search does not finish in 200 steps. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
v, err := combustion.TemperatureFromEntropy(thermo, []float64{1, 2}, 100, 1)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
656.706 <nil>
```

- **Method:** It searches the temperature range with a bracketing root search.

### `ElementTotals`

- **In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

- **Call:** `ElementTotals(formula, n, b)` returns `error`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `formula` | `[]T` | atoms | The number of atoms of each element in each species, row by row for each element. | Finite, 0 or more. |
  | `n` | `[]T` | mol | The moles of each species. | Same length as the species. |
  | `b` | `[]T` | mol | The element totals. The function writes them. | One for each element. |

- **Result:** The moles of atoms of each element, written into `b`. The Go type is `error`.
- **Errors:** The error is not `nil` when `b` is empty, `n` has a bad number or the wrong size for `formula`, or a formula number is not finite. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
totals := make([]float64, 1)
err := combustion.ElementTotals([]float64{1, 2}, []float64{1, 1}, totals)
fmt.Println(totals, err)
```

Output:

```text
[3] <nil>
```

- **Method:** It multiplies the formula matrix by the moles.

### `StoichiometricRatio`

- **In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

- **Call:** `StoichiometricRatio(valence, fuel, oxidizer)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `valence` | `[]T` | none | The valence of each element. | One value for each element. |
  | `fuel` | `[]T` | mol | The moles of each element in the fuel. | Same length as `valence`. |
  | `oxidizer` | `[]T` | mol | The moles of each element in the oxidizer. | Same length as `valence`. |

- **Result:** The units of oxidizer for each unit of fuel. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when the lists differ in length, a number is not finite, or the fuel and oxidizer sums have the wrong sign. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
v, err := combustion.StoichiometricRatio([]float64{4, -2}, []float64{1, 0}, []float64{0, 1})
fmt.Println(v, err)
```

Output:

```text
2 <nil>
```

- **Method:** It divides the valence sum of the fuel by the valence sum of the oxidizer.

### `EquivalenceRatio`

- **In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

- **Call:** `EquivalenceRatio(valence, fuel, oxidizer, ratio)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `valence` | `[]T` | none | The valence of each element. | One value for each element. |
  | `fuel` | `[]T` | mol | The moles of each element in the fuel. | Same length as `valence`. |
  | `oxidizer` | `[]T` | mol | The moles of each element in the oxidizer. | Same length as `valence`. |
  | `ratio` | `T` | none | The fuel to oxidizer ratio. | Above 0. |

- **Result:** The equivalence ratio, with no unit. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when the lists differ in length, a number is not finite, the fuel and oxidizer sums have the wrong sign, or `ratio` is not above 0. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
v, err := combustion.EquivalenceRatio([]float64{4, -2}, []float64{1, 0}, []float64{0, 1}, 4)
fmt.Println(v, err)
```

Output:

```text
0.5 <nil>
```

- **Method:** It divides the stoichiometric ratio by your ratio.

### `ReactionHR`

- **In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

- **Call:** `ReactionHR(thermo, nu, t)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `nu` | `[]T` | none | The signed coefficient of each species (products above 0, reactants below 0). | Same length as `thermo`. |
  | `t` | `T` | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The reaction enthalpy divided by R, in K. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
v, err := combustion.ReactionHR(thermo, []float64{-1, 1}, 500)
fmt.Println(v, err)
```

Output:

```text
-1500 <nil>
```

- **Method:** It adds the enthalpy of each species, weighted by its coefficient.

### `ReactionLnKp`

- **In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

- **Call:** `ReactionLnKp(thermo, nu, t)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `nu` | `[]T` | none | The signed coefficient of each species (products above 0, reactants below 0). | Same length as `thermo`. |
  | `t` | `T` | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The natural logarithm of the equilibrium constant, with no unit. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
v, err := combustion.ReactionLnKp(thermo, []float64{-1, 1}, 500)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
10.2146 <nil>
```

- **Method:** It adds the free energy of each species, weighted by its coefficient, and changes the sign.

### `MixtureUR`

- **In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

- **Call:** `MixtureUR(thermo, n, t)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | `[]T` | mol | The moles of each species. | 0 or more; the total is above 0; same length as `thermo`. |
  | `t` | `T` | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The internal energy divided by R, in mole kelvin. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when `n` or `t` is not valid, or `t` is outside a species range. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
v, err := combustion.MixtureUR(thermo, []float64{1, 2}, 500)
fmt.Println(v, err)
```

Output:

```text
-2250 <nil>
```

- **Method:** It takes the enthalpy and subtracts the moles times the temperature.

### `FlameTemperatureHp`

- **In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

- **Call:** `FlameTemperatureHp(thermo, reactants, tReactants, products)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `reactants` | `[]T` | mol | The moles of each species in the reactants. | Same length as `thermo`. |
  | `tReactants` | `T` | K | The reactant temperature. | Above 0; inside the species range. |
  | `products` | `[]T` | mol | The moles of each species in the products. | Same length as `thermo`. |

- **Result:** The flame temperature in K. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when an input is not valid, the species ranges do not overlap, the heat target is not reached in the range, or the search does not finish. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
v, err := combustion.FlameTemperatureHp(thermo, []float64{1, 0}, 300, []float64{0, 1})
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
677.778 <nil>
```

- **Method:** It finds the temperature at which the products hold the heat energy of the reactants.

### `FlameTemperatureUv`

- **In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

- **Call:** `FlameTemperatureUv(thermo, reactants, tReactants, products)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `reactants` | `[]T` | mol | The moles of each species in the reactants. | Same length as `thermo`. |
  | `tReactants` | `T` | K | The reactant temperature. | Above 0; inside the species range. |
  | `products` | `[]T` | mol | The moles of each species in the products. | Same length as `thermo`. |

- **Result:** The flame temperature in K. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when an input is not valid, the species ranges do not overlap, the energy target is not reached in the range, or the search does not finish. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
v, err := combustion.FlameTemperatureUv(thermo, []float64{1, 0}, 300, []float64{0, 1})
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
785.714 <nil>
```

- **Method:** It finds the temperature at which the products hold the internal energy of the reactants.

### `ExplosionPressureRatio`

- **In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

- **Call:** `ExplosionPressureRatio(reactants, tReactants, products, tProducts)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `reactants` | `[]T` | mol | The moles of the reactants. | 0 or more. |
  | `tReactants` | `T` | K | The reactant temperature. | Above 0; inside the species range. |
  | `products` | `[]T` | mol | The moles of the products. | 0 or more. |
  | `tProducts` | `T` | K | The product temperature. | Above 0. |

- **Result:** The final pressure divided by the start pressure, with no unit. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when a list or a temperature is not valid, or the lists differ in length. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
v, err := combustion.ExplosionPressureRatio([]float64{1, 0}, 300.0, []float64{0, 1}, 900)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
3 <nil>
```

- **Method:** It uses the ideal gas law for the total moles and the temperatures.

### `FlameTemperatureHpLoss`

- **In plain words:** Tells you how hot a flame gets at constant pressure when some heat leaves the flame.

- **Call:** `FlameTemperatureHpLoss(thermo, reactants, tReactants, products, heatLossR)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `reactants` | `[]T` | mol | The moles of each species in the reactants. | Same length as `thermo`. |
  | `tReactants` | `T` | K | The reactant temperature. | Above 0; inside the species range. |
  | `products` | `[]T` | mol | The moles of each species in the products. | Same length as `thermo`. |
  | `heatLossR` | `T` | mol K | The heat lost, divided by R. | Finite. |

- **Result:** The flame temperature in K. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
v, err := combustion.FlameTemperatureHpLoss(thermo, []float64{1, 0}, 300, []float64{0, 1}, 100)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
655.556 <nil>
```

- **Method:** It finds the temperature at which the products hold the heat of the reactants minus the loss.

### `PreheatTemperatureHp`

- **In plain words:** Tells you how warm you must heat the reactants to reach a flame temperature that you want.

- **Call:** `PreheatTemperatureHp(thermo, reactants, products, tFlame)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `reactants` | `[]T` | mol | The moles of the reactants. | Same length as `thermo`. |
  | `products` | `[]T` | mol | The moles of each species in the products. | Same length as `thermo`. |
  | `tFlame` | `T` | K | The flame temperature. | Above 0; inside the species range. |

- **Result:** The start temperature of the reactants in K. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
v, err := combustion.PreheatTemperatureHp(thermo, []float64{1, 0}, []float64{0, 1}, 700)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
328.571 <nil>
```

- **Method:** It computes the heat of the products and searches for the reactant temperature with that heat.

### `CjDetonation`

- **In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

- **Call:** `CjDetonation(gamma, qRt)` returns `([4]T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | none | The heat capacity ratio. | Finite and above 1. |
  | `qRt` | `T` | none | The heat released divided by R and the start temperature. | Finite and above 0. |

- **Result:** Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave. `[4]T`: Mach number, pressure ratio, density ratio, temperature ratio. All have no unit. The Go type is `([4]T, error)`.
- **Errors:** The error is not `nil` when `gamma` or `qRt` is not valid, or the result is not finite. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
d, err := combustion.CjDetonation(1.4, 10)
fmt.Printf("%.6g %.6g %.6g %.6g %v\n", d[0], d[1], d[2], d[3], err)
```

Output:

```text
3.95606 9.54606 1.63946 5.82268 <nil>
```

- **Method:** It uses the closed-form Chapman-Jouguet relations for a gas with one constant gamma.

### `EquilibriumWorkLen`

- **In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

- **Call:** `EquilibriumWorkLen(elements, species)` returns `int`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `elements` | `int` | none | The number of elements. | 0 or more. |
  | `species` | `int` | none | The number of species. | 0 or more. |

- **Result:** The length that the `work` list must have. The Go type is `int`.
- **Errors:** None. The function returns no error.
- **Example:**

```go
fmt.Println(combustion.EquilibriumWorkLen(1, 2))
```

Output:

```text
10
```

- **Method:** It computes the size of the matrix and the vectors that the solver uses.

### `EquilibriumTp`

- **In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

- **Call:** `EquilibriumTp(system, t, pRatio, options, n, work)` returns `(Equilibrium[T], error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `system` | `System[T]` | none | The species and elements, made by `NewSystem`. | Valid `System`. |
  | `t` | `T` | K | The temperature. | Finite and above 0. |
  | `pRatio` | `T` | none | The pressure divided by the pressure of the species data. | Finite and above 0. |
  | `options` | `Options[T]` | none | The solver settings. | `Tol` between 0 and 1; `MaxIter` at least 1. |
  | `n` | `[]T` | mol | The start moles of each species. The function writes the result. | Same length as the species. |
  | `work` | `[]T` | none | A work slice that the function uses. | Length `EquilibriumWorkLen(elements, species)`. |

- **Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`. `Equilibrium[T]` with fields `T` (K), `NTotal` (mol) and `Iterations` (a count). The Go type is `(Equilibrium[T], error)`.
- **Errors:** The error is not `nil` when an input or a list size is not valid, the temperature ranges do not overlap, the iteration does not settle in the limit, or the matrix cannot be solved. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
sys, err := combustion.NewSystem(thermo, []float64{1, 2}, []float64{3})
if err != nil {
	panic(err)
}
n := []float64{1, 1}
work := make([]float64, combustion.EquilibriumWorkLen(1, 2))
opt := combustion.DefaultOptions[float64]()
eq, err := combustion.EquilibriumTp(sys, 2000, 1, opt, n, work)
fmt.Printf("%.6g %.6g %v\n", eq.T, eq.NTotal, err)
```

Output:

```text
2000 3 <nil>
```

- **Method:** It minimizes the free energy of the gas with Newton steps, and keeps the atom totals fixed.

### `EquilibriumHp`

- **In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

- **Call:** `EquilibriumHp(system, hR, pRatio, options, n, work)` returns `(Equilibrium[T], error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `system` | `System[T]` | none | The species and elements, made by `NewSystem`. | Valid `System`. |
  | `hR` | `T` | mol K | The enthalpy divided by R. | Finite. |
  | `pRatio` | `T` | none | The pressure divided by the pressure of the species data. | Finite and above 0. |
  | `options` | `Options[T]` | none | The solver settings. | `Tol` between 0 and 1; `MaxIter` at least 1. |
  | `n` | `[]T` | mol | The start moles of each species. The function writes the result. | Same length as the species. |
  | `work` | `[]T` | none | A work slice that the function uses. | Length `EquilibriumWorkLen(elements, species)`. |

- **Result:** The temperature, the total moles and the iterations. The moles are in `n`. `Equilibrium[T]` with fields `T` (K), `NTotal` (mol) and `Iterations` (a count). The Go type is `(Equilibrium[T], error)`.
- **Errors:** The error is not `nil` when an input is not valid, `hR` is outside the range of the data, or the inner solve fails. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
sys, err := combustion.NewSystem(thermo, []float64{1, 2}, []float64{3})
if err != nil {
	panic(err)
}
n := []float64{1, 1}
work := make([]float64, combustion.EquilibriumWorkLen(1, 2))
opt := combustion.DefaultOptions[float64]()
eq, err := combustion.EquilibriumHp(sys, 6000, 1, opt, n, work)
fmt.Printf("%.6g %.6g %v\n", eq.T, eq.NTotal, err)
```

Output:

```text
857.143 3 <nil>
```

- **Method:** It searches the temperature at which the equilibrium mixture holds the given enthalpy.

### `EquilibriumSp`

- **In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

- **Call:** `EquilibriumSp(system, sR, pRatio, options, n, work)` returns `(Equilibrium[T], error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `system` | `System[T]` | none | The species and elements, made by `NewSystem`. | Valid `System`. |
  | `sR` | `T` | mol | The entropy divided by R. | Finite. |
  | `pRatio` | `T` | none | The pressure divided by the pressure of the species data. | Finite and above 0. |
  | `options` | `Options[T]` | none | The solver settings. | `Tol` between 0 and 1; `MaxIter` at least 1. |
  | `n` | `[]T` | mol | The start moles of each species. The function writes the result. | Same length as the species. |
  | `work` | `[]T` | none | A work slice that the function uses. | Length `EquilibriumWorkLen(elements, species)`. |

- **Result:** The temperature, the total moles and the iterations. The moles are in `n`. `Equilibrium[T]` with fields `T` (K), `NTotal` (mol) and `Iterations` (a count). The Go type is `(Equilibrium[T], error)`.
- **Errors:** The error is not `nil` when an input is not valid, `sR` is outside the range of the data, or the inner solve fails. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
sys, err := combustion.NewSystem(thermo, []float64{1, 2}, []float64{3})
if err != nil {
	panic(err)
}
n := []float64{1, 1}
work := make([]float64, combustion.EquilibriumWorkLen(1, 2))
opt := combustion.DefaultOptions[float64]()
eq, err := combustion.EquilibriumSp(sys, 90, 1, opt, n, work)
fmt.Printf("%.6g %.6g %v\n", eq.T, eq.NTotal, err)
```

Output:

```text
1265.04 3 <nil>
```

- **Method:** It searches the temperature at which the equilibrium mixture has the given entropy.

### `SolveDense`

- **In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

- **Call:** `SolveDense(n, a, b)` returns `error`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | none | The size of the system. | 1 or more. |
  | `a` | `[]T` | none | The matrix, row by row. The function changes it. | `n*n` finite numbers. |
  | `b` | `[]T` | none | The right side. It holds the answer after the call. | `n` finite numbers. |

- **Result:** Nothing. The answer replaces `b`. The Go type is `error`.
- **Errors:** The error is not `nil` when a size is wrong, a number is not finite, or the matrix is singular (has no single answer). The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a := []float64{2, 1, 1, 3}
rhs := []float64{5, 10}
err := combustion.SolveDense(2, a, rhs)
fmt.Printf("%.6g %.6g %v\n", rhs[0], rhs[1], err)
```

Output:

```text
1 3 <nil>
```

- **Method:** Gaussian elimination with partial pivoting.

### `CharacteristicVelocity`

- **In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

- **Call:** `CharacteristicVelocity(gamma, rSpecific, tc)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | none | The heat capacity ratio. | Finite and above 1. |
  | `rSpecific` | `T` | J/(kg K) | The specific gas constant. | Above 0. |
  | `tc` | `T` | K | The chamber temperature. | Above 0. |

- **Result:** The characteristic velocity in m/s. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when an input is not finite or not in its range. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
v, err := combustion.CharacteristicVelocity(1.4, 300.0, 3000)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
1385.48 <nil>
```

- **Method:** It uses the closed-form relation for a gas with constant gamma.

### `ThrustCoefficient`

- **In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

- **Call:** `ThrustCoefficient(gamma, pePc, ambientPc, areaRatio)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | none | The heat capacity ratio. | Finite and above 1. |
  | `pePc` | `T` | none | The exit pressure divided by the chamber pressure. | Above 0 and below 1. |
  | `ambientPc` | `T` | none | The ambient pressure divided by the chamber pressure. | 0 or more. |
  | `areaRatio` | `T` | none | The exit area divided by the throat area. | 1 or more. |

- **Result:** The thrust coefficient, with no unit. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when an input is not finite or not in its range. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
v, err := combustion.ThrustCoefficient(1.4, 0.02, 0.01, 8)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
1.56617 <nil>
```

- **Method:** It uses the closed-form relation, with a term for the outside pressure.

### `ExhaustVelocity`

- **In plain words:** Tells you how fast the gas leaves the nozzle.

- **Call:** `ExhaustVelocity(gamma, rSpecific, tc, pePc)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | none | The heat capacity ratio. | Finite and above 1. |
  | `rSpecific` | `T` | J/(kg K) | The specific gas constant. | Above 0. |
  | `tc` | `T` | K | The chamber temperature. | Above 0. |
  | `pePc` | `T` | none | The exit pressure divided by the chamber pressure. | Above 0 and below 1. |

- **Result:** The exit speed in m/s. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when an input is not finite or not in its range. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
v, err := combustion.ExhaustVelocity(1.4, 300.0, 3000, 0.02)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
2059.06 <nil>
```

- **Method:** It uses the closed-form relation for an ideal, smooth expansion.

### `AreaRatioFromMach`

- **In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

- **Call:** `AreaRatioFromMach(gamma, mach)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | none | The heat capacity ratio. | Finite and above 1. |
  | `mach` | `T` | none | The Mach number. | Above 0. |

- **Result:** The local area divided by the throat area. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when `gamma` or `mach` is not finite or not in its range. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
v, err := combustion.AreaRatioFromMach(1.4, 2)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
1.6875 <nil>
```

- **Method:** It uses the closed-form area-Mach relation.

### `PressureRatioFromMach`

- **In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

- **Call:** `PressureRatioFromMach(gamma, mach)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | none | The heat capacity ratio. | Finite and above 1. |
  | `mach` | `T` | none | The Mach number. | Above 0. |

- **Result:** The local pressure divided by the chamber pressure. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when `gamma` or `mach` is not finite or not in its range. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
v, err := combustion.PressureRatioFromMach(1.4, 2)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
0.127805 <nil>
```

- **Method:** It uses the closed-form smooth-flow pressure relation.

### `MachFromAreaRatio`

- **In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

- **Call:** `MachFromAreaRatio(gamma, areaRatio, supersonic)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | none | The heat capacity ratio. | Finite and above 1. |
  | `areaRatio` | `T` | none | The exit area divided by the throat area. | 1 or more. |
  | `supersonic` | `bool` | none | `true` for the supersonic answer, `false` for the subsonic one. | none |

- **Result:** The Mach number. At area ratio 1 it is 1. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when an input is not valid, the search has no answer in its range, or the search does not finish. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
v, err := combustion.MachFromAreaRatio(1.4, 1.6875, true)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
2 <nil>
```

- **Method:** It solves the area-Mach relation for the branch that you choose.

### `NormalShock`

- **In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

- **Call:** `NormalShock(gamma, mach)` returns `([5]T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | none | The heat capacity ratio. | Finite and above 1. |
  | `mach` | `T` | none | The Mach number. | Above 0. |

- **Result:** Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure. `[5]T`: Mach number behind the shock, pressure ratio, density ratio, temperature ratio, total pressure ratio. All have no unit. The Go type is `([5]T, error)`.
- **Errors:** The error is not `nil` when `gamma` or `mach` is not finite or not in its range. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
s, err := combustion.NormalShock(1.4, 2)
fmt.Printf("%.6g %.6g %.6g %.6g %.6g %v\n", s[0], s[1], s[2], s[3], s[4], err)
```

Output:

```text
0.57735 4.5 2.66667 1.6875 0.720874 <nil>
```

- **Method:** It uses the closed-form shock relations.

### `MachFromShockPressureRatio`

- **In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

- **Call:** `MachFromShockPressureRatio(gamma, p2p1)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | `T` | none | The heat capacity ratio. | Finite and above 1. |
  | `p2p1` | `T` | none | The pressure behind the shock divided by the pressure before it. | Above 1. |

- **Result:** The Mach number in front of the shock. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when `gamma` or `p2_p1` is not finite or not in its range. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
v, err := combustion.MachFromShockPressureRatio(1.4, 4.5)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
2 <nil>
```

- **Method:** It inverts the closed-form shock relation.

### `FrozenGamma`

- **In plain words:** Tells you the gamma of a mixture at one temperature when its make-up stays fixed.

- **Call:** `FrozenGamma(thermo, n, t)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | `[]T` | mol | The moles of each species. | 0 or more; the total is above 0; same length as `thermo`. |
  | `t` | `T` | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** Gamma, with no unit. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when `n` or `t` is not valid, or `t` is outside a species range. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
v, err := combustion.FrozenGamma(thermo, []float64{1, 2}, 500)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
1.31579 <nil>
```

- **Method:** It divides the heat capacity by the heat capacity minus the total moles.

### `FrozenSoundSpeed`

- **In plain words:** Tells you how fast sound moves in a mixture whose make-up stays fixed.

- **Call:** `FrozenSoundSpeed(thermo, n, molarMass, t)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | `[]T` | mol | The moles of each species. | 0 or more; the total is above 0; same length as `thermo`. |
  | `molarMass` | `[]T` | kg/mol | The molar mass of each species. | Above 0. |
  | `t` | `T` | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The speed of sound in m/s. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when `n`, `molarMass` or `t` is not valid, or `t` is outside a species range. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
v, err := combustion.FrozenSoundSpeed(thermo, []float64{1, 2}, []float64{0.002, 0.004}, 500)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
1281.02 <nil>
```

- **Method:** It uses gamma, the gas constant, the temperature and the mean molar mass.

### `RocketFrozen`

- **In plain words:** Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.

- **Call:** `RocketFrozen(thermo, n, molarMass, tC, pcPe)` returns `(Rocket[T], error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | `[]T` | mol | The moles in the chamber. | 0 or more; the total is above 0. |
  | `molarMass` | `[]T` | kg/mol | The molar mass of each species. | Above 0; same length as `n`. |
  | `tC` | `T` | K | The chamber temperature. | Above 0; inside the species range. |
  | `pcPe` | `T` | none | The chamber pressure divided by the exit pressure. | Above 1. |

- **Result:** A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s). `Rocket[T]` with fields `TChamber` (K), `TThroat` (K), `PtPc` (none), `TExit` (K), `VelocityExit` (m/s), `AreaRatio` (none), `Cstar` (m/s), `Cf` (none) and `IspVacuum` (m/s). The Go type is `(Rocket[T], error)`.
- **Errors:** The error is not `nil` when an input is not valid, a temperature is outside a species range, or an inner search fails. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
r, err := combustion.RocketFrozen(thermo, []float64{1, 2}, []float64{0.002, 0.004}, 2500, 50)
fmt.Printf("%.6g %.6g %.6g %v\n", r.TExit, r.VelocityExit, r.AreaRatio, err)
```

Output:

```text
977.659 5625.27 5.8165 <nil>
```

- **Method:** It follows a smooth expansion with the heat capacity that changes with temperature, and finds the throat where the mass flow peaks.

### `RocketShifting`

- **In plain words:** Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.

- **Call:** `RocketShifting(system, molarMass, hR, pcRatio, pcPe, options, n, work)` returns `(Rocket[T], error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `system` | `System[T]` | none | The species and elements, made by `NewSystem`. | Valid `System`. |
  | `molarMass` | `[]T` | kg/mol | The molar mass of each species. | Above 0; same length as `n`. |
  | `hR` | `T` | mol K | The reactant enthalpy divided by R. | Finite. |
  | `pcRatio` | `T` | none | The chamber pressure divided by the data pressure. | Above 0. |
  | `pcPe` | `T` | none | The chamber pressure divided by the exit pressure. | Above 1. |
  | `options` | `Options[T]` | none | The solver settings. | `Tol` between 0 and 1; `MaxIter` at least 1. |
  | `n` | `[]T` | mol | The start moles of each species. The function writes the result. | Same length as the species. |
  | `work` | `[]T` | none | A work slice that the function uses. | Length `EquilibriumWorkLen(elements, species)`. |

- **Result:** A rocket result, as for `RocketFrozen`. The exit moles are in `n`. `Rocket[T]` with fields `TChamber` (K), `TThroat` (K), `PtPc` (none), `TExit` (K), `VelocityExit` (m/s), `AreaRatio` (none), `Cstar` (m/s), `Cf` (none) and `IspVacuum` (m/s). The Go type is `(Rocket[T], error)`.
- **Errors:** The error is not `nil` when an input is not valid, an equilibrium solve fails, or the throat search fails. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
sys, err := combustion.NewSystem(thermo, []float64{1, 2}, []float64{3})
if err != nil {
	panic(err)
}
n := []float64{1, 1}
work := make([]float64, combustion.EquilibriumWorkLen(1, 2))
opt := combustion.DefaultOptions[float64]()
hR, err := combustion.MixtureHR(thermo, []float64{1, 1}, 2500)
if err != nil {
	panic(err)
}
r, err := combustion.RocketShifting(sys, []float64{0.002, 0.004}, hR, 1, 50, opt, n, work)
fmt.Printf("%.6g %.6g %.6g %v\n", r.TChamber, r.VelocityExit, r.AreaRatio, err)
```

Output:

```text
1809.52 5952.96 5.15848 <nil>
```

- **Method:** It solves the chamber equilibrium and then solves equilibrium at the same entropy at each point of the expansion.

### `ReflectedShock`

- **In plain words:** Find the shock that returns from a closed wall. The gas starts and ends at rest at the wall.

- **Call:** `ReflectedShock(gamma, mach)` returns `([4]T, error)`. `T` is `float32` or `float64`.
- **Inputs:** `gamma` (none) is the heat-capacity ratio, finite and above 1. `mach` (none) is the incident shock Mach number, finite and at least 1.
- **Result:** `[Mr, p3/p2, rho3/rho2, T3/T2]`, all without units. `Mr` is the Mach number of the reflected front. The ratios compare the wall gas with the gas behind the incident shock. Mach 1 gives four ones.
- **Errors:** `InvalidInputError` with the name `gamma`, then `mach`.
- **Example:**

```go
r, err := combustion.ReflectedShock(1.4, 2)
fmt.Printf("%.6g %.6g %.6g %.6g %v\n", r[0], r[1], r[2], r[3], err)
```

Output:

```text
1.73205 3.33333 2.25 1.48148 <nil>
```

### `RocketFiniteArea`

- **In plain words:** Find the gas states and nozzle performance when the combustion chamber has a finite area.

- **Call:** `RocketFiniteArea(system, molarMass, in, nInjector, nCombustor, nExit, work)` returns `(FiniteAreaRocket[T], error)`.
- **Inputs:** `system` is a `System[T]`. `molarMass` is in kg/mol, one value for each species. `in` is a `FiniteAreaInput[T]` with `HR` (mol K, finite), `PinjRatio` (above 0), `PinjPe` (above 1) and `AcAt` (combustor area / throat area, at least 1). `nInjector`, `nCombustor` and `nExit` are slices with one value for each species; the function writes the moles. `work` has at least `EquilibriumWorkLen(elements, species)` values.
- **Result:** `FiniteAreaRocket[T]` with `Injector` and `Combustor` (each a `CombustorState[T]` with `T` in K, `PRatio`, `Velocity` in m/s and `NTotal` in mol), `PInfRatio` and `Rocket` (the same fields as for `RocketShifting`).
- **Errors:** `InvalidInputError` for the first bad input, in the order of the list above. Equilibrium errors pass through. `NoSolutionError` when a derived state is not positive. `NoConvergenceError` when the chamber pressure does not settle.
- **Example:**

```go
c := [7]float64{3.5, 0, 0, 0, 0, 0, 0}
a, err := combustion.NewNasa7(100.0, 1000.0, 6000.0, c, c)
if err != nil {
	panic(err)
}
sys, err := combustion.NewSystem([]combustion.Thermo[float64]{a}, []float64{1}, []float64{1})
if err != nil {
	panic(err)
}
in := combustion.FiniteAreaInput[float64]{HR: 10500, PinjRatio: 10, PinjPe: 10, AcAt: 2}
ni, nc, ne := []float64{0}, []float64{0}, []float64{0}
work := make([]float64, combustion.EquilibriumWorkLen(1, 1))
r, err := combustion.RocketFiniteArea(sys, []float64{0.028}, in, ni, nc, ne, work)
fmt.Printf("%.6g %.6g %.6g %.6g %v\n", r.Combustor.T, r.Combustor.Velocity, r.PInfRatio, r.Rocket.VelocityExit, err)
```

Output:

```text
2944.89 338.471 9.43451 1718.09 <nil>
```

### `RocketFiniteAreaWithOptions`

- **In plain words:** Find the finite-area chamber and nozzle result with your chosen solve limits.

- **Call:** `RocketFiniteAreaWithOptions(system, molarMass, in, options, nInjector, nCombustor, nExit, work)` returns `(FiniteAreaRocket[T], error)`.
- **Inputs:** The same as `RocketFiniteArea`, and `options` (`Options[T]`: `Tol` between 0 and 1, `MaxIter` at least 1), checked after `AcAt` and before the slices.
- **Result:** The same as `RocketFiniteArea`.
- **Errors:** The same as `RocketFiniteArea`. `InvalidInputError` names `tol` or `max_iter` for a bad option. `NoConvergenceError` after `MaxIter` passes.
- **Example:** `combustion.RocketFiniteAreaWithOptions(sys, []float64{0.028}, in, combustion.DefaultOptions[float64](), ni, nc, ne, work)` gives the same result as the example above.

### `ReactionSR`

- **In plain words:** Tells you how much the disorder of the energy changes in a reaction.

- **Call:** `ReactionSR(thermo, nu, t)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `nu` | `[]T` | none | The signed coefficient of each species (products above 0, reactants below 0). | Same length as `thermo`. |
  | `t` | `T` | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The reaction entropy divided by R. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when `nu` or `t` is not valid, or `t` is outside a species range. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
v, err := combustion.ReactionSR(thermo, []float64{-1, 1}, 500)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
7.21461 <nil>
```

- **Method:** It adds the entropy of each species, weighted by its coefficient.

### `ReactionCpR`

- **In plain words:** Tells you how the heat of a reaction changes when the temperature rises.

- **Call:** `ReactionCpR(thermo, nu, t)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `nu` | `[]T` | none | The signed coefficient of each species (products above 0, reactants below 0). | Same length as `thermo`. |
  | `t` | `T` | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The reaction heat capacity divided by R. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when `nu` or `t` is not valid, or `t` is outside a species range. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
v, err := combustion.ReactionCpR(thermo, []float64{-1, 1}, 500)
fmt.Println(v, err)
```

Output:

```text
1 <nil>
```

- **Method:** It adds the heat capacity of each species, weighted by its coefficient.

### `ReactionLnKc`

- **In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

- **Call:** `ReactionLnKc(thermo, nu, t, pRef)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | `[]Thermo[T]` | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `nu` | `[]T` | none | The signed coefficient of each species (products above 0, reactants below 0). | Same length as `thermo`. |
  | `t` | `T` | K | The temperature. | Finite and above 0; inside the range of each species. |
  | `pRef` | `T` | none | The reference pressure. | Above 0. |

- **Result:** The natural logarithm of the concentration equilibrium constant. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when `nu`, `pRef` or `t` is not valid, or `t` is outside a species range. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
if err != nil {
	panic(err)
}
b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
if err != nil {
	panic(err)
}
thermo := []combustion.Thermo[float64]{a, b}
v, err := combustion.ReactionLnKc(thermo, []float64{-1, 1}, 500, 1)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
10.2146 <nil>
```

- **Method:** It takes the logarithm of the pressure constant and adds a term for the change in moles.

### `ArrheniusRate`

- **In plain words:** Tells you how fast a reaction goes at a given temperature.

- **Call:** `ArrheniusRate(a, b, eaR, t)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `T` | depends on the rate | The pre-exponential factor. | Finite and 0 or more. |
  | `b` | `T` | none | The temperature exponent. | Finite. |
  | `eaR` | `T` | K | The activation energy divided by R. | Finite. |
  | `t` | `T` | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The rate constant, in logarithmic form. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when an input is not valid or the result is not finite. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
v, err := combustion.ArrheniusRate(1000.0, 0, 500, 1000)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
606.531 <nil>
```

- **Method:** It uses the Arrhenius formula in logarithmic form.

### `ReverseRateConstant`

- **In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

- **Call:** `ReverseRateConstant(kf, lnKc)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `kf` | `T` | depends on the reaction | The forward rate constant. | Finite and above 0. |
  | `lnKc` | `T` | none | The natural logarithm of Kc. | Finite. |

- **Result:** The reverse rate constant. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when an input is not valid or the result is not finite. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
v, err := combustion.ReverseRateConstant(100.0, 2)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
13.5335 <nil>
```

- **Method:** It divides the forward rate constant by the equilibrium constant.

### `RateOfProgress`

- **In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

- **Call:** `RateOfProgress(kf, kr, conc, nu)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `kf` | `T` | depends on the reaction | The forward rate constant. | Finite and 0 or more. |
  | `kr` | `T` | none | See the call. | Finite. |
  | `conc` | `[]T` | mol/m3 | The concentration of each species. | 0 or more. |
  | `nu` | `[]T` | none | The signed coefficient of each species. | Same length as `conc`. |

- **Result:** The net rate. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when an input is not valid, the lists differ in length, or the result is not finite. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
v, err := combustion.RateOfProgress(2.0, 0.5, []float64{1, 3}, []float64{-1, 1})
fmt.Println(v, err)
```

Output:

```text
0.5 <nil>
```

- **Method:** It uses the law of mass action for the forward and the reverse step.

### `FalloffRateLindemann`

- **In plain words:** Tells you the speed of a reaction that depends on pressure, with the simplest blend of its two limits.

- **Call:** `FalloffRateLindemann(k0, kinf, m)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k0` | `T` | units of `kinf` times m³/mol | The low-pressure rate constant. | Finite and above 0. |
  | `kinf` | `T` | the rate unit | The high-pressure rate constant. | Finite and above 0. |
  | `m` | `T` | mol/m³ | The third-body concentration. | Finite and 0 or more. `0` gives `0`. |

- **Result:** The rate constant, in the units of `kinf`. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when an input is not valid or the result is not finite. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
v, err := combustion.FalloffRateLindemann(2.0, 4.0, 2.0)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
2 <nil>
```

- **Method:** It uses the Lindemann form, `kinf*Pr/(1+Pr)`, with `Pr = k0*m/kinf`.

### `FalloffRateTroe`

- **In plain words:** Tells you the speed of a reaction that depends on pressure, with the Troe correction.

- **Call:** `FalloffRateTroe(k0, kinf, m, t, p, t2)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k0`, `kinf`, `m` | `T` | see `FalloffRateLindemann` | As in `FalloffRateLindemann`. | As there. |
  | `t` | `T` | K | The temperature. | Finite and above 0. |
  | `p` | `[3]T` | none, K, K | The Troe parameters `[a, t3, t1]`. | `a` finite. `t3` and `t1` finite and above 0. |
  | `t2` | `*T` | K | The optional fourth Troe parameter. | `nil` when absent. Otherwise finite. |

- **Result:** The rate constant, in the units of `kinf`. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when an input is not valid, the center factor is not positive, or the result is not finite. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
t2 := 5000.0
v, err := combustion.FalloffRateTroe(2.0, 8.0, 1.0, 1000.0, [3]float64{0.6, 100, 2000}, &t2)
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
0.728141 <nil>
```

- **Method:** It multiplies the Lindemann rate by the Troe broadening factor.

Uncertainty: `FalloffRateTroeU(k0, kinf, m, t, p, t2)` takes `Measured` values (p is `[3]Measured`; t2 is nil when absent). `FalloffRateTroePropagate(x, stdDev, hasT2, corr)` takes slices (order k0, kinf, m, t, a, t3, t1, t2) and gives the full gradient.

### `FalloffRateSri`

- **In plain words:** Tells you the speed of a reaction that depends on pressure, with the SRI correction.

- **Call:** `FalloffRateSri(k0, kinf, m, t, p)` returns `(T, error)`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k0`, `kinf`, `m` | `T` | see `FalloffRateLindemann` | As in `FalloffRateLindemann`. | As there. |
  | `t` | `T` | K | The temperature. | Finite and above 0. |
  | `p` | `[5]T` | see the method | The SRI parameters `[a, b, c, d, e]`. | `a`, `b` and `e` finite. `c` and `d` finite and above 0. |

- **Result:** The rate constant, in the units of `kinf`. The Go type is `(T, error)`.
- **Errors:** The error is not `nil` when an input is not valid, the SRI base is not positive, or the result is not finite. The error matches one of the sentinels in [Errors](#errors). Read the name or the reason in the error, then correct that input.
- **Example:**

```go
v, err := combustion.FalloffRateSri(2.0, 8.0, 1.0, 1000.0, [5]float64{0.54, 201, 1024, 1, 0})
fmt.Printf("%.6g %v\n", v, err)
```

Output:

```text
1.381 <nil>
```

- **Method:** It multiplies the Lindemann rate by the SRI broadening factor. Use `d = 1` and `e = 0` for the three-parameter form.

Uncertainty: `FalloffRateSriU(k0, kinf, m, t, p)` takes `Measured` values (p is `[5]Measured`). `FalloffRateSriPropagate(x, stdDev, corr)` takes slices (order k0, kinf, m, t, a, b, c, d, e) and gives the full gradient. At m = 0 the value is 0 and only m has a slope.

### `DefaultOptions`

- **In plain words:** Gives the default solver settings: a tolerance of the square root of the machine epsilon and 200 iterations.

- **Call:** `DefaultOptions()` returns `Options[T]`. The function is generic: `T` is `float32` or `float64`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | (none) | | | | |

- **Result:** The settings: `Tol` and `MaxIter`. The Go type is `Options[T]`.
- **Errors:** None. The function returns no error.
- **Example:**

```go
opt := combustion.DefaultOptions[float64]()
fmt.Printf("%.6g %d\n", opt.Tol, opt.MaxIter)
```

Output:

```text
1.49012e-08 200
```

- **Method:** It reads the machine epsilon of the number type.

## Types

- `Thermo`: the interface of species data. `Nasa7` and `Nasa9` implement it.
- `Nasa7`, `Nasa9`: NASA 7-term and 9-term species data, made by `NewNasa7` and `NewNasa9`.
- `System`, `NewSystem`: species and element data for the equilibrium solvers.
- `Options`, `DefaultOptions`: solver settings. `Options.Validate` checks them.
- `Equilibrium`, `Rocket`: result types.

## Errors

Each function that can fail returns an `error`. Test the kind with `errors.Is` and a sentinel. Read the details with `errors.As` and the type.

| Sentinel | Type | Fields | Text |
| --- | --- | --- | --- |
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | `invalid input <name>: <reason>` |
| `ErrOutOfRange` | `*OutOfRangeError` | `Name` | `<name> is outside the temperature range of the species data` |
| `ErrNoSolution` | `*NoSolutionError` | `Reason` | `no solution: <reason>` |
| `ErrNoConvergence` | `*NoConvergenceError` | `Iterations` | `no convergence after <n> iterations` |
| `ErrSingular` | `*SingularError` | none | `the linear system is singular` |

- Use `errors.Is(err, combustion.ErrSingular)` to test the kind.
- Use `errors.As(err, &target)` with a pointer to the type, for example `var singular *combustion.SingularError`, to read the fields.

## Number types

- Each function is generic. `T` is `float32` or `float64`. Go infers `T` from the arguments. A bare constant such as `200.0` becomes `float64`.
- All arguments of one call use the same `T`.
- A `float32` call gives the same sections and the same limits. The result has `float32` precision.
- Go computes the `float32` math in `float64` and rounds the result. A `float32` result can differ from a `float64` result in the last digits.
- Counts, such as `n` in `SolveDense`, and `MaxIter` are integers.

## Accuracy

The Go functions take the steps of the Rust code. The `math` functions of Go are not the libm algorithms, and Go computes the `float32` ones in `float64`. A Go result can differ from the Rust result in the last bits. The results are not bit-identical to the Rust results. The Go tests compare every result with the reference values of a test table. Each result is within the tolerance of its row, with the same bounds as the Rust tests.

## Release notes

Newest first. Only the changes that a Go user can see are here.

- Released: the Go module `ricemath.com/combustion` v0.1.2 is on proxy.golang.org, so `go get ricemath.com/combustion@v0.1.2` works. You can also build it from a checkout.
- The first Go version, 0.1.2, has every public function of the Rust crate: `SolveDense`, the mixture, reaction, flame, equilibrium and rocket functions, and the types `Thermo`, `Nasa7`, `Nasa9`, `System`, `Options`, `Equilibrium`, `Rocket` and the five error types.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-combustion/blob/main/CHANGELOG.md) and in [go/CHANGELOG.md](https://github.com/ricemath/ricemath-combustion/blob/main/go/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-combustion/issues).
### Additional equilibrium functions
`EquilibriumNewtonWorkLen`, `EquilibriumNewtonTp`, `EquilibriumNewtonHp`, `EquilibriumNewtonSp`, `EquilibriumDerivativesWorkLen`, `EquilibriumDerivatives`, `EquilibriumSoundSpeed`, `EquilibriumCondensedWorkLen`, `EquilibriumCondensedTp`, `EquilibriumIonsWorkLen`, `EquilibriumIonsTp`. The calls below return `(result, error)` and fill `n` with species amounts in mol. `sys`, `phases` and `ions` are caller-built systems; `work` is a slice sized by the matching helper. The gas result has temperature K, total mol and iteration count. The derivative result `EquilibriumDerivativeValues` adds `CpR`, `CvR`, `DlnvDlnt`, `DlnvDlnp`, `Gamma` (Cp/Cv) and `GammaS` (isentropic exponent).

| Plain call | Inputs and units | Example result |
| --- | --- | --- |
| `EquilibriumNewtonTp(sys, 2500.0, 1.0, opt, n, work)` | Temperature K; pressure ratio. | `NTotal = 1.02866137` mol |
| `EquilibriumNewtonHp(sys, -15209.040018841477, 1.0, 1750.0, opt, n, work)` | H/R in mol K; pressure ratio; starting temperature K. | `NTotal = 1.02866137` mol |
| `EquilibriumNewtonSp(sys, 34.219247584008066, 1.0, 1750.0, opt, n, work)` | S/R in mol including mixing; pressure ratio; starting temperature K. | `NTotal = 1.02866137` mol |
| `EquilibriumDerivatives(sys, 2500, 1, opt, n, work)` | Temperature K; pressure ratio. | `CpR = 13.08473041` mol |
| `EquilibriumSoundSpeed(sys, 2500, 1, masses, opt, n, work)` | Temperature K; pressure ratio; masses kg/mol. | `1158.355874` m/s |
| `EquilibriumCondensedTp(phases, 2, 1000, 1, opt, n, work)` | Gas count; temperature K; pressure ratio; gas columns first. | `NTotal = 1.156517643` gas mol |
| `EquilibriumIonsTp(ions, charges, 2, 1000, 1, opt, n, work)` | Charges 0,+1,-1; electron index 2; temperature K; pressure ratio. | `NTotal = 1.345257762` mol, including electrons |
| `EquilibriumNewtonWorkLen(2, 6)`, `EquilibriumDerivativesWorkLen(2, 6)`, `EquilibriumCondensedWorkLen(2, 6)`, `EquilibriumIonsWorkLen(2, 6)` | Element and species counts; nonnegative and small enough for integer arithmetic. | `32`, `36`, `134`, `134` float values; no error |

Use `opt := DefaultOptions[float64]()` first. Set `Tol` and `MaxIter` only when needed. All species must accept the temperature. Invalid values, list sizes or options return `InvalidInputError`; temperatures outside species data return `OutOfRangeError`. Disjoint ranges return `NoSolutionError`; dependent constraints return `SingularError`; an unfinished iteration returns `NoConvergenceError`. Ions require integer charges and an atomless electron of charge -1. Derivatives cover gas only. The examples use the synthetic systems and masses in [the gas tests](https://github.com/ricemath/ricemath-combustion/blob/main/go/equilibrium_native_test.go) and [the phase tests](https://github.com/ricemath/ricemath-combustion/blob/main/go/equilibrium_phases_test.go), with inputs read from the independent reference tables. The Go tests check these printed results against those tables. No real substance data is bundled.
## Technical notes

- The package is a port of the Rust crate of the same repository. It is in `go/`. The layers are: errors (`errors.go`), species data (`nasa7.go`, `nasa9.go`, `thermo.go`), the linear solver (`linalg.go`), mixture, reaction, flame and equilibrium code, and the rocket code.
- A product that feeds a sum is written `T(x*y) + z`. The conversion stops every architecture from fusing the product into an FMA.
- The Go tests replay the cases of `tests/fixtures/cases.tsv`, `tests/fixtures/cases_f32.tsv` and `tests/fixtures/species.tsv`. The test `TestDocsPageExamples` keeps each example of this page equal to the checked examples in `go/docs_examples_test.go`.
- `tools/gate.sh` runs `gofumpt -l`, `goimports -l`, `go vet`, `staticcheck`, `golangci-lint`, `go test -race` and cross builds.
- More notes: [docs/go.md](https://github.com/ricemath/ricemath-combustion/blob/main/docs/go.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
