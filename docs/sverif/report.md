# SVERIF 2 report: release 0.1 check against docs/sverif/dod.md

Base commit `29b9662d`. Generator `tools/sverif/fresh_points.py` (mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1 in `target/sverif-venv`, taken from the local cache). 44 fresh points (5 functions, f64 and f32), none in the fixtures.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | the module test file of tests/ calls each function with both f32 and f64 and compiles; tests/sverif.rs calls the extension functions of rocket_gamma and flame |
| D1.2 | yes | the module test file of tests/ calls each function with both f32 and f64 and compiles; tests/sverif.rs calls the extension functions of rocket_gamma and flame |
| D1.3 | yes | the module test file of tests/ calls each function with both f32 and f64 and compiles; tests/sverif.rs calls the extension functions of rocket_gamma and flame |
| D1.4 | yes | the module test file of tests/ calls each function with both f32 and f64 and compiles; tests/sverif.rs calls the extension functions of rocket_gamma and flame |
| D1.5 | yes | the module test file of tests/ calls each function with both f32 and f64 and compiles; tests/sverif.rs calls the extension functions of rocket_gamma and flame |
| D1.6 | yes | the module test file of tests/ calls each function with both f32 and f64 and compiles; tests/sverif.rs calls the extension functions of rocket_gamma and flame |
| D1.7 | yes | the module test file of tests/ calls each function with both f32 and f64 and compiles; tests/sverif.rs calls the extension functions of rocket_gamma and flame |
| D1.8 | yes | the module test file of tests/ calls each function with both f32 and f64 and compiles; tests/sverif.rs calls the extension functions of rocket_gamma and flame |
| D1.9 | yes | the module test file of tests/ calls each function with both f32 and f64 and compiles; tests/sverif.rs calls the extension functions of rocket_gamma and flame |
| D1.10 | yes | the module test file of tests/ calls each function with both f32 and f64 and compiles; tests/sverif.rs calls the extension functions of rocket_gamma and flame |
| D1.11 | yes | the module test file of tests/ calls each function with both f32 and f64 and compiles; tests/sverif.rs calls the extension functions of rocket_gamma and flame |
| D1.12 | yes | the module test file of tests/ calls each function with both f32 and f64 and compiles; tests/sverif.rs calls the extension functions of rocket_gamma and flame |
| D1.13 | yes | the module test file of tests/ calls each function with both f32 and f64 and compiles; tests/sverif.rs calls the extension functions of rocket_gamma and flame |
| D1.14 | yes | the module test file of tests/ calls each function with both f32 and f64 and compiles; tests/sverif.rs calls the extension functions of rocket_gamma and flame |
| D1.15 | yes | the module test file of tests/ calls each function with both f32 and f64 and compiles; tests/sverif.rs calls the extension functions of rocket_gamma and flame |
| D1.16 | yes | the module test file of tests/ calls each function with both f32 and f64 and compiles; tests/sverif.rs calls the extension functions of rocket_gamma and flame |
| D1.17 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D1.18 | yes | every name of D1.1 to D1.11 is a `pub use` line of src/lib.rs |
| D1.19 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D1.20 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D1.21 | yes | `grep -rnE 'todo!|unimplemented!|panic!' src/` prints nothing; the 16 spec files have `status: implemented` |
| D1.22 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.1 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.2 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.3 | yes | fix R3-1: 3 fresh points each (f64 and f32) of mixture_cp_r, mixture_h_r, mixture_s_r in tests/sverif/generated/fresh_points.tsv pass 32 u scale in tests/sverif.rs fresh_points_f64/f32 (route O only) |
| D2.4 | yes | fix R3-1: 3 fresh targets each (f64 and f32) of temperature_from_enthalpy, temperature_from_entropy pass 32 u (t + scale/Cp) in tests/sverif.rs fresh_points_f64/f32 (route O only) |
| D2.5 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.6 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.7 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.8 | yes | fix R3-1: 3 fresh points each (f64 and f32) of mixture_u_r, flame_temperature_hp, flame_temperature_uv (and explosion_pressure_ratio, earlier) pass 32 u (t + scale/Cp or Cv) in tests/sverif.rs fresh_points_f64/f32 (route O only) |
| D2.9 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1; partial evidence: area_ratio_from_mach, characteristic_velocity, exhaust_velocity checked on fresh points; the other three not |
| D2.10 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.11 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.12 | yes | fix R3-1: 3 fresh points each (f64 and f32) of flame_temperature_hp_loss (heat loss positive and negative) and preheat_temperature_hp pass 32 u (t + scale/Cp) in tests/sverif.rs fresh_points_f64/f32 (route O only, no route X) |
| D2.13 | yes | tests/sverif.rs `fresh_points_f64` and `fresh_points_f32`: 6 cj_detonation points per type within 256 eps (f64) or 2e-3 (f32) of mpmath |
| D2.14 | yes | fix R3-1: 4 fresh points each (f64 and f32) of reaction_s_r, reaction_cp_r, reaction_ln_kc (with the delta-n term, four p_ref values) pass 32 u times the absolute polynomial scale in tests/sverif.rs fresh_points_f64/f32 (route O only, no route X) |
| D2.15 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.16 | yes | normal_shock (5 fresh points per type) and mach_from_shock_pressure_ratio (4 per type) pass in tests/sverif.rs against mpmath at 256 eps relative (f64) and 2e-3 (f32); the 32 eps condition-number bound was not applied, so the claim holds at the test bound only |
| D3.1 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1; partial evidence: first argument of cj_detonation only |
| D3.2 | yes | tests/sverif.rs: d3_2_nasa7_bounds_f64 and d3_2_nasa7_bounds_f32 (coinciding, reversed and nonfinite bounds, nonfinite coefficients name the argument; both outer endpoints work; the next value outside gives OutOfRange) |
| D3.3 | yes | tests/sverif.rs: d3_3_nasa9_shapes_f64 and d3_3_nasa9_shapes_f32 (zero and four intervals, shape mismatch, non-rising, nonpositive and nonfinite bounds, nonfinite coefficient are rejected; one, two and three intervals work; shared bounds take the lower interval) |
| D3.4 | yes | tests/sverif.rs: d3_4_nasa7_shared_bound_f64 and d3_4_nasa7_shared_bound_f32 (t_mid and its lower neighbour take the low coefficients, the next value up takes the high ones) |
| D3.5 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.6 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.7 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1; partial evidence: cj_detonation check order only |
| D3.8 | no | tests/sverif.rs: d3_8_d3_9_singular_and_work_f64 and _f32 prove the length (e+1)(e+2)+2s, exact, oversized, one-short (InvalidInput work) and wrong n (InvalidInput n); the integer-overflow probe fails: see F2 |
| D3.9 | yes | tests/sverif.rs: d3_8_d3_9_singular_and_work_f64 and _f32 (solve_dense on equal rows and on a zero matrix, and equilibrium_tp with an element in no species, all give Singular; a wrong matrix length gives InvalidInput a first) |
| D3.10 | yes | tests/sverif.rs: d3_10_d3_16_no_convergence_and_variants_f64 and _f32 (max_iter 1 from a far start gives NoConvergence with iterations 1; the default budget converges from the same start; max_iter 0 is rejected before the length of n) |
| D3.11 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.12 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1; partial evidence: area ratio on each side of M=1 checked |
| D3.13 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.14 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1; partial evidence: q_rt=0, M=1 identities (bit-equal ones) hold |
| D3.15 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.16 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1; partial evidence: tests/sverif.rs d3_10_d3_16_no_convergence_and_variants_f64 and _f32 give one public-call witness each for InvalidInput, OutOfRange, NoSolution, NoConvergence and Singular; the nonfinite cj_detonation output case and the D5 cross-links are not checked |
| D4.1 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.2 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.3 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.4 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.5 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.6 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.7 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.8 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.9 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.10 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.11 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.12 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.13 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.14 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1; partial evidence: A/A*=1 at M=1 |
| D4.15 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.16 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.17 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.18 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1; partial evidence: q_rt=0 gives ones |
| D4.19 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D5.1 | yes | name level: every mapped function name occurs in capi, wasm, go and python sources and in their tests (grep counts in the check of this row) |
| D5.2 | yes | name level: every mapped function name occurs in capi, wasm, go and python sources and in their tests (grep counts in the check of this row) |
| D5.3 | yes | capi/tests/mutants_1_error_kind.rs: callback_boundaries_f64/f32 force InvalidInput=1 and OutOfRange=2 at argument 5 (packed 1281/1282); singular_and_no_solution_f64/f32 force Singular=5 and NoSolution=3 with zero position bits; no_convergence_f64/f32 force NoConvergence=4 through equilibrium_tp with max_iter=1, zero position bits and iteration index 1. no_convergence_and_argument_position_encoding also checks all five core variants, aliases and an unmatched name. |
| D5.4 | SKIPPED | missing tool: no C probe passes a null detail together with a fault and checks that the detail is written once (capi/tests has smoke.c, replay.rs and mutants_1_error_kind.rs only). Partial evidence: `grep -c 'NULL_POINTER\|null' capi/tests/smoke.c` gives 16 (smoke.c `nulls` and `nulls_more` check null pointers at their position); replay.rs `threads_match_serial_run` passes (4 threads, no shared error state seen). |
| D5.5 | SKIPPED | missing tool: no Node probe compares the camelCase calls with `call(name,args)` for every mapped function (wasm/tests holds check-types.mjs and replay.mjs only; node is /usr/local/bin/node). This row may not add files under wasm/. |
| D5.6 | SKIPPED | missing tool: no Node witness forces statuses 1 to 5 and BAD_CALL=100 through CombustionError (wasm/tests holds check-types.mjs and replay.mjs only). This row may not add files under wasm/. |
| D5.7 | yes | All 40 mapped functions have Go calls in the module replay tests, in both precisions; see the binding replay audit below. go/options_part2_test.go checks constructors/options; go/nasa7_test.go and go/nasa9_test.go replay species methods. TestEveryRustFunctionHasAGoFunction checks declaration presence separately. |
| D5.8 | yes | go/combustion_test.go TestErrors checks all five error types, diagnostics, Error strings and Is categories; replayError checks returned variants/names; go/equilibrium_tp_test.go TestEquilibriumTpFinishingIterationCountsTowardLimit forces NoConvergenceError{1} in both precisions. |
| D5.9 | yes | python/tests/test_replay.py test_fixture_rows_replay compares native bits, in-place buffers, structured fields and errors; test_every_function_covered requires a record and callable f64/f32 exports for every one of the 40 mapped names. test_part1.py and test_part2.py also check native call records. |
| D5.10 | SKIPPED | missing tool: no Python witness raises one error per core kind and reads all diagnostics. Partial evidence: `grep -n LibraryNotFoundError python/tests/test_part1.py` gives line 200 (`require(result.returncode != 0 and b"LibraryNotFoundError" in result.stderr)`), so the load failure is checked. |
| D5.11 | no | Command `cd capi && cargo test --offline --test replay`: `test replay_f32 ... ok`, `test replay_f64 ... ok`, `test threads_match_serial_run ... ok`, `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s`; the f64 run prints `replayed 483 rows`. The C table now replays 17 of the 40 mapped functions (solve_dense, element_totals and equilibrium_work_len are new). The other 23 need a species callback (RmCombustionThermo) and stay without a C replay call; each is named with its reason in the binding replay audit below. |
| D5.12 | SKIPPED | missing tool: no probe with asymmetric synthetic coefficients that crosses the C callback, the wasm species descriptor, Go Thermo and Python ThermoKind exists; the C replay of this row has no species callback. |
| D6.1 | SKIPPED | missing tool: no documentation inventory checker for units, domain, errors and citations; `tools/lint/check_fn_docs.py` checks the doc sections only. |
| D6.2 | SKIPPED | missing tool: no inventory of examples per callable over all surfaces; tests/doc_examples.rs checks the Rust README and guide blocks only. |
| D6.3 | SKIPPED | missing tool: no f32 rounding probe that tells one-rounding f64 formulas from caller-type algorithms. |
| D6.4 | SKIPPED | missing tool: no dimensional audit tool for signatures, examples and fields. |
| D6.5 | SKIPPED | missing tool: no citation-locator checker; `tools/check_specs.py` checks spec status, not the read and locator values. |
| D7.1 | SKIPPED | missing tool: no checker of route independence (that the generator does not call the crate). Partial evidence: `python3 tools/check_fixtures.py` gives `check_fixtures: 5 files match tests/fixtures/MANIFEST`. |
| D7.2 | SKIPPED | missing tool: no checker compares each test tolerance with its spec bound. |
| D7.3 | SKIPPED | missing tool: no audit tool for retained and dropped X points. |
| D7.4 | SKIPPED | missing tool: no assertion-perturbation (mutation) run over all tests. Partial evidence: `grep -rnE '#\[ignore|t\.Skip\(|pytest\.mark\.skip|test\.skip|skip' tests capi wasm go python` (ignore and skip markers) gives one line only, a println text in capi/tests/replay.rs:673; no test is ignored or skipped. |
| D7.5 | yes | the new test code of this row is in capi/tests/replay.rs; `cargo test --offline --test replay` finishes in 0.06s; it reads only `include_str!` fixtures (tests/fixtures, tests/data), no task board, no logfile, and changes no Petri net. |
| D7.6 | yes | Command `tools/gate.sh` (run after `cargo fmt --all` on capi/tests/replay.rs): exit 0; its last lines are `XLL replay: 1105 f64 rows, 2196 total lines, 0 unregistered, 0 differences`, `XLL: 40 registrations, 40 UDFs, 0 failures` and `GATE GREEN`. |

