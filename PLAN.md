# PLAN: ricemath-combustion

Status 2026-12-01: release 0.1 prepared (all rows done); nothing is published. The rows below are
drafted for the SkyBuild project of this repository; a row key is written here by its tail (the
service adds the project prefix `COMBUST-`). Plan source: the owner's `ricemathplan` directory
(domains/thermo-thermo-chem.md row THERMO-8; 08-owner-decisions.md; 14-citations-and-validation.md;
29-lint-standard-and-refactory.md).

## Scope of release 0.1

Combustion thermochemistry of ideal-gas mixtures for `f32` and `f64`:

- Species data in the NASA 7-term form (`Nasa7`, seed) and the NASA 9-term form (`Nasa9`), both
  behind the trait `Thermo` (`cp/R`, `h/(R t)`, `s/R`, `g/(R t)`). The caller gives the
  coefficients.
- Mixtures of a fixed composition: `Cp`, `H`, `S` (with the mixing term), `U`, and the temperature
  at a given enthalpy or entropy (seed).
- Element totals, the stoichiometric ratio and the equivalence ratio by element valences, the
  enthalpy and `ln Kp` of a reaction.
- Gas-phase chemical equilibrium by Gibbs-energy minimization (the Gordon-McBride iteration in
  `ln n`) at fixed `(T, p)`, `(H, p)` and `(S, p)`.
- Adiabatic flame temperatures with a given product composition (constant pressure and constant
  volume) and the closed-vessel pressure ratio; with dissociation through `equilibrium_hp`.
- Ideal rocket performance: the constant-gamma relations (`c*`, `Cf`, exhaust velocity, area and
  pressure ratios, the Mach number of an area ratio), the frozen expansion with variable heat
  capacity, and the shifting-equilibrium expansion.

Units: temperatures in K; `h_r`, `s_r` and the other `_r` values are divided by the gas constant
`R` (enthalpies in mol K, entropies and heat capacities in mol, for the moles of the caller);
pressures are ratios (`p_ratio` to the reference pressure of the species data, `pe_pc`, `pc_pe` to
the chamber pressure); velocities in m/s with molar masses in kg/mol and
`GAS_CONSTANT = 8.31446261815324` J/(mol K).

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math
through `libm`; `no_std` with the default feature `std`; no allocation (the caller gives the work
memory as slices); no unsafe code; `publish = false` until the owner publishes; dependency `libm`
only, no dev-dependency, no other ricemath crate; lint standard v1 from the first commit.

### Why this crate, after the overlap check (plan row THERMO-8 and the shelf table)

The plan names NASA CEA (Fortran, Apache-2.0) and Cantera (C++ with Python, BSD-3-Clause, large) as
the existing tools, and finds no Rust crate. Their code was not read (no network in the seed
session). This crate is still worth it:
1. It is `no_std`, allocates nothing and builds for a microcontroller target and for WebAssembly
   later; CEA and Cantera need a Fortran or C++ build and a heap.
2. `f32` and `f64` through one generic API, bit-identical on every platform (all math through
   `libm`).
3. Every function is pinned to a stated method with mpmath fixtures, an independent route S and
   scipy values (plan file 14), on synthetic data that anyone may copy.
4. A small API (slices and a trait for the species data) suits bindings (C ABI, WebAssembly,
   Python) and calculator pages of later releases.
5. Provenance is clean: no code ported, no data file of unchecked terms in the crate.
Stop point: if the owner finds that a maintained Rust crate covers Gibbs equilibrium and rocket
performance with `no_std` and fixtures, this crate stays at the scope above.

### Adjustments to the plan row THERMO-8 (2026-12-01; the owner can change each one)

1. Size: the plan row says L. Release 0.1 is the gas-phase core in 8 function rows of size m.
2. No species data in 0.1. The plan row says "its thermo data (check data terms)": the terms of
   the NASA data files were not checked (WAVE7 rule: data are caller inputs unless the licence is
   recorded from a source that was read). The caller gives the coefficients; the fixtures use
   synthetic species (elements X, Y, Z; `tests/fixtures/species.tsv`).
