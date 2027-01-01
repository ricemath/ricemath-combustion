This attempt repairs the reported C number-form generator and language-generator lint findings.
Read the repository plan and rules before editing; preserve the existing number-form behavior.
Run focused type, lint, generator and C tests where available; the factory runs the full gate.
Replaced unsafe optional regex/import-spec access with explicit validation and combined Swift prefix checks; running the reported linters and generator checks.
Pyright passed; Ruff required exception messages in local variables, now fixed. mw-test cannot collect Rust tests (--collect-only unsupported), so use focused cargo test directly.
All 111 focused C tests passed (coverage, generated examples and boundaries, fixture replay); workspace Clippy passed. Rechecking the lint standard after the exception-message fixes.
Reported Pyright/refurb findings are clear; Ruff check and configured format check pass. Number-form generators, Swift generation, workspace Clippy and warnings-as-errors docs pass; checking API names and lint-standard self-tests next.
Final verification: 111 focused C tests, generator freshness, Pyright, refurb, Ruff check/format, cargo fmt, workspace Clippy, cargo doc and lint-standard/self-tests passed. Full gate, full workspace suite and unrelated language suites were intentionally left to the factory per session instructions.
Finished: all 124 selected Rust tests passed, including API names and deferred-language form coverage; all five reported findings are resolved, with generated output unchanged.
