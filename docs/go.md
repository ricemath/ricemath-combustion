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

- Module path: `ricemath.com/combustion`.
- Package name: `combustion`.
- Go 1.24 or newer. The package uses the standard library only.
- Install it from the module proxy:

```sh
go get ricemath.com/combustion@latest
```

See [go/README.md](../go/README.md) and [go/INSTALL.md](../go/INSTALL.md).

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
| `reflected_shock` | `ReflectedShock` |
| `rocket_finite_area` | `RocketFiniteArea` |
| `rocket_finite_area_with_options` | `RocketFiniteAreaWithOptions` |

| Rust type | Go type |
| --- | --- |
| `Nasa7`, `Nasa9` | `Nasa7`, `Nasa9`, made by `NewNasa7`, `NewNasa9` |
| `Thermo` trait | `Thermo` interface |
| `System` | `System`, made by `NewSystem` |
| `Options` | `Options`, defaults from `DefaultOptions` |
| `Equilibrium`, `Rocket` | the result types of the same names |
| `Error` | the error types below |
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

## Numbers with an uncertainty

More in the [guide](https://github.com/ricemath/ricemath-combustion/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Plain calls do not change: same signature, same result bits, no new argument. A caller who wants a standard deviation uses the function with `U` at the end of its name. It takes one `Measured` (value, standard deviation) for each input, in the order of the plain function.

```go
// plain call
k, err := combustion.ArrheniusRate(1e10, 0.5, 8000.0, 1000.0)

// uncertain call: the same inputs, each one a Measured
exact := combustion.Exact[float64]
u, err := combustion.ArrheniusRateU(exact(1e10), exact(0.5), exact(8000.0), combustion.Measured[float64]{Value: 1000, StdDev: 10})
fmt.Println(u) // value +/- std_dev
```

- The value of the result has the bits of the plain result. A standard deviation of 0 is an exact input.
- `near_limit`: when the value plus or minus 2 standard deviations leaves the range of an input, `err` is nil, `Warning` names the input, and `String` shows it.
- An output with no finite slope (for example Mach at `q_rt = 0` in `CjDetonationU`) has NaN and an `Err` (`*UnavailableError`, with the reason). A function with one output returns that error.
- A negative, infinite or NaN standard deviation gives `*BadStdDevError`; a bad correlation matrix gives `*BadCorrelationError`. Both work with `errors.As`.
- The form with `Propagate` at the end takes slices of values and standard deviations, an optional correlation matrix (nil for none) and gives the full gradient.
- Functions: `ArrheniusRateU`, `ReverseRateConstantU`, `FalloffRateLindemannU`, `CjDetonationU`, `CharacteristicVelocityU`, `ThrustCoefficientU`, `ExhaustVelocityU`, `AreaRatioFromMachU`, `PressureRatioFromMachU`, `MachFromAreaRatioU`, `NormalShockU`, `MachFromShockPressureRatioU`, and the same names with `Propagate`. The Go package has no plain `ReflectedShock`, so it has no uncertain form of it.
