Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2.

| Location | Mutation | Reason |
|---|---|---|
| src/rocket_frozen.rs line 249 (max_flux) | `>` to `>=` in `hi - lo > sqrt(EPSILON) * hi` | The two differ only when the width equals the tolerance exactly in floating point, which the fixed golden-section shrink factor does not reach for the fixed start interval 0.25 to 0.95. |
| src/rocket_gamma.rs line 348 (mach_from_area_ratio) | `<` to `<=` in `step < limit` | It only causes one extra multiplication of `end` on the last step, and `end` is not read after the loop ends, so the result is the same. |