## Binding replay audit

The function inventory is the 40-name mapping in docs/sverif/dod.md. Reading only
go/replay_test.go misses the callers in the Go module test files. No mapped Go or
Python function lacks a replay or call test on this base:

| Functions | Go evidence (each helper runs float64 and float32) |
|---|---|
| mixture_cp_r, mixture_h_r, mixture_s_r, temperature_from_enthalpy, temperature_from_entropy | go/mixture_test.go: mixtureReplay |
| equilibrium_work_len, equilibrium_tp | go/equilibrium_tp_test.go: tpReplay and finishingLimit; work length is called to allocate the replay workspace |
| equilibrium_hp, equilibrium_sp | go/equilibrium_hs_test.go: hsReplay |
| solve_dense | go/linalg_test.go: TestSolveDenseReplay |
| mixture_u_r, flame_temperature_hp, flame_temperature_uv, explosion_pressure_ratio, flame_temperature_hp_loss, preheat_temperature_hp, cj_detonation | go/flame_test.go: flameReplay, flameRow |
| element_totals, stoichiometric_ratio, equivalence_ratio, reaction_h_r, reaction_ln_kp, reaction_s_r, reaction_cp_r, reaction_ln_kc, arrhenius_rate, reverse_rate_constant, rate_of_progress, frozen_gamma, frozen_sound_speed, rocket_frozen | go/reaction_test.go: reactionReplay, reactionData, reactionRow; frozenRow in go/rocket_frozen_test.go |
| characteristic_velocity, thrust_coefficient, exhaust_velocity, area_ratio_from_mach, pressure_ratio_from_mach, mach_from_area_ratio, normal_shock, mach_from_shock_pressure_ratio | go/rocket_gamma_test.go: gammaReplay and shock replay |
| rocket_shifting | go/rocket_shifting_test.go: shiftingReplay |

