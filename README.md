# ricemath-combustion

This crate calculates ideal-gas combustion thermochemistry and rocket performance in Rust.
It is for engineers and scientists who need flame temperatures, gas-phase equilibrium or ideal rocket data.
It uses NASA 7-term and 9-term polynomials, Gordon-McBride Gibbs-energy minimization and isentropic nozzle relations.
You supply the species coefficients and the composition. The crate contains no species database.

- `no_std`: the crate works without the standard library.
- No allocation: you supply the output slices and the work slices.
- No unsafe code.
- Each function accepts `f32` or `f64`.
- The same bits on every platform: all transcendental operations use `libm`.

The model covers gas-phase equilibrium, flames with fixed composition and ideal rocket expansion from a chamber at rest.
It does not cover condensed phases, ions, transport properties or chemical kinetics. See [release scope](PLAN.md).

## Install

```sh
cargo add ricemath-combustion
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-combustion = "0.1"
```

For `no_std`, use `ricemath-combustion = { version = "0.1", default-features = false }`.

## Example

This example calculates the enthalpy divided by the gas constant and then recovers the temperature.
The coefficients and temperature bounds are synthetic inputs. They are not data for a real substance.
The block runs in a function that returns `Result<(), Error>`. [Its test](tests/doc_examples.rs) supplies that function.

```rust
use ricemath_combustion::{Error, Nasa7, mixture_h_r, temperature_from_enthalpy};

let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
let moles = [1.0];
let target_temperature = 1800.0;
let h_r = mixture_h_r(&species, &moles, target_temperature)?;
let temperature = temperature_from_enthalpy(&species, &moles, h_r)?;
assert!((temperature - target_temperature).abs() < 1e-9);
Ok::<(), Error>(())
```

## What you can calculate

Each task has a guide page. The [guide index](docs/guide/index.md) maps questions to functions.

- [Evaluate NASA species polynomials](docs/guide/nasa-species-polynomials.md): heat capacity, enthalpy, entropy and Gibbs energy.
- [Calculate mixture properties and temperature](docs/guide/mixture-properties-and-temperature.md): sums at fixed composition and inversions of enthalpy or entropy.
- [Calculate reaction enthalpy and stoichiometry](docs/guide/reaction-enthalpy-and-stoichiometry.md): element totals, oxidizer-to-fuel ratio, equivalence ratio and equilibrium constants.
- [Solve gas-phase chemical equilibrium](docs/guide/gas-phase-chemical-equilibrium.md): composition at fixed temperature, enthalpy or entropy, and pressure.
- [Calculate adiabatic flame temperature](docs/guide/adiabatic-flame-temperature.md): constant pressure or volume, with specified products. Use HP equilibrium for dissociation.
- [Calculate ideal rocket performance](docs/guide/ideal-rocket-performance.md): constant gamma, frozen composition or shifting equilibrium.

## Find a function

This table follows the free-function re-exports in [the crate root](src/lib.rs).
Contracts, formulas, input checks, and citations are in [the specs](spec/).
With amounts in mol, `n` denotes species moles, `b` element moles, and `nu` signed reaction coefficients.
Mixture `H/R` and `U/R` are in mol K; `Cp/R` and `S/R` are in mol. Other amount bases scale these totals accordingly.
Species `cp/R`, `h/(RT)`, `s/R`, and `g/(RT)` are dimensionless molar values.
`p_ratio` is pressure divided by the species reference pressure; all pressure and area ratios are dimensionless.
Molar masses are in kg/mol, temperatures in K, and `r_specific` in J/(kg K).

