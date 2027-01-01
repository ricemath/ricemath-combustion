Plan: fix variance sum NaN -> 0 in src/uncertain.rs (private helper with scaled fallback), add tests under tests/, changelog line.
Why: NaN passed to max(0.0) gives 0; scaled sum m*sqrt(sum) avoids overflow.