3. No condensed species, no ions and no transport properties in 0.1 (later releases).
4. The rocket performance is the infinite-area-chamber model (the chamber at rest). The throat is
   the maximum of the mass flux over the pressure, found by golden-section search; this avoids the
   equilibrium speed of sound (its derivatives) and gives the sonic point for frozen flow.
5. `equilibrium_hp` and `equilibrium_sp` wrap `equilibrium_tp` in a root search on the temperature
   (with warm starts), not the combined Newton system with `d ln T` of the Gordon-McBride report;
   the result is the same state.
6. The equivalence ratio uses the valence sums of the fuel and of the oxidizer separately
   (`-vf / vo`); a mixed propellant that has both signs in one part is not in 0.1.
7. Added: `solve_dense` (public; the Newton systems need it) and `System` (the species, formula
   matrix and element totals of an equilibrium problem).

## Design points

| # | Point |
|---|---|
| D1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants and the `libm` operations the functions need (`abs`, `sqrt`, `cbrt`, `powf`, `exp`, `exp_m1`, `ln`, `ln_1p`), `from_f64`, `to_f64`. |
| D2 | `Thermo<T>` (`src/thermo.rs`): `t_range`, `cp_r`, `h_rt`, `s_r`, `g_rt`; each checks `t` (`InvalidInput "t"`, `OutOfRange "t"`). Every mixture, equilibrium and rocket function takes `&[S]` with `S: Thermo<T>`. `GAS_CONSTANT` in J/(mol K). |
| D3 | `Error` (one `#[non_exhaustive]` enum): `InvalidInput { name, reason }`, `OutOfRange { name }` (a temperature outside the data of a species: no extrapolation), `NoSolution { reason }`, `NoConvergence { iterations }`, `Singular`. Inputs are checked first, in the order that each stub doc gives. |
| D4 | `System<'a, T, S>` (`src/system.rs`): the species data, the formula matrix row by row (`formula[i * species + j]`) and the element totals `b`; `System::new` checks `thermo`, `b`, `formula` in that order. |
| D5 | `Options<T>` (`src/options.rs`): `tol` (default `sqrt(EPSILON)`), `max_iter` (default 200), `validate()`. |
| D6 | Results (`src/outcome.rs`): `Equilibrium<T> { t, n_total, iterations }` (the moles go to the caller slice `n`); `Rocket<T> { t_chamber, t_throat, pt_pc, t_exit, velocity_exit, area_ratio, cstar, cf, isp_vacuum }`. |
| D7 | Species polynomials: Horner's rule with the divided coefficients computed in the type; `g/(R t)` in one combined form (not `h - s` of two calls). A shared interval bound takes the lower interval. |
| D8 | `solve_dense`: Gaussian elimination with partial pivoting (first largest pivot), in place; `Singular` at a zero pivot. |
| D9 | The private root solver (`src/solver.rs`): the Illinois form of regula falsi on a bracket, stop at `|b - a| <= 4 eps max(|a|, |b|)`, 200 iterations. Used by the seed inversions and by the rows. |
| D10 | Mixture sums: one plain accumulation in species order; the mixing term only for `n_j > 0`; every species function is called (so a temperature outside any species range is an error). |
| D11 | `equilibrium_tp`: the Gordon-McBride iteration in `ln n_j` and `ln n` with the element potentials, the step factor rule and the stop rule of the stub doc; work `(e + 1)(e + 2) + 2 s`; a warm start from a caller `n` with all values greater than 0. |
| D12 | `equilibrium_hp` / `equilibrium_sp`: the root in `t` of `H(n_eq(t), t) - h_r` (or `S`), on the common temperature range of the species, then one more solve at the root. |
| D13 | Flame temperatures: the root of `H_products(t) - H_reactants(t_reactants)` (or the `U` form) on the common range. |
| D14 | Constant-gamma rocket relations in stable forms with `ln_1p((gamma - 1) / 2)` and `exp_m1` (no cancellation for `gamma` near 1 or `pe_pc` near 1); the Mach number of an area ratio by the root solver on `ln` of the area ratio. |
| D15 | Frozen expansion: the state at `p / p_c` from `temperature_from_entropy`; the throat at the maximum of the mass flux (`max_flux`, golden-section search on `[0.25, 0.95]`, stop at `sqrt(eps)`); `c* = N R T_t / (p_t m u_t)`. |
| D16 | Shifting expansion: the chamber from `equilibrium_hp`, each state from `equilibrium_sp` at the chamber entropy, the throat from `max_flux`. |
| D17 | Accuracy. Each fixture row holds its bound `|y - o| <= k u scale` (rules in the fixture header). Closed forms (unit eps): `k = 32` (16 for the dense solve per order, for sums and ratios) times the rounding scale (the sum of the absolute terms) or the condition scale (`|o| + sum |a_i do/da_i|`). Iterative results (unit tol): `1e-9 |o| + 1e-12 n_total` in f64, `2e-3 |o| + 1e-6 n_total` in f32; the throat fields `t_throat` and `pt_pc`: `1e-6 |o|` (f64), `1e-2 |o|` (f32). |