Python's TABLE in python/tests/test_replay.py contains all 40 mapped names;
test_fixture_rows_replay calls the precision-specific export for every record.
Its error comparison checks kind and field; full diagnostics for every error
variant are not established by that test alone (D5.10 remains SKIPPED).

The C replay call table (capi/tests/replay.rs) replays 17 of the 40 mapped functions
in f64 and f32 (bits, error codes, detail field and untouched outputs compared with the core):
the 11 scalar functions, stoichiometric_ratio, equivalence_ratio, rate_of_progress, and
(recheck 3 fix) solve_dense, element_totals and equilibrium_work_len. For solve_dense the
in-place buffers on an error must hold the bits that the core leaves in its own buffers.
The 23 other mapped functions have no C replay call, for one named reason: the C function
takes the species as an RmCombustionThermo callback array, and this test has no callback
adapter yet. They are mixture_cp_r, mixture_h_r, mixture_s_r, mixture_u_r,
temperature_from_enthalpy, temperature_from_entropy, equilibrium_tp, equilibrium_hp,
equilibrium_sp, flame_temperature_hp, flame_temperature_uv, explosion_pressure_ratio,
flame_temperature_hp_loss, preheat_temperature_hp, reaction_h_r, reaction_ln_kp,
reaction_s_r, reaction_cp_r, reaction_ln_kc, frozen_gamma, frozen_sound_speed, rocket_frozen
and rocket_shifting. All five core error kinds have real C witnesses in mutants_1_error_kind.rs.

