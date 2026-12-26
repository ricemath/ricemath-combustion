# Methods: mixture

Moles `n` (one finite value >= 0 per species, positive sum) are in the unit of the caller; the sums run over the species in order with one plain accumulation each. `t` in K, finite, > 0, in every species range. Errors: `InvalidInput "n"` then `"t"`; `OutOfRange "t"`.

## mixture_cp_r

`Cp/R = sum_j n_j cp_j/R`. Definition: the heat capacity of an ideal-gas mixture is the sum of the species heat capacities.

## mixture_h_r

`H/R = t sum_j n_j h_j/(R t)`, in mol K. Definition: the enthalpy of an ideal-gas mixture is the sum of the species enthalpies.

## mixture_s_r

`S/R = sum over n_j > 0 of n_j (s_j/R - ln(n_j/n) - ln p_ratio)`, `n = sum n_j`; `p_ratio` finite and > 0 (checked after `n` and `t`, before the species ranges). A species with zero moles adds nothing. Source: NASA RP-1311 part 1, equations (2.16) and (2.17). The report has no mixing term for condensed species; the code applies it to every species.

## temperature_from_enthalpy

Finds `t` in the common range (largest `t_low`, smallest `t_high`) with `mixture_h_r(n, t) = h_r`. Definition: the inverse of `mixture_h_r` at fixed composition. Steps: check `n`, `h_r` finite; `NoSolution` when the ranges do not overlap or `h_r` is outside the values at the range ends; bracketing root search (`solver.rs`), at most 200 iterations (`NoConvergence`); the answer is within about `4 eps t` of the root of the computed function.

## temperature_from_entropy

As `temperature_from_enthalpy` with `mixture_s_r(n, t, p_ratio) - s_r`; checks `n`, `s_r`, `p_ratio` in order. Definition: the inverse of `mixture_s_r` at fixed composition and pressure.
