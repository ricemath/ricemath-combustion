KEY_TAIL: SVERIF-FIX-R3-1-FRESH-POINTS-REST
TITLE: Combustion SVERIF fix R3-1: fresh oracle points for the functions still without them
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (recheck 3): fresh_points.tsv covers 11 functions; mixture, reaction thermo, rxthermo, flame and flameloss functions that need no species data of the caller have no fresh point, so their D2 to D4 statements stay SKIPPED. No ignored test exists. Use `~/.venvs/sverif/bin/python -I` if `python3 -I -c 'import mpmath'` fails. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the generator, when it runs, then fresh_points.tsv holds 3 to 6 fresh points for each added function, none equal to a fixture row after rounding.
2. Given the tsv, when `cargo test --offline --test sverif` runs, then each added function passes with the route tolerances of tests/common/mod.rs.
3. Given the report, when it is read, then each statement checked changes from SKIPPED to yes or no with its evidence.

KEY_TAIL: SVERIF-FIX-R3-2-C-REPLAY-REST-D5
TITLE: Combustion SVERIF fix R3-2: C replay calls for the 26 missing functions and D5 to D7 audit
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 and D5.11 of docs/sverif/report.md (recheck 3): capi/tests/replay.rs still lacks 26 mapped functions, and D5.4 to D5.6, D5.10, D5.12, D6 and D7 are SKIPPED. Add the C replay calls that need no species callback, and check each SKIPPED statement with a command and its output. Files it may change: capi/tests/replay.rs, tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the C replay tests, when the function list of docs/sverif/dod.md is compared with the table, then each mapped function has a replay call or a named reason in the report.
2. Given D5.4 to D5.6, D5.10, D5.12, D6 and D7, when the report is read, then each is yes, no or SKIPPED with a reason that names a missing tool.
3. Given the report, when it is read, then D5.11 is yes or no with the output of the command that proves it.