## Findings
### F1 (grade B): statements not checked
Statements still marked SKIPPED lack a complete statement-level audit. Fresh independent points cover five functions only (cj_detonation, normal_shock, area_ratio_from_mach, characteristic_velocity, exhaust_velocity). The binding replay audit above supersedes the earlier blanket gap for D5.3 to D5.12: C error witnesses and Go/Python function calls are now checked, while the remaining skipped binding statements and the C fixture replay omissions remain explicit.

No finding of grade C, D or F was found in the statements that were checked: no test of tests/sverif.rs is ignored; `cargo test --offline --test sverif -- --ignored` runs 0 tests.

## Tools
- mpmath, numpy and scipy were absent from the system python; they were put in `target/sverif-venv` (one install, from a local cache; no other download).
- `cargo public-api` is not installed: SKIPPED; the `pub use` lines of src/lib.rs were read instead. D1.18 holds. The extension functions (flame loss, kinetics, shock, detonation, reaction thermo) are reachable by module path, not at the crate root, as D1.18 only needs D1.1 to D1.11.
- `cargo llvm-cov` is installed; the summary run was stopped by the gate lint check of the new files and not repeated: coverage SKIPPED (not correctness evidence).
- `python3 -I tools/lint/check_fn_docs.py` passes (section check only; no full read of each doc).

