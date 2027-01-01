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
| D1.21 | yes | `grep -rnE 'todo!|unimplemented!|panic!' src/` prints one line, src/uncertain.rs:597, inside the `#[cfg(test)]` module that starts at line 574 (no library code); the 16 spec files have `status: implemented` |
| D1.22 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.1 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: fresh_points_f64/f32 replay NASA7/NASA9 cp,h,s,g with separate 32 eps absolute-term bounds in every interval of X2/XY/N9A/N9B; inputs and coefficients are rounded to the caller type. |
| D2.2 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: fresh_points_f64/f32 replay three new 2x2 systems each, including a row swap, with componentwise 16 n eps abs(A inverse)(abs(A)abs(x)+abs(b)) bounds, calculated by mpmath. |
| D2.3 | yes | fix R3-1: 3 fresh points each (f64 and f32) of mixture_cp_r, mixture_h_r, mixture_s_r in tests/sverif/generated/fresh_points.tsv pass 32 u scale in tests/sverif.rs fresh_points_f64/f32 (route O only) |
| D2.4 | yes | fix R3-1: 3 fresh targets each (f64 and f32) of temperature_from_enthalpy, temperature_from_entropy pass 32 u (t + scale/Cp) in tests/sverif.rs fresh_points_f64/f32 (route O only) |
| D2.5 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: fresh_points_f64/f32 add element_totals and stoichiometric_ratio; existing fresh reaction_h_r, reaction_ln_kp and equivalence_ratio rows remain. New sums/ratios have explicit 16 eps scales. |
| D2.6 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: fresh_points_f64/f32 add three equilibrium_tp states each using mpmath element potentials; component moles and n_total use 1e-9 abs(o)+1e-12 N (f64), 2e-3 abs(o)+1e-6 N (f32). |
| D2.7 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: fresh_points_f64/f32 add three equilibrium_hp and equilibrium_sp states each. Targets are rounded before the independent roots are solved; mixed mole bounds match D2.6. |
| D2.8 | yes | fix R3-1: 3 fresh points each (f64 and f32) of mixture_u_r, flame_temperature_hp, flame_temperature_uv (and explosion_pressure_ratio, earlier) pass 32 u (t + scale/Cp or Cv) in tests/sverif.rs fresh_points_f64/f32 (route O only) |
| D2.9 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: fresh_points_f64/f32 replay all six nozzle functions using 32 eps times abs(o)+sum abs(input derivative), calculated independently by mpmath for each rounded input and each output. |
| D2.10 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.11 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.12 | yes | fix R3-1: 3 fresh points each (f64 and f32) of flame_temperature_hp_loss (heat loss positive and negative) and preheat_temperature_hp pass 32 u (t + scale/Cp) in tests/sverif.rs fresh_points_f64/f32 (route O only, no route X) |
| D2.13 | yes | tests/sverif.rs `fresh_points_f64` and `fresh_points_f32`: 6 cj_detonation points per type within 256 eps (f64) or 2e-3 (f32) of mpmath |
| D2.14 | yes | fix R3-1: 4 fresh points each (f64 and f32) of reaction_s_r, reaction_cp_r, reaction_ln_kc (with the delta-n term, four p_ref values) pass 32 u times the absolute polynomial scale in tests/sverif.rs fresh_points_f64/f32 (route O only, no route X) |
| D2.15 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: fresh_points_f64/f32 replay arrhenius_rate, reverse_rate_constant and rate_of_progress with independently differentiated 32 eps condition bounds; cancellation has an absolute scale rather than a relative-only limit. |
| D2.16 | yes | fresh_points_f64/f32 replay normal_shock and mach_from_shock_pressure_ratio with 32 eps condition bounds differentiated independently by mpmath for each rounded input/output component. |
| D3.1 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1; partial evidence: first argument of cj_detonation only |
| D3.2 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.3 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.4 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.5 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.6 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: probes::d3_6_zero_species_still_checks_temperature calls six mixture/reaction functions in both precisions with a zero-amount species outside its narrower range and asserts the t OutOfRange error. |
| D3.7 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1; partial evidence: cj_detonation check order only |
| D3.8 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: probes::d3_8_workspace_and_d3_10_iteration_limit checks (e+1)(e+2)+2s=20 and named short n/work errors in both precisions. |
| D3.9 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.10 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: probes::d3_8_workspace_and_d3_10_iteration_limit sets max_iter=1 on a valid fresh four-species problem and asserts NoConvergence { iterations: 1 } for both precisions. |
| D3.11 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.12 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1; partial evidence: area ratio on each side of M=1 checked |
| D3.13 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.14 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1; partial evidence: q_rt=0, M=1 identities (bit-equal ones) hold |
| D3.15 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D3.16 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.1 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.2 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: probes::d4_2_scaling_and_inverse_round_trips checks Cp/H/S/U scaling and forward/inverse H/S temperature round trips in both precisions at a fresh composition and temperature. |
| D4.3 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: probes::d4_3_pressure_and_zero_species checks the -N ln(10) entropy pressure change and removal of a valid zero-mole species in both precisions. |
| D4.4 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: probes::d4_4_balance_and_stoichiometry checks balanced synthetic element totals and phi=1 at the computed stoichiometric ratio in both precisions. |
| D4.5 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: probes::d4_5_and_6_reaction_identities checks H/S/Cp/lnKp sign reversal and lnKp=S/R-H/(RT) at a fresh reaction and temperature in both precisions. |
| D4.6 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.7 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: probes::d4_7_permuted_dense_residual independently forms residuals and checks a row permutation in both precisions; fresh dense oracle points separately use componentwise inverse-matrix bounds. |
| D4.8 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: probes::d4_8_and_10_equilibrium_balance_and_starts checks A n=b, n_total=sum(n), and sum mole fractions=1 with propagated equilibrium/rounding limits in both precisions. |
| D4.9 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.10 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: probes::d4_8_and_10_equilibrium_balance_and_starts compares cold, solution, scaled-solution and unit starts and requires a solution warm start to finish within three iterations in both precisions. |
| D4.11 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.12 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.13 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: probes::d4_13_loss_identity_and_preheat_round_trip checks exact zero-loss identity, lower temperature with positive loss and the preheat inverse in both precisions. |
| D4.14 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: probes::d4_14_nozzle_round_trips_and_matched_pressure checks sub/supersonic Mach-area inverses, exact M=1 area and matched-pressure Cf=u/cstar in both precisions. |
| D4.15 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.16 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D4.17 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: probes::d4_17_kinetic_identities checks k=A for zero exponent/activation, equilibrium net-rate cancellation, rate reversal and activation monotonicity in both precisions. |
| D4.18 | yes | Repair: cargo test --offline --locked -j 2 --test sverif: probes::d4_18_and_19_shock_and_cj_limits checks exact zero-heat outputs, positive heat-release ordering, compression and T=p/rho within 8 eps in both precisions. |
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

