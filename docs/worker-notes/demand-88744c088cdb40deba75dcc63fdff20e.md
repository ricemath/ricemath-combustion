# Worker notes demand-88744c088cdb40deba75dcc63fdff20e
- Goal: add falloff_rate_sri and falloff_rate_troe forms with uncertainty to cobol/.
- Plan: read cobol/ layout and check_falloff.cob, add the two functions, tests first, coverage test, docs, CHANGELOG.
- Keep scope: cobol/, docs/, tests/ (new coverage tests), CHANGELOG.md.
- fixed doc backticks + rustfmt on tests/cobol_uncertain_coverage.rs; running its test
- reverted ada/ churn (style-only, outside task limits) to base a8cc0829
- committed af07a09d; now building capi and running COBOL uncertain check
- COBOL check_uncertain: 0 failures. check_falloff run next
- check_falloff: 0 failures. Work done; committing final notes.
