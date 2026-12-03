Implement the authorized Python ctypes package and gate additions within the named paths.
Read the plan and C ABI before defining the loader, errors, and generated wrappers.
Verify Python results against the existing Rust fixture-results route, then run the project gate.
Keep the task plan and existing gate steps unchanged; record constraints and validation here.
The signature test fails on the absent wrapper as required. The ABI has 40 paired computations; register all, expose the first 17, and replay native hexadecimal outputs.
Initial loader, all ABI prototypes, per-call errors, generated wrappers, stubs, and appended gate steps are written. Ruff ALL overrides configured ignores, so resolve its stricter requirements without changing lint settings.
Focused replay ran: 158 passed and 21 failed initially; the dense-solve record decoder treated scalar n as a list, and remaining failures need callback/error-detail analysis. Next fix the decoder and enforce lint without exceptions.
Dense decoding is fixed; 177 of 179 checks now pass. Single-precision callback logarithms required logf rather than rounded double log; two remaining equilibrium differences trace to callback arithmetic, not wrapper output conversion.
- 2026-12-03T17:07:58Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: docs/worker-notes/demand-29efb17256a142dbb0fe505f0e054bde.md, python/ricemath_combustion/__init__.py, python/ricemath_combustion/__init__.pyi, python/ricemath_combustion/_errors.py, python/ricemath_combustion/_functions.py, python/ricemath_combustion/_native.py, python/tests/test_part1.py, tools/gate.sh.
Host logarithms cannot guarantee Rust libm callback bits. Replaced test polynomial arithmetic with test-only Rust callbacks compiled under target/python; the shipped Python package still needs only ctypes and the C library.
All 179 focused checks pass with native species callbacks. Preserve C buffer mutability in the registry, compare raised diagnostics with each actual C detail, then run the full gate.
The native replay passes all 179 tests in about 1.3 seconds. Full gate started; final cleanup addresses subprocess lint and compact declarations, with no existing gate step changed.
Ruff ALL and the focused 179-test replay now pass. The full gate is running; the implementation exceeds the packet's 400-line limit, so that constraint still needs resolution before this row can be called complete.
Final focused validation: 179 passed; Ruff ALL and formatting checks pass. Corrected paired ABI export order, result class exports, and absolute override paths; the 400-line cap remains unmet.
The full gate has passed standard-mode Rust tests and is progressing through no_std checks. No fixture, core, C API, Cargo configuration, or existing gate step changed.
- 2026-12-03T17:14:34Z launcher: no commit for 60 s; 759 s elapsed. Files changed so far: docs/worker-notes/demand-29efb17256a142dbb0fe505f0e054bde.md, python/ricemath_combustion/__init__.py, python/ricemath_combustion/__init__.pyi, python/ricemath_combustion/_errors.py, python/ricemath_combustion/_functions.py, python/ricemath_combustion/_native.py, python/tests/test_part1.py, tools/gate.sh.
Both Rust feature modes and the microcontroller no_std build passed; the gate reached Go validation. Remaining hand-in limitation is the packet's 400-line ceiling, exceeded by the typed stubs and native callback replay tests.
The full gate stopped at Go staticcheck because its default cache is read-only in the sandbox. Rerun with writable XDG, Go-build and golangci-lint caches under target/python/cache; no repository configuration changed.
The writable-cache gate rerun continues through core regression tests; focused Python checks and formatting remain green. The final report will explicitly retain the unmet 400-line constraint.
The gate has reached Go checks with fresh writable caches after Rust tests, documentation, and the microcontroller build passed. No additional implementation changes are pending beyond satisfying the line cap.
Go staticcheck and golangci-lint passed with zero issues; the gate is running Go race tests and benchmarks before C, WebAssembly and Python validation.
The gate remains in Go cross builds; writable caches are fresh, so these builds take longer than the Python checks. All completed validation steps are green.