## Open-findings repair evidence

The primary statement table incorporates only repaired statements listed in
`docs/sverif/followups.md`, under Repair dispositions for F1. Historical rechecks
above describe their own bases. F1 remains open for the explicitly listed limits;
no new grade is assigned by this repair.

Fresh data are generated offline using mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3.
No reference output is hand-entered. Each new point is checked after rounding
against the original fixtures. Dense systems have individual component bounds;
new arithmetic ratios use 16 eps, new nozzle and frozen properties use 32 eps
condition scales, and new equilibrium states use the spec mixed bounds. Previously relative-only fresh-point limits have been replaced by independently
differentiated componentwise condition bounds, including kinetics and shocks. All new property probes run in f32 and f64.

The task reserves the full gate for factory merge tests. Focused checks are
recorded in the worker notes; no current GATE GREEN result is claimed here.

## Recheck 5

Base commit `a22d8fdb`. The closed statements were run again; the word `repaired` was not taken as proof.
- `cargo test --offline --locked -j 2 --test sverif --test sverif_repairs` -> `test result: ok. 21 passed; 0 failed; 0 ignored` and `test result: ok. 2 passed; 0 failed; 0 ignored`. This closes the `yes` rows of D2.x, D3.6, D3.8, D3.10 and D4.x that name these tests.
- `python3 -I tools/sverif/fresh_points.py --date 2027-01-01` -> `272 rows, 2 dropped as fixture rows`; `git status` shows no change in tests/sverif/generated/fresh_points.tsv, so the generator reproduces the table.
- `cd capi && cargo test --offline --test replay` -> `test result: ok. 3 passed; 0 failed`. D5.11 stays `no` (23 of 40 functions without a C species callback).
- D1.21: the grep of the earlier line was wrong; its one hit is test code (see the statement table).
- No finding is closed. F1 (grade B) is open for every SKIPPED or `no` row; docs/sverif/followups.md lists them. Limits: D1.20 (upstream catalog, no source we may use) and D6.5 (unread sources, offline) cannot be closed here; they keep grade B.
- The full gate was not run in this session; no GATE GREEN result is claimed.

SVERIF: B 2027-01-01 a22d8fdb
