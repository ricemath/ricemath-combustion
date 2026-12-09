Not caught before this row: 1. Killed by this row: 0. Listed as equivalent: 1.

# Equivalent mutants in `src/rocket_gamma.rs`

| Location | Mutation | Why it is equivalent |
| --- | --- | --- |
| `src/rocket_gamma.rs:348:17` (`mach_from_area_ratio`) | `step < limit` to `step <= limit` | The mutant only adds one more `end = end * factor` at `step == limit`, which is the last pass of `for step in 0..=limit`, and `end` is not read after the loop (the function returns `Err(Error::NoSolution { .. })`), so the result does not change. |