| Function | Returns or writes (units) | Main inputs (units) | Note |
|---|---|---|---|
| `solve_dense` | Solution in `b` (units set by matrix and RHS); `()` | Order (count), matrix `a`, RHS `b` | In-place Gaussian elimination with partial pivoting; overwrites both slices. |
| `mixture_cp_r` | Heat capacity `Cp/R` (mol) | Species, `n` (mol), `t` (K) | Sum at fixed composition. |
| `mixture_h_r` | Enthalpy `H/R` (mol K) | Species, `n` (mol), `t` (K) | Sum of species enthalpies. |
| `mixture_s_r` | Entropy `S/R` (mol) | Species, `n` (mol), `t` (K), `p_ratio` | Includes ideal mixing and pressure terms. |
| `temperature_from_enthalpy` | Temperature (K) | Species, `n` (mol), `h_r` (mol K) | Fixed composition; Illinois regula falsi on the common data range. |
| `temperature_from_entropy` | Temperature (K) | Species, `n` (mol), `s_r` (mol), `p_ratio` | Fixed composition; includes mixing entropy. |
| `equilibrium_hp` | `Equilibrium`: temperature (K), total moles (mol), iteration count | `System`, `h_r` (mol K), `p_ratio`, options, `n`, work | Writes equilibrium moles; temperature root around TP solves. |
| `equilibrium_sp` | `Equilibrium`: temperature (K), total moles (mol), iteration count | `System`, `s_r` (mol), `p_ratio`, options, `n`, work | Writes equilibrium moles at fixed entropy and pressure. |
| `equilibrium_tp` | `Equilibrium`: temperature (K), total moles (mol), iteration count | `System`, `t` (K), `p_ratio`, options, `n`, work | Gordon-McBride iteration in log moles; writes composition to `n`. |
| `equilibrium_work_len` | Workspace length (scalar count) | Element and species counts | Allocate caller work slices before solving. |
| `explosion_pressure_ratio` | Closed-vessel final/initial pressure ratio | Reactant and product `n` (mol), temperatures (K) | Ideal-gas relation at fixed volume. |
| `flame_temperature_hp` | Adiabatic flame temperature (K) | Species, reactant and product `n` (mol), reactant temperature (K) | Specified products at constant pressure; caller preserves element balance. |
| `flame_temperature_uv` | Adiabatic flame temperature (K) | Species, reactant and product `n` (mol), reactant temperature (K) | Specified products at constant volume. |
| `mixture_u_r` | Internal energy `U/R` (mol K) | Species, `n` (mol), `t` (K) | `H/R - sum(n) t`. |
| `element_totals` | Element moles in `b` (mol); `()` | Formula matrix (atom counts), `n` (mol), output `b` | Matrix has one row per element, one column per species. |
| `equivalence_ratio` | Equivalence ratio (dimensionless) | Valences, fuel/oxidizer element amounts per common unit, actual oxidizer/fuel ratio | Stoichiometric ratio divided by actual ratio. |
| `reaction_h_r` | Reaction enthalpy divided by `R` (K for dimensionless `nu`) | Species, `nu`, `t` (K) | Negative `nu` for reactants; multiply by `R` for J/mol of reaction. |
| `reaction_ln_kp` | Natural logarithm of `Kp` (dimensionless) | Species, `nu`, `t` (K) | Pressures use the species reference pressure. |
| `stoichiometric_ratio` | Oxidizer units per fuel unit | Valences, fuel/oxidizer element amounts per common mole or mass unit | Positive fuel valence sum and negative oxidizer sum required. |
| `frozen_gamma` | Heat-capacity ratio (dimensionless) | Species, `n` (mol), `t` (K) | Composition held fixed. |
| `frozen_sound_speed` | Speed of sound (m/s) | Species, `n` (mol), molar masses (kg/mol), `t` (K) | Frozen ideal-gas sound speed. |
| `rocket_frozen` | `Rocket` (field units below) | Species, `n` (mol), molar masses (kg/mol), chamber temperature (K), `pc_pe` | Variable heat capacity; composition held fixed. |
| `area_ratio_from_mach` | Area/throat area (dimensionless) | `gamma`, Mach number | Constant-gamma isentropic relation. |
| `characteristic_velocity` | Characteristic velocity `c*` (m/s) | `gamma`, `r_specific` (J/(kg K)), chamber temperature (K) | Constant-gamma choked nozzle. |
| `exhaust_velocity` | Exhaust velocity (m/s) | `gamma`, `r_specific` (J/(kg K)), chamber temperature (K), `pe_pc` | Isentropic expansion from a chamber at rest. |
| `mach_from_area_ratio` | Mach number (dimensionless) | `gamma`, area/throat area, `supersonic` flag | Select subsonic or supersonic branch. |
| `pressure_ratio_from_mach` | Static/chamber pressure (dimensionless) | `gamma`, Mach number | Constant-gamma isentropic relation. |
| `thrust_coefficient` | Thrust coefficient `Cf` (dimensionless) | `gamma`, `pe_pc`, `pa_pc`, exit/throat area | Includes ambient-pressure correction. |
| `rocket_shifting` | `Rocket` (field units below); exit moles in `n` (mol) | `System`, molar masses (kg/mol), `h_r` (mol K), `pc_ratio`, `pc_pe`, options, `n`, work | HP equilibrium chamber; SP equilibrium throughout expansion. |

