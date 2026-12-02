# Go package combustion

A pure Go port of every public function of ricemath-combustion. The package is in `go/`.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Module, errors, fixture reader | done |
| 2 | Species data (NASA 7-term and 9-term) | done |
| 3 | `SolveDense`, mixture functions | done |
| 4 | Equilibrium at fixed temperature and pressure | done |
| 5 | Flame temperature functions and reactions | done |
| 6 | Equilibrium at fixed enthalpy or entropy | done |
| 7 | Rocket functions (gamma, frozen, shifting) | done |
| 8 | This document, the checked example, the README line | done |

## Use

- Module path: `github.com/ricemath/ricemath-combustion-rust/go`.
- Package name: `combustion`.
- Go 1.24 or newer. The package uses the standard library only.
- The module is not published. Use it from a clone. Add a `replace` line to your `go.mod`:

```text
require github.com/ricemath/ricemath-combustion-rust/go v0.0.0
replace github.com/ricemath/ricemath-combustion-rust/go => ../ricemath-combustion-rust/go
```

## API

Each function takes `float32` or `float64` through the type set `Float`. The package holds no species data: the caller gives it through the `Thermo` interface. Units are the units of the Rust functions: K, mol, and R-scaled quantities (Cp/R, H/R in mol K, S/R in mol).

| Rust | Go |
| --- | --- |
| `solve_dense` | `SolveDense` |
| `equilibrium_work_len` | `EquilibriumWorkLen` |
| `equilibrium_tp` | `EquilibriumTp` |
| `equilibrium_hp` | `EquilibriumHp` |
| `equilibrium_sp` | `EquilibriumSp` |
| `mixture_cp_r` | `MixtureCpR` |
| `mixture_h_r` | `MixtureHR` |
| `mixture_s_r` | `MixtureSR` |
| `temperature_from_enthalpy` | `TemperatureFromEnthalpy` |
| `temperature_from_entropy` | `TemperatureFromEntropy` |
| `mixture_u_r` | `MixtureUR` |
| `flame_temperature_hp` | `FlameTemperatureHp` |
| `flame_temperature_uv` | `FlameTemperatureUv` |
| `explosion_pressure_ratio` | `ExplosionPressureRatio` |
| `flame_temperature_hp_loss` | `FlameTemperatureHpLoss` |
| `preheat_temperature_hp` | `PreheatTemperatureHp` |
| `cj_detonation` | `CjDetonation` |
| `element_totals` | `ElementTotals` |
| `stoichiometric_ratio` | `StoichiometricRatio` |
| `equivalence_ratio` | `EquivalenceRatio` |
| `reaction_h_r` | `ReactionHR` |
| `reaction_ln_kp` | `ReactionLnKp` |
| `reaction_s_r` | `ReactionSR` |
| `reaction_cp_r` | `ReactionCpR` |
| `reaction_ln_kc` | `ReactionLnKc` |
| `arrhenius_rate` | `ArrheniusRate` |
| `reverse_rate_constant` | `ReverseRateConstant` |
| `rate_of_progress` | `RateOfProgress` |
| `frozen_gamma` | `FrozenGamma` |
| `frozen_sound_speed` | `FrozenSoundSpeed` |
| `rocket_frozen` | `RocketFrozen` |
| `characteristic_velocity` | `CharacteristicVelocity` |
| `thrust_coefficient` | `ThrustCoefficient` |
| `exhaust_velocity` | `ExhaustVelocity` |
| `area_ratio_from_mach` | `AreaRatioFromMach` |
| `pressure_ratio_from_mach` | `PressureRatioFromMach` |
| `mach_from_area_ratio` | `MachFromAreaRatio` |
| `normal_shock` | `NormalShock` |
| `mach_from_shock_pressure_ratio` | `MachFromShockPressureRatio` |
| `rocket_shifting` | `RocketShifting` |

| Rust type | Go type |
| --- | --- |
| `Nasa7`, `Nasa9` | `Nasa7`, `Nasa9`, made by `NewNasa7`, `NewNasa9` |
| `Thermo` trait | `Thermo` interface |
| `System` | `System`, made by `NewSystem` |
| `Options` | `Options`, defaults from `DefaultOptions` |
| `Equilibrium`, `Rocket` | the result types of the same names |
| `Error` | the error types below |

## Errors

Each Rust `Error` variant has a sentinel and an error type. Test the sentinel with `errors.Is`. Read the details with `errors.As`.

| Rust variant | Sentinel | Type | Text |
| --- | --- | --- | --- |
| `InvalidInput` | `ErrInvalidInput` | `InvalidInputError` | `invalid input <name>: <reason>` |
| `OutOfRange` | `ErrOutOfRange` | `OutOfRangeError` | `<name> is outside the temperature range of the species data` |
| `NoSolution` | `ErrNoSolution` | `NoSolutionError` | `no solution: <reason>` |
| `NoConvergence` | `ErrNoConvergence` | `NoConvergenceError` | `no convergence after <n> iterations` |
| `Singular` | `ErrSingular` | `SingularError` | `the linear system is singular` |

## Results and bits

The Go functions take the steps of the Rust code. The transcendental functions of Go's `math` are not the libm algorithms, and Go computes the `float32` ones in `float64`. A Go result can therefore differ from the Rust result in the last bits. The results are not bit-identical to the Rust results.

The Go tests hold every result within the tolerance of each fixture row, with the same bounds as the Rust tests.

A product that feeds a sum is written `T(x*y) + z`. The conversion stops every architecture from fusing the product into an FMA.

## Tests

The Go tests replay `tests/fixtures/cases.tsv`, `tests/fixtures/cases_f32.tsv` and `tests/fixtures/species.tsv`. `tools/gate.sh` runs these Go steps in `go/`:

- `gofumpt -l` and `goimports -l`: both print nothing.
- `go vet`.
- `staticcheck`.
- `golangci-lint` with `go/.golangci.yml`.
- `go test -race`.
- Cross builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x.

## Example

The example reads its inputs from the fixture files. The test `TestDocsGoHoldsTheExample` keeps the code and the output equal to `go/example_test.go`.

```go
in := row("solve_dense", false)
n, a, b := int(in["size"][0]), in["a"], in["b"]
if err := combustion.SolveDense(n, a, b); err != nil {
	panic(err)
}
fmt.Printf("x = %.10g %.10g %.10g\n", b[0], b[1], b[2])
```

```go
in := row("solve_dense", true)
err := combustion.SolveDense(int(in["size"][0]), in["a"], in["b"])
var singular *combustion.SingularError
fmt.Println(errors.Is(err, combustion.ErrSingular), errors.As(err, &singular))
fmt.Println(err)
```

<!-- expected output of go/example_test.go -->
```text
x = 1 -2 3
true true
the linear system is singular
```
