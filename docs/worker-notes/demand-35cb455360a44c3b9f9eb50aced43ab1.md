Plan: add 21 missing functions to validation report via new helper module tests/report_extra/mod.rs, called from tests/validation_report.rs.
Each reads its own tests/data file with the same tolerance as its own test. Old lines stay. Then coverage test, NOT_IN_REPORT, regen json, README sentence.
