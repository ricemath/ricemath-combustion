21 previously missed; 2 killed by this row; 19 equivalent.

Only a test module (`src/thermo.rs`) and the new test file
`tests/mutants_7_equilibrium_hs_equilibrium_tp.rs` are changed.

## Killed

| Location | Mutation | Test |
|---|---|---|
| thermo.rs:56 (common_range) | `>` to `>=` | `thermo::tests::equal_bounds_keep_the_first_species_bound`: a later lower bound `-0.0` equal to `+0.0` replaces it and changes the sign bit of the result. |
| thermo.rs:59 (common_range) | `<` to `<=` | Same test: a later upper bound `-0.0` equal to `+0.0` replaces it and changes the sign bit of the result. |

## Equivalent mutations

| Location | Mutation | Code fact |
|---|---|---|
| equilibrium_hs.rs:73 (temperature_root) | `>` to `>=` | When `fg` is zero the loop returns `good` at its first check before `end` is used, so the choice of `end` has no effect. |
| equilibrium_hs.rs:86 (temperature_root) | first `>` to `>=` (on `ft`) | `ft > 0` and `ft >= 0` differ only at `ft == 0`, which the preceding `ft == T::ZERO ||` already accepts. |
| equilibrium_hs.rs:86 (temperature_root) | second `>` to `>=` (on `fg`) | `fg` is never zero here: a zero `fg` returns at the top of the loop, and `fg` takes only a value `ft` that was not zero. |
| equilibrium_hs.rs:105 (temperature_root) | first `>` to `>=` (on `ft`) | Same as line 86: `ft == 0` is already accepted by the preceding `ft == T::ZERO ||`. |
| equilibrium_hs.rs:105 (temperature_root) | second `>` to `>=` (on `fg`) | Same as line 86: `fg` is never zero inside the refining loop. |
| equilibrium_hs.rs:193 (solve) | `>` to `>=` | At `options.tol == 64 * EPSILON` both branches give the same value. |
| equilibrium_hs.rs:201 (solve) | `>` to `>=` | At `options.tol == 64 * sqrt(EPSILON)` both branches give the same value. |
| equilibrium_tp.rs:189 (equilibrium_tp) | `>` to `>=` | Equal nonnegative magnitudes (`abs` or `exp * abs`, never `-0.0`) give the same convergence size. |
| equilibrium_tp.rs:277 (step_factor) | first `+` to `*` | `2 * 2 + 1` and `2 + 2 + 1` are both exactly five in `f32` and `f64`. |
| equilibrium_tp.rs:287 (step_factor) | `>` to `>=` | Assigning an equal absolute magnitude leaves `big` unchanged. |
| equilibrium_tp.rs:290 (step_factor) | `-` to `+` | Where the predicates disagree, `abs(dj - dln) <= 2 abs(dln)` and the trace numerator `-frac - floor` is at least `-ln(1e-8) - 9.2103404 > 9.2`, so the trace cap is at least `4.6 / abs(dln)` and never under `lam1 = min(1, 0.4 / abs(dln))`. |
| equilibrium_tp.rs:290 (step_factor) | `>` to `>=` | At `dj == dln` the positive numerator divided by zero is infinity (or NaN), which never passes `next < lam2`. |
| equilibrium_tp.rs:292 (step_factor) | `<` to `<=` | Assigning an equal value leaves `lam2` unchanged. |
| float.rs:106 (from_f64) | `\|` to `^` | `0x7f80_0000` has only bits 23 to 30, and `(fraction >> 29) \| 0x0040_0000` has only bits 0 to 22, so OR and XOR are equal. |
| float.rs:118 (from_f64) | `<` to `<=` (`exponent < 897`) | At exponent 897 both branches give `shift = 926 - 897 = 29` and `base = (897 - 897) << 23 = 0`. |
| float.rs:123 (from_f64) | `\|` to `^` | `fraction` has only bits 0 to 51, so OR and XOR with `1 << 52` are equal. |
| float.rs:130 (from_f64) | `\|` to `^` | `sign` is only bit 31 and every branch keeps `magnitude` at most `0x7fff_ffff`, below bit 31, so OR and XOR are equal. |
| solver.rs:68 (root) | `<` to `<=` | At `a == b` the swapped pair holds equal values, and the strict check `c > lo && c < hi` gives the same result for `+0.0` and `-0.0`. |
| solver.rs:92 (root) | `>` to `>=` | Equal absolute values give the same `size`. |

The test file `tests/mutants_7_equilibrium_hs_equilibrium_tp.rs` checks `from_f64` against the
correctly rounded parse of the exact decimal value at the exponent limits 873 and 897. These are the limits of the float.rs:118 mutant,
and the checks show that both sides of each limit give the cast result.
