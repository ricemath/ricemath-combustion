Implement the six-file Excel TypeScript package and the authorized gate and AGENTS changes.
Read the wrapper signatures and Rust documentation before writing dispatch tests.
Prove dispatch and error mapping with Node, then run strict tooling and the project gate.
Dispatch tests failed as expected before engine.ts existed; implementing range adapters and strict configuration next.
Focused Node dispatch exposed encoded C status values; map stable wrapper kind codes instead of comparing raw status integers.
All four dispatch tests pass in 0.23 seconds; strict lint passes. Full gate is running; verify skip paths and lint-comment rejection next.
Added two-element range coverage to catch formula transposition; no named wrapper signature changes found so far. Full gate continues through existing language checks.
Excel steps passed in 21.20s and left all Excel file hashes unchanged.
Review caught the dense wrapper also returns eliminated a; preserve both a and b in one row, as required for structs.
"Excel: functions.json matches the JSDoc": 0.00s (exit 0).
"Excel: tsc --strict --noEmit": 11.64s (exit 0).
"Excel: eslint (typescript-eslint strict) and prettier --check": 5.86s (exit 0).
"Excel: manifest check": 0.00s (exit 0).
"Excel: custom functions under Node over the wasm module": 0.38s (exit 0).
"Excel: add-in build": 0.00s (exit 0).
Scope review: only six Excel files, the gate block, the AGENTS item and required notes changed; 382 lines before this update. Rust and no_std tests passed; Go checks are running.
First full gate stopped at Go staticcheck because its default cache is read-only. Rerunning with XDG_CACHE_HOME in target/gate-cache; no existing gate step changed.
Full gate rerun remains active with the writable cache; awaiting the final result.
Full gate rerun remains active with the writable cache; awaiting the final result.
Full gate rerun remains active with the writable cache; awaiting the final result.
Full gate rerun remains active with the writable cache; awaiting the final result.
Full gate rerun remains active with the writable cache; awaiting the final result.
Completed: full gate exited 0 with final line GATE GREEN using XDG_CACHE_HOME under target; all five Node tests, strict tooling, skip paths and lint exception rejection passed.
