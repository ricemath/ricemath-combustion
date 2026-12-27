Plan: add capi/build.rs SONAME/install_name link args, a Linux readelf test in capi/tests/, and the two release-workflow steps. Keep gate-related checks only (no full gate run).
- wrote capi/build.rs (spec text); next: capi/tests/soname.rs, workflow steps
- verified soname test: passes with build.rs; fails-without check done
- workflow steps added, c-api.md and CHANGELOG line added; next: run c_release_workflow/release_ci tests, commit
- tests pass, clippy clean, rustfmt applied; committing
- final: committed de4701b; work done
