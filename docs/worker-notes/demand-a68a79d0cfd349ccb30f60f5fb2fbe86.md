Review the repository rules and existing reflected-shock implementation.
Fix the reported unused oracle parameters without changing numerical results.
Run the relevant oracle checks and the declared project gate.
Record validation results and any remaining limits here.
Renamed 11 unused protocol parameters with underscore prefixes; focused Rust tests (4) and Ruff passed. The default Python lacks the Vulture module, so used its installed executable; full gate is running.
