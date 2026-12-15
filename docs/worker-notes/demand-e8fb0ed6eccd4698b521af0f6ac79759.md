Read the fixed plan and repository rules before changing the Ada scaffold.
Add Ada error and public result types, AUnit tests, strict tool configuration, and gate steps.
Keep the task plan and protected prerequisite regression test unchanged.
Run focused checks and the repository gate; report any unavailable Ada tools.
Inspected Rust errors and records; found protected regression conflict with new Ada skip lines. Writing AUnit tests first, then the package and isolated build projects.
AUnit harness fails before the library exists, as required. Added error values and numeric records; strict compilation caught an anonymous test allocator, now changed to a named access type.
Strict AUnit compilation now reaches the numeric tests. Formatting runs without a project to avoid toolchain-specific AUnit search paths. Adding all Ada gate steps and targeted shell-branch regression tests.
AUnit tests pass for both types. SPARK found possible String length overflow; added exact output-size preconditions. The full gate has been started with the protected regression test unchanged.
The full gate fails only its protected “only repository-file skips remain” regression (74/75 pass). Its Ada-tool skip policy requires the separate owner-supplied update; no protected file was changed.
SPARK silver level 2 now proves all 13 checks. Re-running the focused Ada gate tests after the output-size contract fix, including real builds and source-tree cleanliness.
All 11 focused Ada gate tests passed, including unchanged Ada source bytes after build. Lint standard v1 and shell syntax pass. Found that gprls availability detection needs correction despite AUnit builds passing.
Corrected AUnit detection to resolve the test project closure, which works with imported system projects. Added explicit failure propagation coverage for the AUnit runner. GNATcheck reports are directed to target/ada.
Final verification: all 12 Ada gate tests pass in under five seconds, including the real AUnit runner and unchanged ada/ contents. AUnit has 3 passing cases; SPARK silver level 2 proves all 13 checks. Formatting, lint standard v1, shell syntax and diff whitespace checks pass. GNATcheck is absent and its step skips. The full gate stops at the protected skip-policy regression; the owner must supply its separate update. PLAN.md and the protected regression test remain unchanged. Implementation and tests are written; full-gate acceptance remains blocked by that owner-owned update.