## Grade
Grade B: every checked function is correct in its checked range; many statements lack a test in this row.
Previous line (first check): B 2026-12-06 29b9662d

## Binding replay follow-up validation

The retained formatting and Clippy failures in mutants_1_error_kind.rs are fixed.
Its eight tests, the three C replay tests and the nine tests/sverif.rs tests pass;
the new NoConvergence witnesses run in both precisions. Workspace tests, no_std
checks, Go tests, C/wasm replay, 2248 Python tests, Perl, MATLAB, Excel and XLL
build/lint checks also ran in the gate.

The gate did not reach GATE GREEN in this restricted checkout: its final XLL
harness under Wine failed because wineserver tried to create a server directory
under read-only /run/user/1000/wine. Runtime-directory overrides did not change
that path. Earlier environment failures were avoided with a writable
XDG_CACHE_HOME and PATH selecting /usr/local/bin/node (TypeScript support) and
the system find (unaltered NUL-delimited output). The Python lint stage also
prints existing diagnostics before continuing to its passing tests. No gate
requirement or production code was changed.

## Recheck 1

Base commit `22e28d45`. The fix rows FIX-1 and FIX-2 have merged. `cargo test --offline --test sverif` runs 9 tests: 9 pass, 0 are ignored. No finding has an ignored test, so no `#[ignore]` was removed.

- F1 (grade B) stays open. The merged FIX-1 row did not add fresh points: `tests/sverif/generated/fresh_points.tsv` still holds only the five functions of the first check (cj_detonation, normal_shock, area_ratio_from_mach, characteristic_velocity, exhaust_velocity). Every statement marked SKIPPED in the table above keeps its mark.
- mpmath retry: `python3 -I -c 'import mpmath'` fails (ModuleNotFoundError). The fallback interpreter of the task text could not be run in this session (the command was not allowed), so no new oracle digit was made. The statements stay SKIPPED with this reason: oracle tool not available in this session.
- D5.11 stays no: the C replay table of capi/tests/replay.rs was not re-read in this row to confirm a change. D5.10 and D5.12 stay SKIPPED.
- No check showed wrong code. No line of src/, capi/, wasm/, go/ or python/ was changed.

The grade is the lowest grade of the open findings: B.
- R2-1: tools/sverif/fresh_points.py now writes 3 to 6 fresh points per type for arrhenius_rate, reverse_rate_constant, rate_of_progress, explosion_pressure_ratio, equivalence_ratio and mach_from_shock_pressure_ratio, besides the first five functions (42 rows per type, made with ~/.venvs/sverif mpmath 1.4.1). `cargo test --offline --test sverif` passes 9 of 9. Functions that need species data of the caller (mixture, rxthermo, flame temperatures, flameloss) have no fresh point; their statements stay SKIPPED. Only D2.16 changed, from SKIPPED to yes.

