I will check the current source distribution script, workflow source build steps, and existing test conventions.
I will make only the missing changes needed to centralize `maturin sdist` and preserve licence copies.
I will add focused tests for archive contents and workflow command use, then run those tests and relevant gate checks.
The existing source package build was duplicated in the gate and wheels workflow; platform-wheels.yml is absent.
Added a helper that temporarily moves the Python licence copies and restores them via EXIT trap.
Next I am checking shell syntax, the focused Rust workflow test, and a real sdist build if maturin is available.
The first real archive check exposed a nested vendor LICENSE-MIT; the gate now checks exactly one root-level copy.
The archive check passed and confirmed the three Python copies were restored; shell and workflow checks are next.
A fake failing maturin command returned 37 and the helper restored each moved licence copy.
Focused tests and the real source package build passed; I am recording the final result without running the full gate per the session limit.
Final: helper success and failure paths, archive layout, workflow contract, and shell syntax are verified; the full gate is deferred to the factory run.
