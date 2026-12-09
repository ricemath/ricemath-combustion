# Worker notes demand-ec5bcf879ec34dfca78ea1053687ff43
- Plan: npm.yml already matches the rules. Gate fails on tools/check_npm_workflow.py (ruff C901, D103; lint baseline differs; bloat: 4 functions over budget 3).
- Cut functions in tools/check_npm_workflow.py to 3 or fewer, add docstrings, then run the gate.
- Rewrote checker to 3 functions (job_errors, check_text, self_test), main inlined; self-test and real file run next.
