Repair the reported post-check findings in the flame-loss oracle generator.
Read the repository plan and provenance rules before making the focused change.
Reuse existing oracle types and precision setup; preserve generated numeric data.
Run the focused Rust tests, relevant available Python checks, and tools/gate.sh.
Focused Rust tests passed; repaired dynamic type annotations, tuple iteration, and scoped oracle precision. Checking Python diagnostics and regenerated data before the full gate.
Pyright, vulture, refurb, and ruff now pass. Direct mpmath type imports were unavailable to the default checker, so dynamic numeric arguments use object annotations. Regeneration preserved both data files exactly; awaiting the gate.
Final generator execution again reproduced both data files exactly; all four focused Python checks passed. Standard Rust suite passed, and the gate is finishing no_std validation and documentation.
Complete: gate ended GATE GREEN, including no_std tests and microcontroller build. Focused Rust tests and pyright/vulture/refurb/ruff pass; generated data is unchanged and diff whitespace checks pass.
