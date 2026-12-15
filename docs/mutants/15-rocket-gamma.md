Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| src/rocket_gamma.rs line 348 (`mach_from_area_ratio`), col 17 | `<` to `<=` | `end` is written on the last pass (`step == limit`) but the loop then ends and `end` is never read again, so the result (`NoSolution`) is the same. |
