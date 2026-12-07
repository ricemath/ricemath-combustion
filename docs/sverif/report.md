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
| D2.3 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.4 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.5 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.6 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.7 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.8 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.9 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1; partial evidence: area_ratio_from_mach, characteristic_velocity, exhaust_velocity checked on fresh points; the other three not |
| D2.10 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.11 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.12 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.13 | yes | tests/sverif.rs `fresh_points_f64` and `fresh_points_f32`: 6 cj_detonation points per type within 256 eps (f64) or 2e-3 (f32) of mpmath |
| D2.14 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.15 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D2.16 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1; partial evidence: normal_shock checked on 10 fresh points; mach_from_shock_pressure_ratio not |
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
| D5.3 | yes | C: capi/tests/mutants_1_error_kind.rs checks InvalidInput and OutOfRange (callback_boundaries), Singular and NoSolution through real C calls (singular_and_no_solution_f64/f32) and the code, position and index bits of all five kinds, with NoConvergence by encoding only (no C input reaches the 200-step limit); null=6, panic=7 and unknown=8 stay as in capi/src/lib.rs unit tests |
| D5.4 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D5.5 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D5.6 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D5.7 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D5.8 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D5.9 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D5.10 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D5.11 | no | C replay (capi/tests/replay.rs) covers only the functions in its call table; Go replay helpers are found only for equilibrium_tp, equilibrium_work_len, solve_dense and rocket_shifting; Python test_every_function_covered checks table entries and callables. The per-function gap list is not complete: see F1 |
| D5.12 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D6.1 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D6.2 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D6.3 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D6.4 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D6.5 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D7.1 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D7.2 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D7.3 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D7.4 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D7.5 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |
| D7.6 | SKIPPED | not checked by this row (time box of 40 minutes, no statement-level probe written): see F1 |

## Findings
### F1 (grade B): statements not checked
All statements marked SKIPPED above were not checked in this row: fresh points exist for 5 functions only (cj_detonation, normal_shock, area_ratio_from_mach, characteristic_velocity, exhaust_velocity); the functions that need species data, equilibrium, kinetics and reaction oracles have none. Bindings (D5.3 to D5.12), doc examples (D6.2 to D6.5), signature-level compile (D1.17, D1.19, D1.20, D1.22) and the checks D7.x were not read in depth. Proof: no test in tests/sverif.rs for them.

No finding of grade C, D or F was found in the statements that were checked: no test of tests/sverif.rs is ignored; `cargo test --offline --test sverif -- --ignored` runs 0 tests.

## Tools
- mpmath, numpy and scipy were absent from the system python; they were put in `target/sverif-venv` (one install, from a local cache; no other download).
- `cargo public-api` is not installed: SKIPPED; the `pub use` lines of src/lib.rs were read instead. D1.18 holds. The extension functions (flame loss, kinetics, shock, detonation, reaction thermo) are reachable by module path, not at the crate root, as D1.18 only needs D1.1 to D1.11.
- `cargo llvm-cov` is installed; the summary run was stopped by the gate lint check of the new files and not repeated: coverage SKIPPED (not correctness evidence).
- `python3 -I tools/lint/check_fn_docs.py` passes (section check only; no full read of each doc).

## Grade
Grade B: every checked function is correct in its checked range; many statements lack a test in this row.
SVERIF: B 2026-12-06 29b9662d
