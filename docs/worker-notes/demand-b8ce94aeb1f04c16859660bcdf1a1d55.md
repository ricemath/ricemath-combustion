# Worker notes: COMBUST-SVERIF-FIX-R3-1-FRESH-POINTS-REST

Plan: add fresh oracle points (3 to 6 each) for the mixture, reaction thermo, rxthermo, flame and
flameloss functions that need no caller species data, by extending tools/sverif/fresh_points.py,
regenerating tests/sverif/generated/fresh_points.tsv (never typing values), wiring them in
tests/sverif.rs, and updating docs/sverif/report.md F1 statements. Then run tools/gate.sh.

- start: reading AGENTS.md, generator, sverif.rs, report.
