# Release notes

- Add reflected-shock and finite-area C exports and Java methods in both precisions; extend the MATLAB and R header generators.

## Unreleased

<!-- parts -->
- CI: the GitHub check runs with corrected tool versions.

- Gate: a review (`SKYBUILD_REVIEW_BASE` set to the base commit) runs only the steps of the languages that the change touches (`tools/gate_scope.py`); a failing step of that shorter gate makes the whole gate run. The merge gate runs every step, as before.

- Rust: the AVX2 kernels of the feature `simd` now hold the full loop in one `target_feature` function for each float type. The batch is 2 to 5 times faster than the scalar loop (it was slower). Results keep the bits of the scalar function. See `docs/benchmarks.md`.
- Perl: `perl/LICENSE` has the full text of the Apache Licence 2.0 (in place of the pointer to the web address) and the full MIT text; `perl/t/21-dist.t` checks both.
- Pages for Kotlin, PHP, Swift and Visual Basic say that the package is in preparation; the Languages line links to them, and `tools/gate.sh` has a step for each.
- The C shared library now records its own name, not the build folder, so a program linked with it starts on another Mac or Linux machine.
- Gate: the Ada build test allows 30 minutes (was 300 seconds), so a busy machine no longer stops it; the two stand-in script tests allow 60 seconds. When the limit stops the child, the assert says "stopped after 1800 seconds". No test is removed and no check is weaker.
- Release: each wheel job stages `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` into `python/` before `maturin build` (`tools/python/stage_licences.sh`) and checks its wheels before the upload (`tools/python/check_wheel_licences.py`). The gate uses both scripts.
- Licence: `NOTICE` has the licence text of each crate that a compiled package contains (`tools/third_party_notices.py --write`; the gate runs `--check`). `libm` is MIT only, and the first part of `NOTICE` says so. The wheel carries `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`; the npm package and the C archive carry the same `NOTICE`.
- Gate: a test with a gnatcheck stub that exits 1 and writes a report file checks that the Ada gnatcheck step stops and prints the finding as `file:line:column: text`.
- Ada: five long subprograms (`Equilibrium_Condensed_TP`, the Newton `Solve`, `Solve_Dense`, `Rocket_Finite_Area_With_Options`, `Rocket_Shifting`) are split into private helpers with the same calculations in the same order, so gnatcheck reports no cyclomatic complexity finding; no result or public name changes.
- Package: the crate package holds only the tests of functions, so `cargo test` in the downloaded crate is green; the gate and the platform run (release-ci) test the unpacked package, and the tests of the repository itself run from the repository.
- Rust API change (for release 0.2.0; the package version does not change): `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are the shared types of `ricemath_core::measured`, which the ricemath libraries share; `Fraction` is exported too. `Measured::new` gives `num_core::measured::UncertainError`; the error of this library has `From` for it, with the same texts. The library now depends on `ricemath-core` (alias `num_core`), the checked copy in `vendor/generated/num-core/` until version 0.1.3 is published. New `tools/check_core_snapshot.py` in the gate.
- CI: the GitHub `gate` workflow runs for pushes to `main`, `dev-*` and `release/**`, for tags and for pull requests only; task branches are gated on the developer's machine before merge, and superseded runs of a branch are cancelled.
- Python: the uncertain form of `falloff_rate_troe` and `falloff_rate_sri` (the same names take measured numbers, one input per real rate constant and parameter; the 32-bit forms too), tested against the plain calls and the bad-std_dev error.
- COBOL: forms with an uncertainty of `falloff_rate_troe` (`RM-FALLOFF-RATE-TROE-U`, `RM-FALLOFF-RATE-TROE-U-HAS-T2` is always 1) and `falloff_rate_sri` (`RM-FALLOFF-RATE-SRI-U`) call the C `_propagate` functions directly; replayed in `cobol/test/check_uncertain.cob`. `tests/cobol_uncertain_coverage.rs` fails when a double uncertain form of the C header has no COBOL group or replay branch. Single-precision (`_f32`) forms are not in COBOL, which has COMP-2 only.
- Go and JavaScript: forms with an uncertainty of `falloff_rate_troe` and `falloff_rate_sri` (`FalloffRateTroeU`, `FalloffRateTroePropagate`, `FalloffRateSriU`, `FalloffRateSriPropagate`; in JavaScript pass `{ value, stdDev }`). Ada and Fortran: the same forms with an uncertainty (`Falloff_Rate_Troe`, `Falloff_Rate_Sri` in `Ricemath_Combustion_Uncertain`; the generic names in the Fortran uncertain module). Ada: `Flame_Temperature_HP_Loss` and `Preheat_Temperature_HP`. Ada: `Equilibrium_Derivatives` and `Equilibrium_Sound_Speed` (package `Ricemath_Combustion_Equilibrium_Derivatives`). Ada: `Equilibrium_Newton_TP`, `Equilibrium_Newton_HP`, `Equilibrium_Newton_SP` and `Equilibrium_Newton_Work_Len` (package `Ricemath_Combustion_Equilibrium_Newton`). Ada: `Equilibrium_Condensed_TP` and `Equilibrium_Condensed_Work_Len` (package `Ricemath_Combustion_Equilibrium_Condensed`).
- C: `_u` and `_propagate` forms (f64 and f32) of `falloff_rate_troe` (with a `has_t2` flag) and `falloff_rate_sri`; the gate now checks that each in-scope function of `docs/uncertainty-scope.md` has both forms in the C header.
- Python: the workflow `wheels.yml` builds a source package (artifact `extra-sdist`, no built C library inside) and wheels for free-threaded Python 3.14t (artifacts `extra-freethreaded-*`); neither goes to PyPI yet.
- COBOL: tests and page for `element_totals`, `stoichiometric_ratio`, `equivalence_ratio`, `falloff_rate_troe` and `falloff_rate_sri`; the gate now builds and runs all tests of `cobol/` and fails when `cobc` is missing. The functions that need a thermo callback are named on the page as not offered.
- Ada: `Frozen_Gamma`, `Frozen_Sound_Speed` and `Rocket_Frozen` (package `Ricemath_Combustion_Rocket_Frozen`), replayed against the reference rows in both precisions. Ada also has `Rocket_Shifting` (package `Ricemath_Combustion_Rocket_Shifting`) with the same replay. Ada now has `Rocket_Finite_Area` and `Rocket_Finite_Area_With_Options` (package `Ricemath_Combustion_Rocket_Finite_Area`), replayed against the 20 rows of `tests/data/rocket_finite_area.tsv` and `_f32.tsv`. `tools/check_ada_coverage.py` (in the gate) compares the Rust equilibrium, flame and rocket functions with Ada and fails for a missing function without a reason; the Ada equilibrium_newton, equilibrium_derivatives, equilibrium_sound_speed, equilibrium_ions, equilibrium_condensed and flame_temperature_hp_loss functions are listed there as not yet written.
- C release: add the archive for Windows on ARM64 and the x86-64-v3 and x86-64-v4 archives for Linux and Windows (replayed against the baseline results).

- C#: `Measured` overloads and `...Propagate` methods (spans and a correlation matrix) of the in-scope functions, with the types `Measured` and `Uncertain` and the error kinds BadStdDev, BadCorrelation and Unavailable. Plain calls do not change. `FalloffRateTroe` and `FalloffRateSri` wait for a C `_propagate` function.
- Ada, Fortran and COBOL accept numbers with an uncertainty (same names in Ada and Fortran; entries ending in -U in COBOL). Plain calls do not change.
- Excel add-in and XLL: 13 functions with the suffix `_U` (`ARRHENIUS_RATE_U`, `CJ_DETONATION_U`, `NORMAL_SHOCK_U` and others) take the inputs of the plain function, then one standard deviation for each input, and give a row of value, std_dev and note for each output. Existing formulas do not change. `FALLOFF_RATE_TROE` and `FALLOFF_RATE_SRI` have no `_U` twin yet.

- C#: NuGet package `RiceMath.Combustion` with the C library for linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64 (win-arm64 is not built), and the workflow `.github/workflows/nuget.yml`. The gate packs for its own platform and replays the C# tests from the package.

- Java: `Measured` overloads and `...Propagate` methods of the in-scope functions, with the types `Measured` and `Uncertain` and the error kinds BAD_STD_DEV, BAD_CORRELATION and UNAVAILABLE.

- Perl: page and POD sections for reflected_shock, equilibrium_sound_speed, equilibrium_derivatives, equilibrium_newton_tp/hp/sp, equilibrium_condensed_tp, equilibrium_ions_tp, rocket_finite_area and rocket_finite_area_with_options (both precisions), with the example output of each.
- COBOL: a C pointer shim (`cobol/shim/rm_cobol_shim.c`) offers the nine functions that take a struct by value. Fortran: reference-table test for the Newton, derivatives, sound speed and finite-area functions.

- Excel XLL: add the user-page rows and output notes for the Newton equilibrium, derivatives, sound speed, condensed, ions, reflected-shock and finite-area functions that the add-in already registers.
- Python and R: the in-scope functions accept numbers with an uncertainty under the same name (Python: objects with `nominal` and `std_dev`; R: the S3 class `uncertain`), with `NearLimitWarning` / a `ricemath_near_limit` warning and an `unavailable` map. Plain calls do not change. `falloff_rate_troe` and `falloff_rate_sri` wait for a C `_propagate` function.
- Go: uncertain forms (`...U` and `...Propagate`) of the in-scope functions, with the type `Measured`.
- Go: native `ReflectedShock`, `RocketFiniteArea` and `RocketFiniteAreaWithOptions`, with reference replay. Ada functions for these and for the Newton, derivative, condensed and ion equilibrium calls are not written yet.
- Fortran: bindings for equilibrium_condensed_tp, equilibrium_derivatives, equilibrium_ions_tp, equilibrium_newton_tp/hp/sp, equilibrium_sound_speed, reflected_shock, rocket_finite_area and rocket_finite_area_with_options. COBOL: reflected_shock; the others need a struct by value and are named in cobol/README.md.
- WebAssembly, JavaScript and the Excel add-in: equilibrium_condensed_tp, equilibrium_derivatives, equilibrium_ions_tp, equilibrium_newton_tp/hp/sp, equilibrium_sound_speed, reflected_shock, rocket_finite_area and rocket_finite_area_with_options, tested against the reference tables.

- Correct R and MATLAB equilibrium workspace allocation and MATLAB sound-speed output; add C, Java, R and MATLAB reference/error coverage and checked native examples.

- Go: native combined Newton equilibrium, condensed phases, ions, equilibrium derivatives and sound speed, with independent reference replay.
- Ada: new function `CJ_Detonation` in `Ricemath_Combustion_Flame`. It gives the Chapman-Jouguet detonation state as the record `CJ_Values` for `Float` and `Long_Float`, with the checks and errors of the Rust function `cj_detonation`.
- Rust: fixed-temperature condensed-phase selection and ideal-gas ions with caller-supplied electron data and charge balance.
- Add Rust equilibrium finite-area combustor and nozzle performance with injector/end states and independent reference tests.

- Rust: combined Newton equilibrium with the temperature in the system (`equilibrium_newton_tp`, `_hp`, `_sp`) and equilibrium `cp`, gamma_s and sound speed (`equilibrium_derivatives`, `equilibrium_sound_speed`).
- Rust: `reflected_shock` gives the reflected Mach number and pressure, density and temperature ratios for a normal shock reflected from a closed end, for one gamma. No existing API or calculation changed.

## Rust 0.1.2 and Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- Rust: new module `batch` with `nasa7_cp_r_batch` and `nasa7_h_rt_batch`. Each one computes the heat capacity or the enthalpy of one species for many temperatures in one call. Each result has the same bits as the function for one temperature, or its error.
- Rust: if `t` and `out` have different lengths, a batch call gives `BatchError::LengthMismatch` and writes nothing. `batch_kernel` gives the name of the code that the batch functions use.
- Rust: the opt-in feature `simd` lets the batch functions use AVX2 processor steps. The default build does not use it and has no unsafe code.
- Python: no change to the functions or their results.

## JavaScript and TypeScript 0.1.1 (2026-12-12)

- The npm package `@ricemath/combustion` is available. It runs the library as a WebAssembly module and has TypeScript types.
- The page `docs/wasm.md` has an example that you can run with Node.

## Python 0.1.1 (2026-12-11)

- The PyPI package `pyrmathcombustion` is available.
- The page `docs/python.md` has an example that you can run.

## Rust 0.1.1 (2026-12-08)

- Maintenance release of the crate.

## Rust 0.1.0 (2026-12-07)

First release of the crate `ricemath-combustion` on crates.io. It has:

- Species data: `Nasa7` (7-term) and `Nasa9` (9-term) heat data, and `System` for equilibrium problems. The crate holds no species data. You supply it.
- Mixture functions: `mixture_cp_r`, `mixture_h_r`, `mixture_s_r`, `temperature_from_enthalpy` and `temperature_from_entropy`.
- Reactions: `element_totals`, `stoichiometric_ratio`, `equivalence_ratio`, `reaction_h_r` and `reaction_ln_kp`.
- Equilibrium: `equilibrium_tp` (fixed temperature and pressure), `equilibrium_hp` (fixed enthalpy and pressure) and `equilibrium_sp` (fixed entropy and pressure).
- Flames: `mixture_u_r`, `flame_temperature_hp`, `flame_temperature_uv` and `explosion_pressure_ratio`.
- Rockets: `characteristic_velocity`, `thrust_coefficient`, `exhaust_velocity`, `area_ratio_from_mach`, `pressure_ratio_from_mach`, `mach_from_area_ratio`, `frozen_gamma`, `frozen_sound_speed`, `rocket_frozen` and `rocket_shifting`.
- Both `f32` and `f64` numbers work.

## Not yet in a registry

These parts are in the repository. Build them from a checkout. They have no release yet.

- Go: see `docs/go.md`.
- C: 83 functions and a header; see `docs/c-api.md`.
- Perl, MATLAB and Octave, and Excel: see `docs/perl.md`, `docs/matlab.md` and `docs/excel.md`.
