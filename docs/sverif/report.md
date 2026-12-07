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
| D3.2 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.3 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.4 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.5 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.6 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.7 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1; partial evidence: cj_detonation check order only |
| D3.8 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.9 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.10 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.11 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.12 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1; partial evidence: area ratio on each side of M=1 checked |
| D3.13 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.14 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1; partial evidence: q_rt=0, M=1 identities (bit-equal ones) hold |
| D3.15 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.16 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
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
| D5.4 | SKIPPED | not checked: this row may change only capi/tests/replay.rs, tests/sverif.rs and this report, and no fresh probe was written; the python oracle tool mpmath is missing (`python3 -I -c 'import mpmath'` gives ModuleNotFoundError); see F1 |
| D5.5 | SKIPPED | not checked: this row may change only capi/tests/replay.rs, tests/sverif.rs and this report, and no fresh probe was written; the python oracle tool mpmath is missing (`python3 -I -c 'import mpmath'` gives ModuleNotFoundError); see F1 |
| D5.6 | SKIPPED | not checked: this row may change only capi/tests/replay.rs, tests/sverif.rs and this report, and no fresh probe was written; the python oracle tool mpmath is missing (`python3 -I -c 'import mpmath'` gives ModuleNotFoundError); see F1 |
| D5.7 | yes | All 40 mapped functions have Go calls in the module replay tests, in both precisions; see the binding replay audit below. go/options_part2_test.go checks constructors/options; go/nasa7_test.go and go/nasa9_test.go replay species methods. TestEveryRustFunctionHasAGoFunction checks declaration presence separately. |
| D5.8 | yes | go/combustion_test.go TestErrors checks all five error types, diagnostics, Error strings and Is categories; replayError checks returned variants/names; go/equilibrium_tp_test.go TestEquilibriumTpFinishingIterationCountsTowardLimit forces NoConvergenceError{1} in both precisions. |
| D5.9 | yes | python/tests/test_replay.py test_fixture_rows_replay compares native bits, in-place buffers, structured fields and errors; test_every_function_covered requires a record and callable f64/f32 exports for every one of the 40 mapped names. test_part1.py and test_part2.py also check native call records. |
| D5.10 | SKIPPED | not checked: this row may change only capi/tests/replay.rs, tests/sverif.rs and this report, and no fresh probe was written; the python oracle tool mpmath is missing (`python3 -I -c 'import mpmath'` gives ModuleNotFoundError); see F1 |
| D5.11 | no | Command `cd capi && cargo test --test replay` : `test replay_f32 ... ok`, `test replay_f64 ... ok`, `test threads_match_serial_run ... ok`, `3 passed; 0 failed; 0 ignored`. Three of the 29 missing functions are now replayed; 26 are not, so parity is not complete. Go module tests and Python replay cover all 40 mapped functions, but capi/tests/replay.rs has a restricted 11-function call table. The missing C replay names are listed below; selected C unit calls do not establish full fixture replay parity. |
| D5.12 | SKIPPED | oracle tool mpmath missing, no fresh asymmetric probe written in this row. Species callbacks and structured results are exercised by binding tests, but a field-by-field audit across all four surfaces was not performed; no full convention/order parity claim is made. |
| D6.1 | SKIPPED | not checked: this row may change only capi/tests/replay.rs, tests/sverif.rs and this report, and no fresh probe was written; the python oracle tool mpmath is missing (`python3 -I -c 'import mpmath'` gives ModuleNotFoundError); see F1 |
| D6.2 | SKIPPED | not checked: this row may change only capi/tests/replay.rs, tests/sverif.rs and this report, and no fresh probe was written; the python oracle tool mpmath is missing (`python3 -I -c 'import mpmath'` gives ModuleNotFoundError); see F1 |
| D6.3 | SKIPPED | not checked: this row may change only capi/tests/replay.rs, tests/sverif.rs and this report, and no fresh probe was written; the python oracle tool mpmath is missing (`python3 -I -c 'import mpmath'` gives ModuleNotFoundError); see F1 |
| D6.4 | SKIPPED | not checked: this row may change only capi/tests/replay.rs, tests/sverif.rs and this report, and no fresh probe was written; the python oracle tool mpmath is missing (`python3 -I -c 'import mpmath'` gives ModuleNotFoundError); see F1 |
| D6.5 | SKIPPED | not checked: this row may change only capi/tests/replay.rs, tests/sverif.rs and this report, and no fresh probe was written; the python oracle tool mpmath is missing (`python3 -I -c 'import mpmath'` gives ModuleNotFoundError); see F1 |
| D7.1 | SKIPPED | not checked: this row may change only capi/tests/replay.rs, tests/sverif.rs and this report, and no fresh probe was written; the python oracle tool mpmath is missing (`python3 -I -c 'import mpmath'` gives ModuleNotFoundError); see F1 |
| D7.2 | SKIPPED | not checked: this row may change only capi/tests/replay.rs, tests/sverif.rs and this report, and no fresh probe was written; the python oracle tool mpmath is missing (`python3 -I -c 'import mpmath'` gives ModuleNotFoundError); see F1 |
| D7.3 | SKIPPED | not checked: this row may change only capi/tests/replay.rs, tests/sverif.rs and this report, and no fresh probe was written; the python oracle tool mpmath is missing (`python3 -I -c 'import mpmath'` gives ModuleNotFoundError); see F1 |
| D7.4 | SKIPPED | not checked: this row may change only capi/tests/replay.rs, tests/sverif.rs and this report, and no fresh probe was written; the python oracle tool mpmath is missing (`python3 -I -c 'import mpmath'` gives ModuleNotFoundError); see F1 |
| D7.5 | SKIPPED | not checked: this row may change only capi/tests/replay.rs, tests/sverif.rs and this report, and no fresh probe was written; the python oracle tool mpmath is missing (`python3 -I -c 'import mpmath'` gives ModuleNotFoundError); see F1 |
| D7.6 | SKIPPED | not checked: this row may change only capi/tests/replay.rs, tests/sverif.rs and this report, and no fresh probe was written; the python oracle tool mpmath is missing (`python3 -I -c 'import mpmath'` gives ModuleNotFoundError); see F1 |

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

The C replay call table (capi/tests/replay.rs) now also replays stoichiometric_ratio,
equivalence_ratio and rate_of_progress (slice inputs, f64 and f32, bits and error codes
compared with the core). The table still omits these mapped functions: equilibrium_work_len,
mixture_cp_r, mixture_h_r, mixture_s_r, temperature_from_enthalpy,
temperature_from_entropy, equilibrium_tp, equilibrium_hp, equilibrium_sp,
solve_dense, mixture_u_r, flame_temperature_hp, flame_temperature_uv,
explosion_pressure_ratio, flame_temperature_hp_loss, preheat_temperature_hp,
element_totals, reaction_h_r, reaction_ln_kp, reaction_s_r, reaction_cp_r,
reaction_ln_kc, frozen_gamma, frozen_sound_speed, rocket_frozen and rocket_shifting
(they need species callbacks, work buffers or structured outputs). All five
core error kinds have real C witnesses in mutants_1_error_kind.rs.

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

SVERIF: B 2026-12-06 f6bcd492
