Plan: add 21 missing functions to validation report via new helper module tests/report_extra/mod.rs, called from tests/validation_report.rs.
Each reads its own tests/data file with the same tolerance as its own test. Old lines stay. Then coverage test, NOT_IN_REPORT, regen json, README sentence.
- 2026-12-25T16:18:37Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-35cb455360a44c3b9f9eb50aced43ab1.md.
wrote report_extra module; next: compile, fix, regen json, coverage test, README
report regenerated, all new entries pass tolerance; next coverage test + README
done: coverage test, README, fmt, clippy, lint ok. final.
