Review the existing Python binding patch and repository constraints.
Reduce the change to the 400-line budget while preserving behavior and coverage.
Run Python lint, focused tests, and the declared project gate; record results here.
Existing Ruff checks pass; preserving all native replay cases while reducing duplicated declarations and test scaffolding.
Refurb completes successfully in text mode; simplifying the ABI registry and preserving error-detail interception tests.
Focused tests exposed nonstandard Cargo dependency paths; restored artifact-derived dependency search paths and reran the replay.
