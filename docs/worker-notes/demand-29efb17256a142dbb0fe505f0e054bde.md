Implement the authorized Python ctypes package and gate additions within the named paths.
Read the plan and C ABI before defining the loader, errors, and generated wrappers.
Verify Python results against the existing Rust fixture-results route, then run the project gate.
Keep the task plan and existing gate steps unchanged; record constraints and validation here.
The signature test fails on the absent wrapper as required. The ABI has 40 paired computations; register all, expose the first 17, and replay native hexadecimal outputs.
