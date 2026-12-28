# Worker notes
- Cause seen: per-lane scalar gather (coefficients(), to_f64, arrays, Option<Error> per lane) in `groups`; cause b.
- Plan: one target_feature(avx2) kernel per type, direct slice loads, one vector range check, blendv of coefficient rows, scalar fn for groups with an invalid lane. Measure; if not faster at 1000, drop AVX2 path (max 2 tries).
- try1: wrote full-loop kernels in x86_64.rs, builds; measuring
- try2: f32 output cast fixed slow from_f64; all 12 rows SIMD 2-5x faster than loop. Next: tests, docs, README, CHANGELOG
- tests/batch.rs 5 pass, bench format tests pass, clippy clean. Done; committing.
