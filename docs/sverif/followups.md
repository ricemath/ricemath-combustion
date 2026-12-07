KEY_TAIL: SVERIF-FIX-R4-1-FRESH-POINTS-D2-REST
TITLE: Combustion SVERIF fix R4-1: fresh oracle points for the D2 functions still without them
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (recheck 4): D2.1, D2.2, D2.5 to D2.7, D2.9 to D2.11 and D2.15 stay SKIPPED, because tests/sverif/generated/fresh_points.tsv has no fresh point for element_totals, stoichiometric_ratio, solve_dense, equilibrium_tp, equilibrium_hp, equilibrium_sp, frozen_gamma, frozen_sound_speed, rocket_frozen, rocket_shifting, thrust_coefficient, pressure_ratio_from_mach, mach_from_area_ratio, and no NASA7 or NASA9 property point. No ignored test exists. Use the synthetic species of tests/fixtures/species.tsv only. Use `~/.venvs/sverif/bin/python -I` if `python3 -I -c 'import mpmath'` fails. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the generator, when it runs, then fresh_points.tsv holds 3 to 6 fresh points per type for each added function, none equal to a fixture row after rounding.
2. Given the tsv, when `cargo test --offline --test sverif` runs, then each added function passes with the bound of its D2 statement in docs/sverif/dod.md.
3. Given the report, when it is read, then D2.1, D2.2, D2.5 to D2.7, D2.9 to D2.11 and D2.15 are each yes or no with their evidence, or SKIPPED with a reason that names a missing tool.
4. Given a fresh point that fails, when the report is read, then the failure is a new finding with its grade and an ignored test that names it.

KEY_TAIL: SVERIF-FIX-R4-2-D1-D3-EDGE-PROBES
TITLE: Combustion SVERIF fix R4-2: probes for the D1 scope statements and the D3 edge statements
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (recheck 4): D1.17, D1.19, D1.20, D1.22 and D3.1 to D3.16 stay SKIPPED; only partial evidence exists for D3.1, D3.7, D3.12 and D3.14. Write one test per statement in tests/sverif.rs that calls the public API with the edge inputs of the statement (zero, negative, NaN, infinities, signed zero, subnormal, largest finite value, bound equality, length mismatch, workspace size, Singular, NoConvergence, f32 overflow), or check a scope statement by a command and its output. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then each new edge test passes in both f32 and f64 in under 5 seconds, or is ignored with the id of a new finding.
2. Given the report, when it is read, then D3.1 to D3.16 are each yes or no with the name of the test that proves it.
3. Given the report, when it is read, then D1.17, D1.19, D1.20 and D1.22 are each yes or no with a command and its output, or SKIPPED with a reason that names a missing tool.

KEY_TAIL: SVERIF-FIX-R4-3-D4-PROPERTY-PROBES
TITLE: Combustion SVERIF fix R4-3: property tests for the D4 statements
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (recheck 4): D4.1 to D4.19 stay SKIPPED; only partial evidence exists for D4.14 and D4.18. Write one property test per statement in tests/sverif.rs (derivative identities, scaling, pressure change, sign change on negated nu, permutation, element balance, Gibbs minimum, warm start, round trips, monotonic flame and loss results, nozzle conservation, kinetic and shock limits) with the synthetic species of tests/fixtures/species.tsv. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then each new property test passes in both f32 and f64 in under 5 seconds, or is ignored with the id of a new finding.
2. Given the report, when it is read, then D4.1 to D4.19 are each yes or no with the name of the test that proves it.
3. Given a property that fails, when the report is read, then the failure is a new finding with its grade, and no line of src/ is changed.

KEY_TAIL: SVERIF-FIX-R4-4-C-REPLAY-SPECIES-CALLBACK
TITLE: Combustion SVERIF fix R4-4: C replay with a species callback for the 23 remaining functions
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 and D5.11 of docs/sverif/report.md (recheck 4): capi/tests/replay.rs replays 17 of the 40 mapped functions; the 23 others need an RmCombustionThermo callback array. D5.4 (null detail with a fault) and D5.12 (asymmetric synthetic coefficients across the C callback) stay SKIPPED. Add a callback adapter in the test, the 23 replay calls in f64 and f32, a null-detail probe and an asymmetric-coefficient probe. Files it may change: capi/tests/replay.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given capi/tests/replay.rs, when `cd capi && cargo test --offline --test replay` runs, then all tests pass and each of the 40 mapped functions has a replay call in f64 and f32.
2. Given the report, when it is read, then D5.11 is yes or no with the output of that command.
3. Given the report, when it is read, then D5.4 and the C part of D5.12 are yes or no with the name of the test that proves them.

KEY_TAIL: SVERIF-FIX-R4-5-WASM-PYTHON-ERROR-WITNESS
TITLE: Combustion SVERIF fix R4-5: wasm and Python witnesses for calls and errors
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (recheck 4): D5.5 (camelCase calls against call(name,args)), D5.6 (CombustionError for statuses 1 to 5 and BAD_CALL=100), D5.10 (Python errors with all diagnostics) and the wasm, Go and Python parts of D5.12 stay SKIPPED: no witness exists. Add a Node test script under wasm/tests/ and a Python test under python/tests/ that force each status and compare each field. Files it may change: wasm/tests/, python/tests/, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the new Node script, when it runs in the gate, then for every mapped function the camelCase call and call(name,args) give the same result, and statuses 1 to 5 and 100 give a CombustionError with matching status, code, input and reason.
2. Given the new Python test, when it runs in the gate, then statuses 1 to 5 raise the matching public error with all diagnostics.
3. Given the report, when it is read, then D5.5, D5.6, D5.10 and D5.12 are each yes or no with the name of the test that proves it.

KEY_TAIL: SVERIF-FIX-R4-6-DOC-AND-TEST-AUDITS
TITLE: Combustion SVERIF fix R4-6: audit tools for the D6 documentation and D7 test statements
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (recheck 4): D6.1 to D6.5 and D7.1 to D7.4 stay SKIPPED: no documentation inventory, example inventory, f32 rounding probe, dimension audit, citation-locator check, route independence check, tolerance comparison, X point audit or assertion-perturbation run exists. Write audit scripts under tools/sverif/ and run them once; record each command and its output. Files it may change: tools/sverif/, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each new audit script, when it runs with `python3 -I`, then it finishes in under 1 minute and prints one result line per checked item.
2. Given the report, when it is read, then D6.1 to D6.5 and D7.1 to D7.4 are each yes or no with a command and its output, or SKIPPED with a reason that names a missing tool.
3. Given an audit that shows a gap, when the report is read, then the gap is a new finding with its grade, and no line of src/, spec/ or tests/fixtures/ is changed.