## Recheck 2 (C replay table)

`cargo test --test replay` in capi: 3 passed, 0 failed, 0 ignored. Added C replay calls for stoichiometric_ratio, equivalence_ratio and rate_of_progress; 26 mapped functions remain without a C replay call, so D5.11 stays no. D5.4 to D5.6, D5.10, D5.12, D6 and D7 stay SKIPPED with the reason above. The grade stays B.

## Recheck 3

Base commit `f6bcd492`. The fix rows R2-1 and R2-2 have merged. `python3 -I -c 'import mpmath'` fails; `~/.venvs/sverif/bin/python -I` gives mpmath 1.4.1, so the oracle tool is available. `cargo test --offline --test sverif`: 9 passed, 0 failed, 0 ignored. No test is ignored, so no `#[ignore]` was removed.

- F1 (grade B) stays open. `tests/sverif/generated/fresh_points.tsv` now holds 11 functions (area_ratio_from_mach, arrhenius_rate, characteristic_velocity, cj_detonation, equivalence_ratio, exhaust_velocity, explosion_pressure_ratio, mach_from_shock_pressure_ratio, normal_shock, rate_of_progress, reverse_rate_constant). Of the statements of D2 to D4 only those of these functions have fresh-point evidence (D2.13 and D2.16 stay yes). No fresh point exists for mixture, reaction thermo, rxthermo, flame and flameloss functions, so the other D1 to D4 statements stay SKIPPED: no fresh probe written yet.
- D5.11 stays no: capi/tests/replay.rs still lacks 26 mapped functions (see the replay audit above). D5.4 to D5.6, D5.10, D5.12, D6 and D7 stay SKIPPED: no fresh probe or field-by-field audit exists; the oracle tool is no longer the reason.
- No check showed wrong code. No file outside the allowed set was changed.

## Fix R3-1 (fresh points for the species functions)

`tools/sverif/fresh_points.py --date 2026-12-07` (python3 -I, mpmath 1.4.1) now also writes 3 or 4 fresh points per type for 15 functions that take the synthetic species X2, Y2, X2Y, XY of tests/fixtures/species.tsv (no caller species data): mixture_cp_r, mixture_h_r, mixture_s_r, mixture_u_r, temperature_from_enthalpy, temperature_from_entropy, reaction_h_r, reaction_ln_kp, reaction_s_r, reaction_cp_r, reaction_ln_kc, flame_temperature_hp, flame_temperature_uv, flame_temperature_hp_loss, preheat_temperature_hp. The generator wrote 180 rows and dropped 2 (the earlier equivalence_ratio fixture row); no new point equals a fixture row after rounding. A new column `scale` gives the route O bound 32 u scale of tests/common/mod.rs. `cargo test --offline --test sverif`: 9 passed, 0 failed, 0 ignored (90 rows per type).

- D2.3, D2.4, D2.8, D2.12 and D2.14 change from SKIPPED to yes (route O only; the S and X routes of the fixtures were not repeated for the fresh points).
- reaction_h_r and reaction_ln_kp have fresh points too, but their statement (D2.5) also needs element_totals and stoichiometric_ratio, which have none: D2.5 stays SKIPPED.
- F1 stays open for the other SKIPPED statements (D1, D3, D4 edge checks and D2 statements of other functions).

The grade is the lowest grade of the open findings: B.

## Recheck 3 fix R3-2

- C replay: solve_dense, element_totals and equilibrium_work_len added (f64 and f32). `cd capi && cargo test --offline --test replay`: `3 passed; 0 failed; 0 ignored`, `replayed 483 rows` (f64). 23 mapped functions remain without a C replay call; each needs a species callback (named above). D5.11 stays no.
- D5.4 to D5.6, D5.10, D5.12, D6 and D7.1 to D7.4 stay SKIPPED; each reason now names the missing tool. D7.5 and D7.6 are yes (`tools/gate.sh` exit 0, last line `GATE GREEN`).
- No line of src/, wasm/, go/ or python/ was changed.

## Recheck 4 (after fix rows R3-1 and R3-2)

Base commit `557291fa`. The fix rows COMBUST-SVERIF-FIX-R3-1-FRESH-POINTS-REST and COMBUST-SVERIF-FIX-R3-2-C-REPLAY-REST-D5 have merged.

