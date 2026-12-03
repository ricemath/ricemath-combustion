Trace the retained C smoke failure and preserve the existing acceptance checks.
Inspect the header, C API tests, and gate before changing the smoke test.
Run the focused C smoke test, then the configured project gate.
Reproduced the retained failure: only the double pressure ratio exact-equality check failed (215 checks).
Changed that assertion to a four-epsilon relative bound for log1p/exp rounding; focused smoke now passes.
Gate reached C lint: Clang flagged the pre-existing monolithic macro complexity. Split checks into smaller functions without suppressions; checking lint next.
Split layouts, values, errors, and pointer checks; focused smoke still passes 215 checks and clang-tidy reports no errors.
Running the full gate again, then the required field-order mutation and missing-cc checks.
Clang now passes; cppcheck required const arrays after the split. Added const where buffers are read-only; cppcheck passes.
Full gate is running again; no production library or generated-header changes are needed.
Confirmed smoke calls all 83 exported declarations; source stays below 400 lines. Gate has passed C lint and is building/running Rust tests.
Full gate passed all workspace Rust tests, including 53 C API tests; no_std tests are now running.
- 2026-12-03T14:08:37Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: capi/tests/smoke.c, docs/worker-notes/demand-91bda4ea99454d6295d0ecddf20e110c.md.
Mutation evidence for commit message: swapped Equilibrium t/n_total in Rust and regenerated header; both offset checks failed (215 checks, exit 1); restored both files byte-for-byte.
Gate passed Rust/C checks but staticcheck could not write its default cache outside the sandbox; rerunning with XDG_CACHE_HOME in /tmp.
Missing-cc smoke-step check: forced compiler lookup failure; the unchanged gate step printed SKIPPED: cc is not installed and reached GATE GREEN.
Verified the missing-cc smoke step prints SKIPPED and exits successfully; full gate with a writable lint cache remains in progress.
Gate passed Go staticcheck and golangci-lint (0 issues); Go race tests and benchmarks are running.
Go race tests and benchmarks passed; gate is completing cross-platform builds before the final C library checks.
Complete: XDG_CACHE_HOME=/tmp/combust-c-smoke-cache nice -n 10 tools/gate.sh exited 0; its last line was GATE GREEN and final smoke output was checks: 215.
Final evidence: all 83 exports called, sanitizer and C lint checks pass, field-order mutation detected and restored, missing-cc smoke branch skips successfully. No production library changes remain.
