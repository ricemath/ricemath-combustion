Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| src/rocket_gamma.rs line 348 (`mach_from_area_ratio`), col 17 | `<` to `<=` in `if step < limit` | The loop ends after `step == limit`, and `end` is not read again, so the extra multiplication on the last step changes no result or error. |
