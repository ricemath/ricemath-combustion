29 previously missed; 9 killed by this row; 20 equivalent.

The tool `cargo mutants` could not run on this machine, so each mutant was checked by hand. Only
the nine `kf` and `kr` guard mutants in `reaction.rs` are killed (by `tests/mutants_3_reaction_equilibrium_hs.rs`). Lines are those of the task text.

## Equivalent mutations

| Location | Mutation | Code fact |
|---|---|---|
| equilibrium_hs:73 | `>` to `>=` | When `fg` is zero the loop returns `good` at once, so `end` is never used. |
| equilibrium_hs:86 col 41 | `>` to `>=` | The test `ft == 0` before it already takes the zero case. |
| equilibrium_hs:86 col 59 | `>` to `>=` | `fg` is never zero here: zero returns at the top of the loop and `fg` only takes nonzero `ft`. |
| equilibrium_hs:105 col 49 | `>` to `>=` | The test `ft == 0` before it already takes the zero case. |
| equilibrium_hs:105 col 67 | `>` to `>=` | `fg` is never zero here, as for line 86. |
| equilibrium_hs:193 | `>` to `>=` | At equal values both branches give the same tolerance. |
| equilibrium_hs:201 | `>` to `>=` | At equal values both branches give the same tolerance. |
| equilibrium_tp:189 | `>` to `>=` | Equal magnitudes select the same convergence size. |
| equilibrium_tp:277 | `+` to `*` | `2 * 2 + 1` equals `2 + 2 + 1`, exactly five. |
| equilibrium_tp:287 | `>` to `>=` | Assigning an equal magnitude leaves `big` unchanged. |
| equilibrium_tp:290 col 22 | `-` to `+` | The trace branch has `-frac - floor` of at least 9.2, so for `dj + dln > 0 >= dj - dln` the value `next` is never below `lam1`, and the result is unchanged. |
| equilibrium_tp:290 col 28 | `>` to `>=` | At `dj - dln == 0` the quotient is infinite or NaN and `next < lam2` is false. |
| equilibrium_tp:292 | `<` to `<=` | Assigning an equal `next` leaves `lam2` unchanged. |
| reaction:470 | `<` to `<=` | At `v == 0` the factor is `c.powf(0)`, which is exactly 1. |
| reaction:473 | `>` to `>=` | At `v == 0` the factor is `c.powf(0)`, which is exactly 1. |
| rocket_frozen:249 | `>` to `>=` | The two sides are equal only by an exact floating coincidence that the fixed golden-section sequence does not reach; no input shows it. |
| solver:68 | `<` to `<=` | At `a == b` the pair `(lo, hi)` is the same either way. |
| solver:92 | `>` to `>=` | At equal magnitudes `size` is the same value either way. |
| thermo:56 | `>` to `>=` | Assigning an equal `a` leaves `lo` unchanged. |
| thermo:59 | `<` to `<=` | Assigning an equal `b` leaves `hi` unchanged. |