`Rocket` contains `t_chamber`, `t_throat`, `t_exit` (K); `velocity_exit`, `cstar`, `isp_vacuum` (m/s);
`pt_pc`, `area_ratio`, `cf` (dimensionless). Vacuum specific impulse here is a velocity, not seconds.
Its `cf` assumes ambient pressure equal to exit pressure.

The root also exports `Nasa7::new` (two intervals) and `Nasa9::new` (one to three intervals),
which construct species from temperature bounds (K) and coefficients with the units of their polynomial terms.
Through `Thermo`, both expose `t_range` (K), `cp_r`, `h_rt`, `s_r`, and `g_rt` (dimensionless).
`System::new` borrows species, the formula matrix, and element totals; accessors are `thermo`, `formula`, `b`, `elements`, and `species`.
`Options::default` supplies tolerance and iteration limits; `Options::validate` checks them.
`Equilibrium::new` and `Rocket::from_array` construct result values. `Float` supplies generic arithmetic and `libm` operations for the two float types.
`GAS_CONSTANT` is in J/(mol K); `VERSION` is the package version string.

## Errors and number types

Fallible computations return `Result<_, Error>`. `Error` is non-exhaustive; include a fallback arm when matching it.
See each function's rustdoc or spec for the exact check order and argument names.

| Error | Trigger and affected operations |
|---|---|
| `InvalidInput { name, reason }` | Nonfinite or domain-invalid arguments, incompatible slice lengths, short work slices, or invalid options. Rocket expansions also reject exit pressures at or above the throat. |
| `OutOfRange { name }` | A species evaluation or supplied temperature lies outside a species data interval. Data are never extrapolated. |
| `NoSolution { reason }` | Temperature inversions or equilibrium searches cannot bracket the requested state in the common data range; stoichiometric ratios have invalid valence signs. |
| `NoConvergence { iterations }` | An iterative solve exhausts its iteration budget. Equilibrium options control tolerance and the per-solve limit. |
| `Singular` | The dense solve finds a zero pivot; this can propagate from an equilibrium Newton solve. |

Temperatures and required pressure ratios must be finite and positive. Mixture moles must match species,
be finite and nonnegative, and have a positive finite sum. Every species is evaluated, including entries with zero moles.
NASA constructors check bounds and coefficients. `System::new` checks species, totals, then matrix dimensions and entries.
Reaction coefficients may be signed. Constant-gamma functions require `gamma > 1`, `0 < pe_pc <= 1`,
`pa_pc >= 0`, positive Mach number, and area ratio at least one where applicable.

Use an `f32` or `f64` suffix on an input to choose the calculation type; use the same type for coefficients, slices, and options.
Both types implement the sealed `Float` trait. No library operation allocates; callers provide mutable output and work slices.
Equilibrium uses `equilibrium_work_len(elements, species)` work values. All-positive finite initial moles request a warm start.

