Continue the retained MATLAB error-form and fixture-replay implementation.
Inspect the current helper, gateway, generator and tests before changing behavior.
Fix the product-code review finding and generator lint failure within the authorized paths.
Run focused Octave checks and the project gate; record replay count and timing.
The helper currently parses exceptions and drops positioned statuses and numeric diagnostics; replace that path with a direct gateway error result. The generator has overlong lines matching the retained Ruff failure.
The new error test failed first because status was reduced from 257 to 1. Implemented direct caller-owned gateway diagnostics and Rust Display wording; regenerating adapters and testing all five core error kinds next.
Generator Ruff checks now pass without baseline changes. Pinned the 28 functions whose flattened native records lack public slice/callback arguments, using the owner-approved missing-record allowance; skip them before costly decoding and pr <<cut 16 chars by kit>>

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed -8 bytes)
Full Octave suite completed in 14.389 seconds but found 52 empty-result comparisons: empty cell shapes differed on error rows. Compare their joined bit strings so the dash sentinel consistently means no result; rerun next.
Octave suite passes: 813 of 2196 native rows replayed, zero differences, 28 pinned missing public-record functions; complete suite 11.728 seconds. Added single-precision broadcast error regression; the gate has passed lint and standard Rust <<cut 30 chars by kit>>

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 6 bytes)
Focused error tests now pass for all five core kinds, including positioned status 257 and convergence index. Unset-results failure is verified. Fixed replay END parsing to match the native producer; full gate is running.
C gateway passes GCC strict warnings and analyzer using Octave's declared include path; the extra single-precision broadcast error test passes. The full gate continues through no_std tests; no lint baselines or fixture contents changed.
No further product changes needed after focused checks. The gate has passed Rust standard/no_std tests, doctests, documentation, and the microcontroller build; waiting for binding checks and the final GATE GREEN line.
Gate stopped at staticcheck because its default cache is outside writable roots. Restarted the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE redirected into ignored target/worker-cache; no configuration files changed.
The final MATLAB style, lint and metrics checks pass without pragmas; cumulative diff whitespace checks pass. Error-form tests include all five core kinds, successful calls, absent diagnostic fields, and a single-precision broadcast failure <<cut 1 chars by kit>>

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed -22 bytes)
The sandbox-compatible gate rerun remains in progress; all MATLAB focused checks remain green. Retained review issues are addressed by source-level diagnostic transport and generator line wrapping.
Redirecting caches resolved the sandbox failure: Go staticcheck and golangci-lint report zero issues. Continuing the unchanged full gate through the remaining binding validation.
- 2026-12-04T14:16:41Z launcher: no commit for 60 s; 612 s elapsed. Files changed so far: docs/worker-notes/demand-be3f2aee1c19425eb931c4115aa0a95c.md, matlab/generated/ricemath_combustion_mex_table.h, matlab/src/mex_core.c, matlab/src/ricemath_combustion_call.m, matlab/tests/test_errors.m, matlab/tests/test_replay.m, tools/matlab/gen_mex.py.
The gate is still running its cross-platform and binding checks; no additional source changes or failures since the cache redirect.
Go cross builds, C library checks and WebAssembly replay (2196 equal-bit rows) pass. The gate has reached Python and subsequent binding checks; no task-owned check has failed.
The gate reached MEX C lint and rejected evaluate at cognitive complexity 23 (limit 20). Unified result ownership before evaluation, removing the nested cleanup branch without changing outputs; focused clang-tidy and Octave verification fol <<cut 4 chars by kit>>

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed -19 bytes)
Focused clang-tidy now passes after the result-ownership simplification. The full gate is rerunning with writable caches; the previously verified replay count is 813 and Octave suite time is 11.728 seconds.
- 2026-12-04T14:20:15Z launcher: no commit for 60 s; 826 s elapsed. Files changed so far: docs/worker-notes/demand-be3f2aee1c19425eb931c4115aa0a95c.md, matlab/generated/ricemath_combustion_mex_table.h, matlab/src/mex_core.c, matlab/src/ricemath_combustion_call.m, matlab/tests/test_errors.m, matlab/tests/test_replay.m, tools/matlab/gen_mex.py.
The simplified gateway passes focused clang-tidy. Full rerun has passed Rust/no_std, Go, and C checks and is repeating the binding suites before final delivery.
Completed: the unchanged project gate exits 0 and ends GATE GREEN with writable cache environment variables. Full C statuses and set diagnostic fields now reach both public error forms; all five core kinds and f32 broadcast errors pass. Oct <<cut 288 chars by kit>>

KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 263 bytes)
