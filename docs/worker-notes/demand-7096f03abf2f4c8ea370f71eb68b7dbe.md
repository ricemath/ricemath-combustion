This attempt repairs the reported C number-form generator and language-generator lint findings.
Read the repository plan and rules before editing; preserve the existing number-form behavior.
Run focused type, lint, generator and C tests where available; the factory runs the full gate.
Replaced unsafe optional regex/import-spec access with explicit validation and combined Swift prefix checks; running the reported linters and generator checks.
Pyright passed; Ruff required exception messages in local variables, now fixed. mw-test cannot collect Rust tests (--collect-only unsupported), so use focused cargo test directly.
