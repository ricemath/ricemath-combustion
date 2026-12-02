Repair the normal-shock generator post-check findings within the assigned file set.
Read the plan and provenance rules before changing numerical or validation code.
Use precise numeric types and reduce unnecessary functions without changing the oracle routes.
Run the focused normalshock test and the declared gate, and record the results here.
Focused Rust tests pass for f32 and f64; pyright, ruff and vulture now pass for the generator. Removed the serializer and nested inverse helpers; next verify regenerated references and run the full gate.
Regeneration in the approved oracle environment reproduced both data files byte for byte. The generator now has four function definitions instead of six, addressing the reported two-function excess; the full gate is still running.
The gate passed Clippy, lint checks, all standard Rust tests and doctests. It is compiling the no_std test suite next; no new failures have appeared.
Complete: the full gate exited successfully with GATE GREEN, including standard/no_std tests, docs and microcontroller build; focused normalshock tests, pyright, ruff and vulture passed, and regenerated references were byte-identical.
