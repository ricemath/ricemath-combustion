Update the eleven specified action pins in ci.yml, npm.yml, and release.yml.
Keep all action inputs and prerequisite test fixtures unchanged.
Run the prerequisite regression tests and the declared project gate.
Check the final diff for the exact pin replacements; this required session note is the only additional file.
Changed exactly eleven pins; all 83 prerequisite tests, action-pin check, and npm workflow check pass. Full gate is running; exact-diff validation confirms only uses lines changed in workflows and no targeted old workflow pins remain.
The launcher snapshot moved HEAD during diff validation, so a HEAD-based change-count assertion saw zero changes; direct pin-count validation passes. Checking against the original base next while the gate continues.
Original-base validation passes: exactly eleven uses lines changed in three workflows; inputs and fixture strings are unchanged. Only additional file is the required worker note. Gate has passed workflow, fixture, spec, and lint checks and reached cargo tests.
Waiting for the full offline gate; no further implementation edits are needed. Focused tests and original-base scope validation remain green.
Rust tests, doctests, host SIMD checks, and cross-platform build checks have passed so far; the full gate continues without implementation changes.
AArch64 SIMD tests passed under emulation; no_std tests are passing. Waiting for the remaining gate checks; no failures so far.
The gate passed no_std tests, documentation checks, the microcontroller build, and Go lint; remaining language tests continue.
Go race tests passed; the gate is completing Go cross builds. No changes or test failures require follow-up.
Go cross-builds, Ada regression tests and proofs, and the C smoke test passed. Gate explicitly skipped unavailable gnatcheck and AUnit; WebAssembly checks are running.
WebAssembly replay matched all 2196 fixture rows bit for bit. Gate continued through R and into Python tests; advisory Ruff output did not stop the gate. Awaiting the final status.
Python ctypes tests finished with 2355 passed and 11 skipped; PyO3 unit tests passed. Release binding build is running; no implementation follow-up is needed.
All 12 PyO3 integration tests passed; the Python wheel built successfully. Gate continues with wheel installation and replay checks.
Installed-wheel checks passed; Perl syntax, POD, lint, and tests are passing so far. Continuing the declared gate without editing unrelated files.
Perl passed 1380 repository tests plus standalone package checks; Fortran replayed 439 rows without failures. MATLAB lint passed, and Octave checks are running.
The gate continued past Octave; all 41 Excel tests passed and the add-in built. Windows XLL cross-build and lint checks are running.
XLL cross-build and lint checks completed; the UDF runtime harness is running under Wine. Still waiting for the full gate result.
Finished: nice -n 10 tools/gate.sh exited 0 with GATE GREEN. XLL replay had zero differences and 43 UDFs had zero failures. All eleven requested pins are updated; only uses lines changed in the three workflows, with this mandatory session note as the sole additional file.
