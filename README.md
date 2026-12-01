# ricemath-combustion

Compute ideal-gas combustion thermochemistry and rocket performance in Rust for engineering and science with NASA 7-term and 9-term polynomials, Gordon-McBride Gibbs-energy minimization, and isentropic nozzle relations.

The caller supplies species coefficients and composition; this crate includes no species database.
All function modules are implemented. The package is unpublished (`publish = false`).
The model covers gas-phase equilibrium, fixed-composition flames, and ideal rocket expansion from a chamber at rest.
It excludes condensed phases, ions, transport properties, and chemical kinetics. See [release scope](PLAN.md).

## What you can compute

These guide paths are reserved for the next documentation rows; the pages are not present yet.

- [Evaluate NASA species polynomials](docs/guide/nasa-species-polynomials.md): heat capacity, enthalpy, entropy, and Gibbs energy.
- [Compute mixture properties and temperature](docs/guide/mixture-properties-and-temperature.md): fixed-composition sums and enthalpy or entropy inversions.
- [Compute reaction enthalpy and stoichiometry](docs/guide/reaction-enthalpy-and-stoichiometry.md): element totals, oxidizer-to-fuel ratio, equivalence ratio, and equilibrium constants.
- [Solve gas-phase chemical equilibrium](docs/guide/gas-phase-chemical-equilibrium.md): composition at fixed temperature, enthalpy, or entropy and pressure.
- [Compute adiabatic flame temperature](docs/guide/adiabatic-flame-temperature.md): constant pressure or volume, with specified products; use HP equilibrium for dissociation.
- [Compute ideal rocket performance](docs/guide/ideal-rocket-performance.md): constant gamma, frozen composition, or shifting equilibrium.

## Install and compute a mixture temperature

Nothing is published on crates.io yet. For a local checkout, add this dependency to your application's `Cargo.toml` and replace the path:

```toml
[dependencies]
ricemath-combustion = { path = "../ricemath-combustion" }
```

This synthetic example computes enthalpy divided by the gas constant and recovers the temperature.
The coefficients and temperature bounds are illustrative inputs, not data for a real substance.
The block runs in a function returning `Result<(), Error>`; [its test](tests/doc_examples.rs) supplies that wrapper.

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

## Handle errors and choose a float type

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

For `no_std`, set `default-features = false` in the dependency entry above.
All transcendental operations use `libm` through `Float`, including when the default `std` feature is enabled.

## Check accuracy and validation

[The validation report](docs/validation-report.json) records 39 fixture groups per type: 1,258 rows for `f64` and 1,245 for `f32`, including 112 error rows each.
Route O uses mpmath at 40 digits (30 for shifting rockets); route S independently checks the mathematics in mpmath. Route P checks properties such as derivatives, round trips, and element balance.
Route X has 198 `f64` and 190 `f32` rows: numpy dense solves and scipy TP-equilibrium results; other groups use S instead of X.
Report `worst` is error divided by the row's `u * scale`, compared with its bound `k`; it is neither relative error nor a fraction of the full tolerance. The largest values are 1.736 (`f64`) and 2.562 (`f32`), both for Mach inversion.
These checks use synthetic species and row-specific bounds, not measured accuracy for real substances or a comparison with CEA. See [validation design and limits](PLAN.md) and [the replay helper](tests/common/mod.rs).

## Citations and licence

The [specs](spec/) record every method citation below as `read: none`, `locator: missing`:

- Gordon, S. and McBride, B. J. (1994), *Computer Program for Calculation of Complex Chemical Equilibrium Compositions and Applications, I. Analysis*, NASA RP-1311: species polynomials, ideal-gas mixtures, Gibbs equilibrium, and rocket performance.
- McBride, B. J., Zehe, M. J. and Gordon, S. (2002), *NASA Glenn Coefficients for Calculating Thermodynamic Properties of Individual Species*, NASA TP-2002-211556: NASA 9-term form.
- Turns, S. R., *An Introduction to Combustion*: flame temperature, stoichiometry, and equilibrium constants.
- Sutton, G. P. and Biblarz, O., *Rocket Propulsion Elements*: ideal rocket relations.
- Golub, G. H. and Van Loan, C. F., *Matrix Computations*: Gaussian elimination with partial pivoting.

[Provenance](PROVENANCE.md) records mpmath, numpy, and scipy as validation tools; their source code was not read or ported.
The formulas and Rust implementation were written from the mathematics. No upstream equilibrium code or species database is bundled.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml). See [NOTICE](NOTICE) for provenance notices.
