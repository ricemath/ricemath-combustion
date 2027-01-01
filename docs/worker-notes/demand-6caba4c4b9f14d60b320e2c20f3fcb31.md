Plan: fix variance sum NaN -> 0 in src/uncertain.rs (private helper with scaled fallback), add tests under tests/, changelog line.
Why: NaN passed to max(0.0) gives 0; scaled sum m*sqrt(sum) avoids overflow.
Edited src/uncertain.rs: combined_std + variance_sum + 3 unit tests. Next: run cargo test --lib overflow_tests.
- Fixed uncertain sum; added changelog CHANGELOG.d/uncertainty-overflow-not-zero.md. Running plain_api tests.
Go variance: math.Max(NaN,0) stays NaN -> existing error path, not 0; no change. Ada: no copy. Committing. RESULT: COMPLETE
