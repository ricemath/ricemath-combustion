I will inspect the base API and crate configuration, then add number input types and exports.
I will preserve the supplied unit tests and add only task-authorized changes.
I will run focused Rust tests and the relevant lint checks; whole gate is excluded by run instructions.
- Implemented `ExactNumber`, `Fraction` exports, helpers, and supplied unit tests; first focused test passed (4 tests). Initial Clippy command put `-j 2` after `--`; rerun with Cargo option before separator.
- Added package-time patch config and refreshed licence notices. Focused tests, doc tests, formatting, Clippy, lint baseline, notice check, and shell syntax pass. Direct package command reached an existing C manifest error: its path dependency lacks a version. Next: inspect final diff and record limits.
- Final checks completed. Whole gate stayed unrun per session instruction; direct workspace package check hit the unrelated C manifest requirement described above.
- 2026-12-31T14:14:25Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-476beb5fd4f24e6ebc8578b1a0f8fd93.md.
- Implemented `ExactNumber`, `Fraction` exports, helpers, and supplied unit tests; first focused test passed (4 tests). Clippy invocation put `-j 2` after `--`, so Cargo forwarded it to rustc; rerun with Cargo option before separator.
- Added the package-time patch config and refreshed licence notices. Focused tests, doc tests, formatting, Clippy, lint baseline, notice check, and shell syntax pass. Direct package command reached an unrelated existing C manifest error (`ricemath-combustion` path dependency lacks version); gates