The functions are free functions (and the `Thermo` methods), one public module per row, declared in
the seed. Only the seed items are re-exported at the crate root now; the report row adds the other
re-exports, so no function row edits `src/lib.rs`.

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. Each spec cites the
report or book of its method with `read: none` and no locator (Gordon and McBride, NASA RP-1311;
McBride, Zehe and Gordon, NASA TP-2002-211556; Turns; Sutton and Biblarz; Golub and Van Loan). No
code of NASA CEA, Cantera or another program was read or copied (`PROVENANCE.md`).

| Route | What | Where |
|---|---|---|
| O | mpmath 1.4.1 at 40 digits (30 for `rocket_shifting`): the closed forms; `mpmath.lu_solve`; the element-potential equations solved by `mpmath.findroot`; the roots in `t` by `findroot`; the throat by `findroot` of the slope of the mass flux | `tools/oracle/formulas.py`, the `o` column |
| S | Independent mpmath calculations: the species values at the interval start plus `mpmath.quad` of `cp` and `cp/t`; Cramer's rule; the Gordon-McBride iteration; bisection in `t`; the sonic-state and mass-flux forms of the rocket relations; golden-section search for the throat. The generator stops when O and S differ (largest relative difference 1.6e-37; throat fields 1e-9) | the generator only |
| X | `numpy.linalg.solve` (dense solve) and `scipy.optimize.root` (lm) of the element-potential equations in log form (equilibrium), float64; an `x` farther than 1e-6 `|o|` is dropped | the `x` column |
| P | Properties in the test files: derivatives of the polynomials, interval continuity, scaling with the moles, round trips of the inversions, element balance, f32 against f64, the error rows | the test files |

Route X coverage (kept values): `solve_dense` 20 of 20 (f64), `equilibrium_tp` 178 of 178 mole rows
(f64) and 172 of 178 (f32). No independent package for the other functions is installed (Cantera and CEA
are not on the machine; `fluids`, `ht` and the other packages of the oracle environment have no
equilibrium or species-polynomial function for caller data): route S stands for route X there.

Fixtures: `tests/fixtures/cases.tsv` (1258 rows, 112 of them error rows) and `cases_f32.tsv` (1245
rows) for 39 functions; `tests/fixtures/species.tsv` (10 synthetic species: 8 NASA 7-term, 2 NASA
9-term). The generator runs in about 80 seconds.

