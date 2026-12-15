Inspect the existing Ada scaffold and the reported file-count failure.
Consolidate the Ada units within the six-file budget while preserving the public types and AUnit checks.
Keep the existing task scope and gate behavior; run focused checks and the full project gate.
Consolidated the numeric packages and AUnit runner; moved the existing Node gate checks into the gate to meet the six-file Ada budget.
Focused Ada checks pass: three AUnit cases, twelve gate regression cases, formatting, and all thirteen SPARK proof checks. gnatcheck is absent.
Full gate stops at the protected prerequisite test that rejects Ada SKIPPED lines; the packet leaves its update to the owner. Keep that file unchanged.
Kept the AUnit cases in a main package with GNAT zero-main binding, so no subprogram exceeds 80 lines and spec/body pairs still give six files. Rebuilt and all three AUnit cases pass.
