17 previously missed; 0 killed by this row; 17 equivalent.

No line of `src/` is changed. The new test file `tests/mutants_8_equilibrium_hs_equilibrium_tp.rs`
pins the zero-coefficient behaviour of `rate_of_progress` that makes the two `reaction.rs`
mutants equal to the real code.

Each mutant was checked by hand at its current line (lines have not moved since commit
608b6d656d). The entries for `equilibrium_hs.rs`, `equilibrium_tp.rs` and `solver.rs` are the same
mutants that `docs/mutants/7-equilibrium-hs-equilibrium-tp.md` lists, and the reasons are the
same.

## Equivalent mutations

| Location | Mutation | Code fact |
|---|---|---|
| equilibrium_hs.rs:73 (temperature_root) | `>` to `>=` | When `fg` is zero the loop returns `good` at its first check before `end` is used, so the choice of `end` has no effect. |
| equilibrium_hs.rs:86 (temperature_root) | first `>` to `>=` (on `ft`) | `ft > 0` and `ft >= 0` differ only at `ft == 0`, which the preceding `ft == T::ZERO \|\|` already accepts. |
| equilibrium_hs.rs:86 (temperature_root) | second `>` to `>=` (on `fg`) | `fg` is never zero here: a zero `fg` returns at the top of the loop, and `fg` takes only a value `ft` that was not zero. |
| equilibrium_hs.rs:105 (temperature_root) | first `>` to `>=` (on `ft`) | Same as line 86: `ft == 0` is already accepted by the preceding `ft == T::ZERO \|\|`. |
| equilibrium_hs.rs:105 (temperature_root) | second `>` to `>=` (on `fg`) | Same as line 86: `fg` is never zero inside the refining loop. |
| equilibrium_hs.rs:193 (solve) | `>` to `>=` | At `options.tol == 64 * EPSILON` both branches give the same value. |
| equilibrium_hs.rs:201 (solve) | `>` to `>=` | At `options.tol == 64 * sqrt(EPSILON)` both branches give the same value. |
| equilibrium_tp.rs:189 (equilibrium_tp) | `>` to `>=` | Equal nonnegative magnitudes (`abs` or `exp * abs`, never `-0.0`) give the same convergence size. |
| equilibrium_tp.rs:277 (step_factor) | first `+` to `*` | `2 * 2 + 1` and `2 + 2 + 1` are both exactly five in `f32` and `f64`. |
| equilibrium_tp.rs:287 (step_factor) | `>` to `>=` | Assigning an equal absolute magnitude leaves `big` unchanged. |
| equilibrium_tp.rs:290 (step_factor) | `-` to `+` | Where the predicates disagree, `abs(dj - dln) <= 2 abs(dln)` and the trace numerator `-frac - floor` is at least `-ln(1e-8) - 9.2103404 > 9.2`, so the trace cap is at least `4.6 / abs(dln)` and never under `lam1 = min(1, 0.4 / abs(dln))`. |
| equilibrium_tp.rs:290 (step_factor) | `>` to `>=` | At `dj == dln` the positive numerator divided by zero is infinity (or NaN), which never passes `next < lam2`. |
| equilibrium_tp.rs:292 (step_factor) | `<` to `<=` | Assigning an equal value leaves `lam2` unchanged. |
| reaction.rs:470 (rate_of_progress) | `<` to `<=` | The extra case `v == 0` (also `-0.0`) multiplies `forward` by `c.powf(-v) = c^0`, which is exactly one for every finite `c` (zero included), so `forward` keeps its bits. |
| rocket_frozen.rs:249 (max_flux) | `>` to `>=` | The two differ only when `hi - lo == sqrt(EPSILON) * hi` exactly at the stop check; in `f64` this needs `lo = hi * (1 - 2^-26)`, so `hi` must have its 26 low fraction bits zero. A search over 1.75e8 quadratic peaks (`f64`) and in `f32` over 7e5 quadratic peaks and 2e5 pseudo-random flux functions found no such bracket, so no test input is known that tells them apart. |
| solver.rs:68 (root) | `<` to `<=` | At `a == b` the swapped pair holds equal values, and the strict check `c > lo && c < hi` gives the same result for `+0.0` and `-0.0`. |
| solver.rs:92 (root) | `>` to `>=` | Equal absolute values give the same `size`. |

## Mutant with a test run over 120 seconds

| Location | Mutation | Has an iteration limit? |
|---|---|---|
| reaction.rs:473 (rate_of_progress) | `>` to `>=` | Yes: the loop is a `for` over `conc.iter().zip(nu)`, so it runs `conc.len()` times and the mutation cannot make it run without end. The mutant is also equivalent: the extra case `v == 0` multiplies `reverse` by `c.powf(v) = c^0 = 1`. Because the mutant gives the same bits as the real code, the time-out cannot come from a change of behaviour; it came from the run time of the test suite under the mutation tool. |

The mutation tool was not run in this row (it needs an approval that the session cannot give); the
table above is the result of the manual check that step 1 of the row allows.
