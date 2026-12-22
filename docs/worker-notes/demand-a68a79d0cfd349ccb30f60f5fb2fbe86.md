Repair the reported pyright errors in the reflected-shock oracle generator.
Read the project plan and provenance rules before changing code.
Keep the generator mathematics and generated reference values unchanged.
Run focused reflected-shock checks and the declared project gate.
Reproduced all ten pyright errors; replaced the dynamic mpmath import with a direct import so mp.mpf is a valid type annotation. No mathematics or fixtures changed. Focused checks and the project gate are running.
A direct import still exposes dynamic mpmath classes to pyright, so the final fix uses explicit Any annotations for mpmath values and retains the original runtime import. All four Rust reflected-shock tests pass; checking generated output against the base in temporary directories.
The full gate rejects Any annotations under ANN401. Switched to a TYPE_CHECKING-only import of the concrete mpmath mpf class; runtime imports and arithmetic stay unchanged. The temporary-directory output comparison passed for both float types.
Direct mpmath type imports also failed static checking because arithmetic methods are installed dynamically. Added an arithmetic Protocol for oracle real values, preserving runtime mpmath imports and every numerical operation without lint exceptions.
The arithmetic Protocol now passes pyright with zero errors and the gate's full Ruff configuration. Re-running the complete gate; no Rust code, reference tables, specs, plan, or language bindings changed.
Final generator regression passed: original and protocol annotations produce byte-identical f64 and f32 tables. Full gate has passed Python lint and is running the existing Rust suite.
The complete gate passed existing Rust workspace tests, documentation tests, validation-report checks, and host SIMD tests; platform and language checks continue. The independent generator regression confirms both tables remain byte-identical.
Gate progress: no_std and platform checks passed; Ada build, format, and proof passed, with the gate reporting gnatcheck skipped. Remaining language checks are running.
C header/build/smoke checks and WebAssembly replay passed (2196 rows, equal bits). Gate continues through Python and other bindings; it also reports AUnit skipped in this environment.
Python ctypes tests passed (2355 passed, 11 skipped), pyo3 tests passed, and built-wheel replay passed. Full gate continues with Perl and remaining bindings.
Perl repository tests passed (1380 tests), standalone distribution passed, and Fortran replay passed (439 rows). MATLAB source lint passed; gateway and remaining language checks continue.
MATLAB/Octave checks completed; Excel type/lint/build checks and all 41 Node tests passed. Gate is running Windows XLL checks. Final source changes remain limited to generator typing and this required work record.
Finished: tools/gate.sh exited 0 with final line GATE GREEN. Pyright reports zero errors, full-config Ruff passes, all four reflected-shock Rust tests pass, and original/protocol annotations generate byte-identical reference tables for f64 and f32. No numerical code or fixture changes were made.
