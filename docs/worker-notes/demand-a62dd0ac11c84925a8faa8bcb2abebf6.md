Plan: tests/plain_api/mod.rs (shared code), tests/plain_api_unchanged.rs (check), tests/plain_api_write.rs (ignored writer), tests/data/plain_api.txt (generated).
Then benches/plain_calls.rs, docs/benchmarks.md, tools/oracle/gen_uncertainty_scope.py (mpmath) writes docs/uncertainty-scope.md; test checks table vs src/.
Run gate at end.
