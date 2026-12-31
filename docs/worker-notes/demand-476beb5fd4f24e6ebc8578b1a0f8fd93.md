I will inspect the base API and crate configuration, then add number input types and exports.
I will preserve the supplied unit tests and add only task-authorized changes.
I will run focused Rust tests and the relevant lint checks; whole gate is excluded by run instructions.
- 2026-12-31T14:14:25Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-476beb5fd4f24e6ebc8578b1a0f8fd93.md.
- Implemented `ExactNumber`, `Fraction` exports, helpers, and supplied unit tests; first focused test passed (4 tests). Clippy invocation put `-j 2` after `--`, so Cargo forwarded it to rustc; rerun with Cargo option before separator.
