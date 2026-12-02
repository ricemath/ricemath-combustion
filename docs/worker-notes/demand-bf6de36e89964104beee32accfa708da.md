Implement the assigned constant-gamma normal shock functions and inverse.
Read the plan and module conventions, then add a failing Rust test first.
Generate independent mpmath/scipy reference data and validate both float widths.
Keep changes within the assigned file set plus this required work record; run the project gate.
Confirmed the first test fails on missing public functions; reviewed spec, lint and gate conventions.
Implemented the documented stable jump forms, inverse, generated O/X data, and both-width replay/property tests; running focused validation.
Focused tests exposed one f32 reference below the representable normal range; applied the existing generator convention to omit that row, retaining its physical property check. Correcting generator lint findings.
Both focused tests pass; generator lint is clean, and final gate validation is in progress.
Final spec, rustdoc and formatting checks pass; gate compilation is still running with the required two-job CPU limit.
The standard suite and 49 doctests passed; the gate is now validating the no_std configuration.