For `no_std`, see [Install](#install).
All transcendental operations use `libm` through `Float`, including when the default `std` feature is enabled.

## Accuracy and validation

[The validation report](docs/validation-report.json) records 39 fixture groups per type: 1,258 rows for `f64` and 1,245 for `f32`, including 112 error rows each.
Route O uses mpmath at 40 digits (30 for shifting rockets); route S independently checks the mathematics in mpmath. Route P checks properties such as derivatives, round trips, and element balance.
Route X has 198 `f64` and 190 `f32` rows: numpy dense solves and scipy TP-equilibrium results; other groups use S instead of X.
Report `worst` is error divided by the row's `u * scale`, compared with its bound `k`; it is neither relative error nor a fraction of the full tolerance. The largest values are 1.736 (`f64`) and 2.562 (`f32`), both for Mach inversion.
These checks use synthetic species and row-specific bounds, not measured accuracy for real substances or a comparison with CEA. See [validation design and limits](PLAN.md) and [the replay helper](tests/common/mod.rs).

## Functions

Worst agreement is the maximum fixture error divided by `u * scale`, shown as f64 / f32; compare it with the row bound `k`.

| Item | Gives | Input range | Worst (f64 / f32) |
|---|---|---|---:|
| `Nasa7` | NASA 7-term species data | `t_low > 0`, `t_mid > t_low`, `t_high > t_mid`; evaluation in `[t_low, t_high]` K | 1.523 / 1.037 |
| `Nasa7::new` | Checked species data | Two intervals; finite coefficients | 0.000 / 0.000 |
| `Nasa9` | NASA 9-term species data | 1–3 intervals; positive increasing bounds; evaluation within bounds | 0.917 / 0.781 |
| `Nasa9::new` | Checked species data | 1–3 intervals; finite coefficients | 0.000 / 0.000 |
| `solve_dense` | Solves dense linear system in place | Order `n`; matrix `n*n`, vector `n` | 0.415 / 0.253 |
| `mixture_cp_r` | Mixture heat capacity divided by R | Nonnegative moles with positive sum; valid species temperature | 0.895 / 0.659 |
| `mixture_h_r` | Mixture enthalpy divided by R | Nonnegative moles with positive sum; valid species temperature | 1.503 / 0.596 |
| `mixture_s_r` | Mixture entropy divided by R | Positive pressure ratio; valid species temperature | 0.940 / 1.410 |
| `temperature_from_enthalpy` | Temperature at target enthalpy | Target within enthalpy over common species range | 0.663 / 0.586 |
| `temperature_from_entropy` | Temperature at target entropy | Positive pressure ratio; target within common species range | 0.727 / 0.606 |
| `element_totals` | Element amounts from formula and moles | Finite formula and nonnegative moles | 0.549 / 0.281 |
| `stoichiometric_ratio` | Stoichiometric oxidizer/fuel ratio | Fuel and oxidizer valence sums have opposite signs | 0.488 / 0.252 |
| `equivalence_ratio` | Equivalence ratio | Positive oxidizer ratio; valid valence sums | 0.325 / 0.168 |
| `reaction_h_r` | Reaction enthalpy divided by R | Valid species temperature | 0.439 / 0.592 |
| `reaction_ln_kp` | Natural log of equilibrium constant | Valid species temperature | 0.368 / 0.425 |
| `equilibrium_work_len` | Required work-slice length | Element and species counts | 0.000 / 0.000 |
| `equilibrium_tp` | Equilibrium moles at fixed T and pressure | Common species temperature range; positive pressure ratio | 0.001 / 0.621 |
| `equilibrium_hp` | Equilibrium at fixed enthalpy and pressure | Target within common species temperature range; positive pressure ratio | 0.000 / 0.058 |
| `equilibrium_sp` | Equilibrium at fixed entropy and pressure | Target within common species temperature range; positive pressure ratio | 0.000 / 0.008 |
| `mixture_u_r` | Mixture internal energy divided by R | Valid species temperature; nonnegative moles | 0.012 / 0.038 |
| `flame_temperature_hp` | Constant-pressure flame temperature | Reactant and product states within common range | 0.238 / 0.303 |
| `flame_temperature_uv` | Constant-volume flame temperature | Reactant and product states within common range | 0.302 / 0.259 |
| `explosion_pressure_ratio` | Closed-vessel pressure ratio | Positive product temperature; valid reactants and products | 0.221 / 0.171 |
| `characteristic_velocity` | Ideal rocket characteristic velocity | `gamma > 1`, positive gas constant and chamber temperature | 0.844 / 0.685 |
| `area_ratio_from_mach` | Area ratio from Mach number | `gamma > 1`, `mach >= 1` | 0.985 / 0.591 |
| `pressure_ratio_from_mach` | Pressure ratio from Mach number | `gamma > 1`, `mach >= 1` | 0.406 / 0.768 |
| `mach_from_area_ratio` | Mach number from area ratio | `gamma > 1`, `area_ratio >= 1`; selected branch | 1.736 / 2.562 |
| `exhaust_velocity` | Ideal exhaust velocity | `gamma > 1`, positive gas constant and temperature, `0 < pe_pc <= 1` | 0.372 / 0.267 |
| `thrust_coefficient` | Ideal thrust coefficient | `gamma > 1`, `0 < pe_pc <= 1`, nonnegative ambient ratio and area | 0.586 / 0.447 |
| `frozen_gamma` | Frozen heat-capacity ratio | Nonnegative moles with positive sum; valid species temperature | 0.000 / 0.012 |
| `frozen_sound_speed` | Frozen sound speed | Positive molar masses; valid species temperature | 0.010 / 0.015 |
| `rocket_frozen` | Frozen rocket performance | Common species temperature range; positive chamber pressure ratio | 0.047 / 0.143 |
| `rocket_shifting` | Shifting-equilibrium rocket performance | Equilibrium chamber and expansion states in common species range | 0.421 / 0.647 |

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python. Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over the Rust core, with 83 exported functions for C. Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

The PyPI package `pyrmathcombustion` (source `python/pyrmathcombustion`) uses ctypes to call the C library.
For JavaScript, use the npm package. See [docs/wasm.md](docs/wasm.md).

```sh
npm install @ricemath/combustion
```

See [docs/python.md](docs/python.md) for setup, the API, threads and a checked example.

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module with a JavaScript wrapper for WebAssembly and JavaScript. Install it from npm with `npm install @ricemath/combustion`. Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go. Status: complete, not yet published. After the first tag `go/v0.1.1`, install it with `go get ricemath.com/combustion@latest`. Documentation: https://pkg.go.dev/ricemath.com/combustion. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl. Status: complete, not yet published. The Perl binding uses FFI::Platypus over the C library. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office add-in over the WebAssembly module for Excel (Office add-in). Status: partial. See [docs/excel.md](docs/excel.md).
NASA 9-term species records are not available in this add-in.

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (XLL add-in). Status: partial. See [docs/excel-xll.md](docs/excel-xll.md).
NASA 9-term species records are not available in this add-in.

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave. Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specs](spec/) record every method citation below as `read: none`, `locator: missing`:

- Gordon, S. and McBride, B. J. (1994), *Computer Program for Calculation of Complex Chemical Equilibrium Compositions and Applications, I. Analysis*, NASA RP-1311: species polynomials, ideal-gas mixtures, Gibbs equilibrium, and rocket performance.
- McBride, B. J., Zehe, M. J. and Gordon, S. (2002), *NASA Glenn Coefficients for Calculating Thermodynamic Properties of Individual Species*, NASA TP-2002-211556: NASA 9-term form.
- Turns, S. R., *An Introduction to Combustion*: flame temperature, stoichiometry, and equilibrium constants.
- Sutton, G. P. and Biblarz, O., *Rocket Propulsion Elements*: ideal rocket relations.
- Golub, G. H. and Van Loan, C. F., *Matrix Computations*: Gaussian elimination with partial pivoting.

[Provenance](PROVENANCE.md) records mpmath, numpy, and scipy as validation tools; their source code was not read or ported.
The formulas and the Rust code were written from the mathematics. The crate contains no upstream equilibrium code and no species database.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml). See [NOTICE](NOTICE) for provenance notices.
