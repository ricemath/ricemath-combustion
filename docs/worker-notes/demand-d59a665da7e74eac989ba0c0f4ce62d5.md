I will inspect the gate and joined-file conventions, then add the requested number-form generator and its gate step.
I will preserve the supplied generator text and avoid editing plans, fixtures, or unrelated code.
I will document the rule in AGENTS.md, add the changelog through its writer part if required, and run focused checks.
The full gate is excluded by the session budget, so the factory can run it after this attempt.
- 2026-12-31T18:06:57Z launcher: no commit for 60 s; 178 s elapsed. Files changed so far: README.md, docs/pages/examples.md, docs/worker-notes/demand-d59a665da7e74eac989ba0c0f4ce62d5.md, tests/doc_examples.rs.
- 2026-12-31T18:07:58Z launcher: no commit for 60 s; 239 s elapsed. Files changed so far: README.md, docs/pages/examples.md, docs/worker-notes/demand-d59a665da7e74eac989ba0c0f4ce62d5.md, tests/doc_examples.rs.
- 2026-12-31T18:10Z: Added the generator and joined gate/changelog parts; formatter and focused checks pass. Final check is scope/diff review, then record the session result.
- 2026-12-31T18:11Z: Final hash check returned 719dc53a…, not the task reference prefix de600d25…; focused script and lint checks pass, but exact-copy criterion remains unresolved.
