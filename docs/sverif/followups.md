KEY_TAIL: SVERIF-FIX-R2-1-FRESH-POINTS-D2-D4
TITLE: Combustion SVERIF fix R2-1: fresh oracle points for the SKIPPED statements of D2 to D4
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (recheck 1): fresh_points.tsv still holds five functions only. No ignored test is turned on. Use mpmath from `python3 -I`, or `~/.venvs/sverif/bin/python -I` if the first fails. Extend tools/sverif/fresh_points.py with 3 to 6 fresh points for mixture, reaction, rxthermo, kinetics, flame, flameloss and mach_from_shock_pressure_ratio, and add the tests in tests/sverif.rs for the SKIPPED statements of D2, D3 and D4 that need no species data of the caller. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the generator, when it runs, then fresh_points.tsv holds 3 to 6 fresh points for each listed function, none equal to a fixture row after rounding.
2. Given the tsv, when `cargo test --offline --test sverif` runs, then every function passes with the route tolerances of tests/common/mod.rs.
3. Given the report, when it is read, then each statement checked changes from SKIPPED to yes or no with its evidence.

KEY_TAIL: SVERIF-FIX-R2-2-C-REPLAY-TABLE-D5
TITLE: Combustion SVERIF fix R2-2: C replay table and the SKIPPED statements of D5 to D7
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 and D5.11 of docs/sverif/report.md (recheck 1): capi/tests/replay.rs has an 11-function call table, and D5.4 to D5.6, D5.10, D5.12 and D6 and D7 are SKIPPED. No ignored test is turned on. Add the missing C replay calls for the functions listed in the report, and check each SKIPPED statement with a command and its output. Files it may change: capi/tests/replay.rs, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the C replay tests, when the function list of docs/sverif/dod.md is compared with the table, then each mapped function has a replay call.
2. Given D5.4 to D5.6, D5.10, D5.12, D6 and D7, when the report is read, then each is yes, no or SKIPPED with a reason that names a missing tool.
3. Given the report, when it is read, then D5.11 is yes or no with the output of the command that proves it.
