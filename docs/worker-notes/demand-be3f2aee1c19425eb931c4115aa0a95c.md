Continue the retained MATLAB error-form and fixture-replay implementation.
Inspect the current helper, gateway, generator and tests before changing behavior.
Fix the product-code review finding and generator lint failure within the authorized paths.
Run focused Octave checks and the project gate; record replay count and timing.
The helper currently parses exceptions and drops positioned statuses and numeric diagnostics; replace that path with a direct gateway error result. The generator has overlong lines matching the retained Ruff failure.
The new error test failed first because status was reduced from 257 to 1. Implemented direct caller-owned gateway diagnostics and Rust Display wording; regenerating adapters and testing all five core error kinds next.
