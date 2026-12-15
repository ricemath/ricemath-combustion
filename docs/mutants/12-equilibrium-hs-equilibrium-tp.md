22 not caught before this row; 0 killed by this row; 22 listed as equivalent.

No line of `src/` is changed. Each mutant below gives the same result as the real code for every input. The test file `tests/mutants_12_equilibrium_hs_equilibrium_tp.rs` pins the real behaviour at the float.rs places.

| Location | Mutation | Reason |
|---|---|---|
| src/equilibrium_hs.rs:73 `temperature_root` | `fg > ZERO` to `>=` | When `fg` is zero the loop returns on its first line, so `end` is never used. |
| src/equilibrium_hs.rs:86 col 41 | `ft > ZERO` to `>=` | The test `ft == ZERO` is on the left of `\|\|`, so the right side runs only when `ft` is not zero. |
| src/equilibrium_hs.rs:86 col 59 | `fg > ZERO` to `>=` | `fg` is zero only when the loop has returned, and `fg` is set only to a nonzero `ft`. |
| src/equilibrium_hs.rs:105 col 49 | `ft > ZERO` to `>=` | Same as line 86: `ft == ZERO` is tested first. |
| src/equilibrium_hs.rs:105 col 67 | `fg > ZERO` to `>=` | Same as line 86: `fg` is never zero inside the loop. |
| src/equilibrium_hs.rs:193 `solve` | `tol > 64 EPS` to `>=` | When both are equal the two branches give the same value. |
| src/equilibrium_hs.rs:201 `solve` | `tol > 64 sqrt(EPS)` to `>=` | When both are equal the two branches give the same value. |
| src/equilibrium_tp.rs:189 `equilibrium_tp` | `term > size` to `>=` | When `term` equals `size` the fold returns the same value in both branches. |
| src/equilibrium_tp.rs:277 `step_factor` | `TWO + TWO` to `TWO * TWO` | 2 * 2 and 2 + 2 are both 4 exactly, so `five` is 5 in both. |
| src/equilibrium_tp.rs:287 | `mag > big` to `>=` | When `mag` equals `big` the assignment keeps the same value. |
| src/equilibrium_tp.rs:290 col 22 | `dj - dln` to `dj + dln` | The two tests differ only when `abs(dj) <= abs(dln)`; then `next >= 9.2 / (2 abs(dln))` is not below `lam1 = min(1, 2 / (5 abs(dln)))`, so `lam` is the same. |
| src/equilibrium_tp.rs:290 col 28 | `> ZERO` to `>= ZERO` | A zero denominator gives `next` infinite (the numerator is at least 9.2), which is not below `lam2`. |
| src/equilibrium_tp.rs:292 | `next < lam2` to `<=` | When `next` equals `lam2` the assignment keeps the same value. |
| src/float.rs:106 `from_f64` | `\|` to `^` | `0x7f80_0000` and the payload (below 2^23) share no bit, so `\|` and `^` agree. |
| src/float.rs:118 | `exponent < 897` to `<=` | At exponent 897 the first branch gives `(29, 0)`, the same as the second branch. |
| src/float.rs:123 | `\|` to `^` | `fraction` is below 2^52, so it shares no bit with `1 << 52`. |
| src/float.rs:130 | `\|` to `^` | `sign` is bit 31 only and `magnitude` is at most `0x7f80_0000`, so they share no bit. |
| src/reaction.rs:470 `rate_of_progress` | `v < ZERO` to `<=` | For `v == 0` the factor is `c.powf(0)`, which is exactly 1 for every finite `c`, so the product does not change. |
| src/reaction.rs:473 | `v > ZERO` to `>=` | For `v == 0` the factor is `c.powf(0)`, exactly 1, so the product does not change. |
| src/rocket_frozen.rs:249 `max_flux` | `hi - lo > tol` to `>=` | The loop stops only when the golden-section width falls to or below the tolerance; exact equality of a rounded width with `sqrt(EPS) * hi` does not occur on the fixed sequence of intervals. |
| src/solver.rs:68 `root` | `a < b` to `<=` | When `a` equals `b`, `(lo, hi)` is `(b, a)` or `(a, b)`, the same pair. |
| src/solver.rs:92 | `a.abs() > b.abs()` to `>=` | When the two are equal, `size` is the same value in both branches. |
