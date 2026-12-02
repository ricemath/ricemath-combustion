Implement the flame heat-loss and reactant-preheat functions within the assigned file set.
Read the plan, existing module, and oracle conventions before writing failing Rust tests.
Generate independent reference data, implement the functions, and run the focused tests and project gate.
Keep fixture and shared code unchanged; record progress and any blockers here.
Generated O/S/X reference data successfully; added both-type replay, round-trip, validation, and boundary tests. Focused test fails because the two requested functions do not yet exist; implement them next.
Implemented both balances with the prescribed checks and root solver. All three focused tests pass, including f32/f64 fixture bounds and properties; formatting and full gate are next.
Gate found missing See-also documentation, now added. Removed duplicate heat-loss reference rows and fixed generator lint findings without weakening lint rules; rerun the focused tests and gate.
The gate now passes spec checks, documentation checks, Clippy, lint self-tests, and Python lint. All focused tests pass after removing duplicates; shortened local test aliases to keep the row within its line budget.
Tightened the f32 preheat round-trip assertion to the requested absolute 1e-3 K bound; f64 retains its relative 1e-9 bound. Waiting for Cargo compilation and final gate results.
All standard-mode tests and 44 doctests pass, including the tightened f32 round trip. The gate is checking no_std mode; final formatting and focused Clippy checks are queued after the build lock.
Focused Clippy and formatting checks pass on the final code. Both generated data files reproduce byte for byte; cumulative changes remain below 400 lines and within the task files plus this required note.
Complete: tools/gate.sh ended GATE GREEN, including standard/no_std tests, docs, lints, and the microcontroller build. Both requested functions, generated references, specification, and focused tests are finished.
