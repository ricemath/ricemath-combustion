KEY_TAIL: SVERIF-FIX-1-FRESH-POINTS-MORE-MODULES
TITLE: Combustion SVERIF fix 1: fresh oracle points and tests for the SKIPPED statements of finding F1
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md: statements that were not checked. Extend tools/sverif/fresh_points.py with fresh oracle points for mixture, reaction, rxthermo, kinetics, flame, flameloss and mach_from_shock_pressure_ratio, and add the tests in tests/sverif.rs for the SKIPPED statements of D2, D3 and D4 that need no species data of the caller. The row turns on no ignored test. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `cargo test --offline --test sverif` passes and `tools/gate.sh` exits 0 with last line GATE GREEN.
CRITERIA:
1. Given the generator, when it runs, then fresh_points.tsv holds 3 to 6 fresh points for each function of the module list, none equal to a fixture row after rounding.
2. Given the tsv, when `cargo test --offline --test sverif` runs, then every function passes with the route tolerances of tests/common/mod.rs.
3. Given the report, when it is read, then each statement that this row checked changes from SKIPPED to yes or no with its evidence.

KEY_TAIL: SVERIF-FIX-2-BINDINGS-REPLAY-DEPTH
TITLE: Combustion SVERIF fix 2: check the replay tests of each binding for every error variant
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D5.3 to D5.12 were not read in depth). Read capi/tests/replay.rs, capi/tests/mutants_1_error_kind.rs, go/replay_test.go and python/tests, and name each function or error variant they do not cover; add the missing replay checks for the binding surfaces present on the base. Files it may change: capi/tests/replay.rs, capi/tests/mutants_1_error_kind.rs, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the C replay tests, when each of the five core error kinds is made to fail, then a test checks its code and argument position.
2. Given the Go and Python tests, when the function list of docs/sverif/dod.md is compared with them, then each present function has a replay or call test.
3. Given the report, when it is read, then D5.3 to D5.12 are yes, no or SKIPPED with a reason.