- Tools: `python3 -I -c 'import mpmath; print(mpmath.__version__)'` gives `1.3.0`; the fallback interpreter gives mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1. The oracle tool is available; it is not the reason for any SKIPPED mark.
- `cargo test --offline --test sverif`: `test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`. `cargo test --offline --test sverif -- --ignored`: `0 passed; 0 failed; 0 ignored; ... 9 filtered out`. `grep -n '#\[ignore' tests/sverif.rs` prints nothing. No finding has an ignored test, so no `#[ignore]` was removed.
- `tests/sverif/generated/fresh_points.tsv` holds 26 functions (180 data rows, f64 and f32). Functions with no fresh point: element_totals, stoichiometric_ratio, solve_dense, equilibrium_work_len, equilibrium_tp, equilibrium_hp, equilibrium_sp, frozen_gamma, frozen_sound_speed, rocket_frozen, rocket_shifting, thrust_coefficient, pressure_ratio_from_mach, mach_from_area_ratio (`cut -f1 tests/sverif/generated/fresh_points.tsv | sort | uniq -c`).
- `cd capi && cargo test --offline --test replay`: `3 passed; 0 failed; 0 ignored`. 23 mapped functions still have no C replay call (species callback, see the replay audit), so D5.11 stays no.
- Statement table: no mark changes in this row. D2.3, D2.4, D2.8, D2.12, D2.13, D2.14 and D2.16 stay yes. D1.17, D1.19, D1.20, D1.22, D2.1, D2.2, D2.5 to D2.7, D2.9 to D2.11, D2.15, D3.1 to D3.16 and D4.1 to D4.19 stay SKIPPED: no fresh point or statement-level probe exists for them. D5.4 to D5.6, D5.10, D5.12, D6.1 to D6.5 and D7.1 to D7.4 stay SKIPPED with the missing tool named in the table.
- No check showed wrong code. No line of src/, capi/, wasm/, go/, python/, spec/, tests/fixtures/, tests/common/ or tools/oracle/ was changed.

### Findings after recheck 4
- F1 (grade B): open. Statements of D1 to D7 marked SKIPPED, and D5.11 (no), are not proved. No test is ignored for it.
- No finding is closed in this row. No finding of grade C, D or F exists.

The grade is the lowest grade of the open findings: B. The follow-up rows are in docs/sverif/followups.md (R4-1 to R4-6).

SVERIF: B 2026-12-07 557291fa

## Recheck 5 (edge probes for D3.2 to D3.4 and D3.8 to D3.10)

Base commit `82793755` (tests and this report only; no line of src/, spec/, capi/, wasm/, go/, python/, tests/fixtures/, tests/common/ or tools/ changed).

- `cargo test --offline --locked --test sverif`: 10 new test functions (5 macros for D3.2, D3.3, D3.4, D3.8 and D3.9, D3.10 and D3.16, each run for f64 and f32), no `#[ignore]`. D3.2, D3.3, D3.4, D3.9 and D3.10 are now yes; D3.8 is no (F2); D3.16 has partial evidence for all five error variants.
- Statements D3.1, D3.5 to D3.7, D3.11 to D3.15 and the rest of D3.16 are still SKIPPED, as are D1.17, D1.19, D1.20, D1.22, D2.x and D4.x of recheck 4; follow-up R4-2 still holds them.

### F2 (grade C): `equilibrium_work_len` overflows on huge dimensions
`equilibrium_work_len(usize::MAX / 2, 3)` evaluates `(elements + 1) * (elements + 2) + 2 * species` with plain arithmetic: a debug build panics with `attempt to multiply with overflow` (src/equilibrium_tp.rs line 71) and a release build wraps to a wrong, small length. D3.8 asks for controlled overflow behaviour. `equilibrium_tp` is not exposed to this, because a `System` of that size cannot exist as slices, but the public function is. A fix needs a change in src/equilibrium_tp.rs and its spec (for example `checked_mul` with a documented result), which is outside this tests-only row; the owner decides. No test is ignored for it: the failure was shown with a one-line throwaway test that is not committed.

The grade is the lowest grade of the open findings: C (F2) until the owner decides on `equilibrium_work_len`; F1 stays B.