Hard cases in the fixtures: the species functions at each interval bound and the next value of
the type on both sides; `h = 0` at 298.15 K (a value near 0: the bound uses the rounding scale);
a Hilbert matrix of order 5, a matrix that needs a row swap, a 2 x 2 matrix with an entry 1e-200;
equilibrium at 1000 K (minor species near 1e-14 of the total), at 5000 K (nearly full
dissociation), at `p_ratio` 0.01 and 100, with a trace element (`b = 1e-6`); flame and equilibrium
temperatures from reactants at 298.15 K; `gamma = 1.0001` (the `0/0` limit of the rocket forms),
area ratios 1 and 1.0001 (the Mach number is ill-conditioned near 1: the bound holds the condition
scale `|eps dM/deps|`; at exactly 1 the result is 1 and the bound is `1 + 4 / sqrt(eps)`),
`pe_pc` 1e-4; the f32 file with its own rounded inputs and coefficients.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the
stub functions come from the rules of D17, not from the code of the row; no float mirror of the
stub methods was run in the seed. If a row cannot meet a tolerance with the stated method, the
author does not change the fixture and writes in the commit message: the function, the fixture rows
(case, variant, index), the largest measured error in units of the fixture bound, and the method
used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `nasa7`, `linalg`, `mixture`, oracle, fixtures, stubs, specs, gate | - |
| NASA9-POLYNOMIALS | `nasa9`: `Nasa9::new` and its `Thermo` impl | - |
| REACTION-AND-STOICHIOMETRY | `reaction`: 5 functions | - |
| EQUILIBRIUM-TP | `equilibrium_tp`: `equilibrium_tp`, `equilibrium_work_len` | - |
| FLAME-TEMPERATURE | `flame`: 4 functions | - |
| ROCKET-IDEAL-GAMMA | `rocket_gamma`: 6 functions | - |
| REFLECTED-SHOCK-RS | `reflected_shock`: closed-end normal reflection for one gamma; spec and test `reflected_shock` | - |
| ROCKET-FROZEN | `rocket_frozen`: 3 functions and the crate-internal `max_flux` | - |
| EQUILIBRIUM-HP-SP | `equilibrium_hs`: `equilibrium_hp`, `equilibrium_sp` | EQUILIBRIUM-TP |
| ROCKET-SHIFTING-EQUILIBRIUM | `rocket_shifting`: `rocket_shifting` | EQUILIBRIUM-HP-SP, ROCKET-FROZEN |
| FINITE-AREA-COMBUSTOR-RS | `rocket_finite_area`: equilibrium constant-area combustor and nozzle; independent references and station compositions | ROCKET-SHIFTING-EQUILIBRIUM |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `tests/validation_report.rs`, `docs/validation-report.json` | all rows above |
| C-LIBRARY-1 to -8 | C library (83 functions), header, error details, replay and thread tests, document and example | release 0.1 |
| WASM-1 to -4 | WebAssembly module, JavaScript wrapper, types check, fixture replay, document and Node example | C-LIBRARY-1 to -8 |
| PYTHON-1 to -4 | Unpublished ctypes package, fixture replay, thread tests, document and checked example | C-LIBRARY-1 to -8 |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |

Each function row edits only its own module file and spec file and creates its own test file, so
the six rows without a dependency run in parallel without conflicts.

## Later (not 0.1)

Fixed-temperature condensed phase selection and ideal-gas ions are implemented in the
`equilibrium_condensed` and `equilibrium_ions` modules. Assigned-enthalpy/entropy phase
solves and simultaneous condensed-ion mixtures remain later work (see X67).

Chapman-Jouguet detonations and shocks, oblique shocks (covered by `ricemath-fluid-compressible`), transport
properties, chemical kinetics, a species data set (after a licence check of the data source and an
owner decision), units, the Python package (its own repository), calculator pages, a C ABI and
other languages, the platform matrix.

## Not measured or not done in the seed

- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed
  tests prove that the oracle values meet them and that broken values fail
  (`tests/replay_guard.rs`). No float mirror of the stub methods was run, so the bounds of the
  iterative functions are set by rule (D17), not measured.
- The species data are synthetic; no comparison with the CEA program or with published tables.
- The step-factor constants of the equilibrium iteration (`ln(1e-8)`, `9.2103404`, the factors 2
  and 5) are written from memory of the method, not read from the report (`read: none`).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain
  build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
