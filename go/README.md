# combustion

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/combustion.svg)](https://pkg.go.dev/ricemath.com/combustion)

This package calculates ideal-gas combustion thermochemistry and ideal rocket performance. It is a port of the Rust crate ricemath-combustion of the same repository. You supply the species coefficients. The package holds no species data.

## Install

```sh
go get ricemath.com/combustion@latest
```

The package needs the Go version of the `go` line of [go.mod](go.mod). It uses the standard library only. It needs no cgo and no other module.

## Example

This program solves a 3 by 3 linear system. The function `row` is a helper of [example_test.go](example_test.go). It reads the inputs from a fixture file.

```go
package main

import (
	"fmt"

	combustion "ricemath.com/combustion"
)

func main() {
	in := row("solve_dense", false)
	n, a, b := int(in["size"][0]), in["a"], in["b"]
	if err := combustion.SolveDense(n, a, b); err != nil {
		panic(err)
	}
	fmt.Printf("x = %.10g %.10g %.10g\n", b[0], b[1], b[2])
}
```

Output:

```text
x = 1 -2 3
```

## Functions

Each function takes `float32` or `float64` through the type set `Float`.

| Name | Use |
| --- | --- |
| `SolveDense` | Solve a dense linear system. |
| `EquilibriumWorkLen` | Length of the work slice for the equilibrium solvers. |
| `EquilibriumTp` | Equilibrium at fixed temperature and pressure. |
| `EquilibriumHp` | Equilibrium at fixed enthalpy and pressure. |
| `EquilibriumSp` | Equilibrium at fixed entropy and pressure. |
| `MixtureCpR`, `MixtureHR`, `MixtureSR`, `MixtureUR` | Mixture Cp/R, H/R, S/R and U/R. |
| `TemperatureFromEnthalpy`, `TemperatureFromEntropy` | Temperature from H/R or S/R. |
| `FlameTemperatureHp`, `FlameTemperatureUv` | Adiabatic flame temperature at constant pressure or constant volume. |
| `ExplosionPressureRatio` | Pressure ratio of a closed vessel. |
| `FlameTemperatureHpLoss` | Flame temperature with a heat loss. |
| `PreheatTemperatureHp` | Preheat temperature for a flame temperature. |
| `CjDetonation` | Chapman-Jouguet detonation state. |
| `ElementTotals` | Element moles of a composition. |
| `StoichiometricRatio`, `EquivalenceRatio` | Stoichiometry. |
| `ReactionHR`, `ReactionSR`, `ReactionCpR` | Reaction H/R, S/R and Cp/R. |
| `ReactionLnKp`, `ReactionLnKc` | Natural logarithm of Kp and Kc. |
| `ArrheniusRate`, `ReverseRateConstant`, `RateOfProgress` | Reaction rate functions. |
| `FrozenGamma`, `FrozenSoundSpeed` | Frozen heat-capacity ratio and speed of sound. |
| `RocketFrozen`, `RocketShifting` | Ideal rocket with frozen or shifting equilibrium flow. |
| `CharacteristicVelocity`, `ThrustCoefficient`, `ExhaustVelocity` | Rocket performance values. |
| `AreaRatioFromMach`, `PressureRatioFromMach`, `MachFromAreaRatio` | Isentropic nozzle relations. |
| `NormalShock`, `MachFromShockPressureRatio` | Normal shock relations. |
| `Thermo` | Interface for species data. |
| `Nasa7`, `Nasa9` | NASA 7-term and 9-term species data, made by `NewNasa7` and `NewNasa9`. |
| `System`, `NewSystem` | Species and element data for the equilibrium solvers. |
| `Options`, `DefaultOptions` | Solver settings. |
| `Equilibrium`, `Rocket` | Result types. |

## Errors

Each function returns an error. Test the sentinel with `errors.Is`. Read the details with `errors.As`.

| Sentinel | Type |
| --- | --- |
| `ErrInvalidInput` | `InvalidInputError` |
| `ErrOutOfRange` | `OutOfRangeError` |
| `ErrNoSolution` | `NoSolutionError` |
| `ErrNoConvergence` | `NoConvergenceError` |
| `ErrSingular` | `SingularError` |

## Accuracy

The Go functions take the steps of the Rust code. The `math` functions of Go are not the libm algorithms, and Go computes the `float32` ones in `float64`. A Go result can differ from the Rust result in the last bits. The results are not bit-identical to the Rust results. The Go tests hold every result within the tolerance of each fixture row, with the same bounds as the Rust tests.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. A v0 version makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/combustion
- https://github.com/ricemath/ricemath-combustion/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
