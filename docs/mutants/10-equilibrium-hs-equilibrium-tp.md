22 mutants not caught before this row; 0 killed by this row; 22 listed as equivalent.

No line of `src/` is changed and no test is added: no input makes a listed mutant
differ from the real code. The mutation tool was not run in this row (the session did not permit
the run), so each place was checked by hand in the code. All lines are at the numbers that the row
gives.

| Location | Mutation | Code fact |
|---|---|---|
| equilibrium_hs.rs:73 (temperature_root) | `>` to `>=` | A zero `fg` returns `good` at the first check of the loop, before `end` is used. |
| equilibrium_hs.rs:86 (temperature_root) | col 41 `>` to `>=` | The two differ only at `ft == 0`, which the preceding `ft == T::ZERO \|\|` already accepts. |
| equilibrium_hs.rs:86 (temperature_root) | col 59 `>` to `>=` | `fg` is not zero here, because a zero `fg` returns at the top of the loop and `fg` is later set only from a nonzero `ft`. |
| equilibrium_hs.rs:105 (temperature_root) | col 49 `>` to `>=` | The two differ only at `ft == 0`, which the preceding `ft == T::ZERO \|\|` already accepts. |
| equilibrium_hs.rs:105 (temperature_root) | col 67 `>` to `>=` | `fg` is not zero in the refining loop, for the same reason as at line 86. |
| equilibrium_hs.rs:193 (solve) | `>` to `>=` | At `options.tol == 64 * EPSILON` both branches give the same value. |
| equilibrium_hs.rs:201 (solve) | `>` to `>=` | At `options.tol == 64 * sqrt(EPSILON)` both branches give the same value. |
| equilibrium_tp.rs:189 (equilibrium_tp) | `>` to `>=` | When `term == size` both branches give the same value, and neither is `-0.0` because both come from `abs`. |
| equilibrium_tp.rs:277 (step_factor) | `+` to `*` | `2 * 2 + 1` and `2 + 2 + 1` are both exactly five in `f32` and `f64`. |
| equilibrium_tp.rs:287 (step_factor) | `>` to `>=` | Assigning an equal absolute value leaves `big` unchanged. |
| equilibrium_tp.rs:290 (step_factor) | `-` to `+` | Where the two conditions differ, `abs(dj - dln) <= 2 abs(dln)` and `-frac - floor > 9.2`, so the trace cap is above `4.6 / abs(dln)` and never below `lam1`, which is at most `min(1, 0.4 / abs(dln))`. |
| equilibrium_tp.rs:290 (step_factor) | `>` to `>=` | At `dj == dln` the positive numerator over zero is infinity, which never passes `next < lam2`. |
| equilibrium_tp.rs:292 (step_factor) | `<` to `<=` | Assigning an equal value leaves `lam2` unchanged. |
| float.rs:106 (from_f64) | `\|` to `^` | `0x7f80_0000` has only bits 23 to 30 and the other operand has only bits 0 to 22. |
| float.rs:118 (from_f64) | `<` to `<=` | At exponent 897 both branches give `shift = 29` and `base = 0`. |
| float.rs:123 (from_f64) | `\|` to `^` | `fraction` has only bits 0 to 51, so it shares no bit with `1 << 52`. |
| float.rs:130 (from_f64) | `\|` to `^` | `sign` is only bit 31 and every branch keeps `magnitude` below bit 31. |
| reaction.rs:470 (rate_of_progress) | `<` to `<=` | The extra case `v == 0` multiplies `forward` by `c^0`, which is exactly one for every accepted `c`. |
| reaction.rs:473 (rate_of_progress) | `>` to `>=` | The extra case `v == 0` multiplies `reverse` by `c^0`, which is exactly one for every accepted `c`. |
| rocket_frozen.rs:249 (max_flux) | `>` to `>=` | No bracket that the search can reach has `hi - lo == sqrt(EPSILON) * hi`, the only case where the two differ (see the next section). |
| solver.rs:68 (root) | `<` to `<=` | At `a == b` the swapped pair holds equal values, and `c > lo && c < hi` does not see the sign of a zero. |
| solver.rs:92 (root) | `>` to `>=` | Equal absolute values give the same `size`. |

## The tie in `max_flux`

The brackets of `max_flux` depend only on the sequence of results of `f1 >= f2`, not on the flux
values, so a walk that takes both results at every step covers every flux function. A program
outside the repository repeated the bracket arithmetic of `max_flux` in this way and tested each
final bracket for an exact tie:

| Type | Final brackets visited | Exact ties |
|---|---|---|
| `f32` | 208274 | 0 |
| `f64` | 401727306130 | 0 |

A change of the interval ends, of the golden-section constant or of the stop rule makes this
result out of date.
