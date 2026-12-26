# Methods: equilibrium_hs

## equilibrium_hp

Calculates the equilibrium at fixed enthalpy `h_r` (`H/R`, mol K) and pressure ratio. Find `t` with `F(t) = mixture_h_r(n_eq(t), t) - h_r = 0`, where `n_eq(t)` comes from `equilibrium_tp`.

Steps: check `h_r`, `p_ratio`, options, `n` and `work`. The search range is the common temperature range. Internal options use `max(tol, 64 eps)` and twice the iteration limit. Start at the midpoint with a warm start from the last converged `n`; walk toward the end selected by the sign of `F`, halving the distance; on a numerical failure refine between the last good and the failing point (at most 30 halvings); a cold retry from zero moles, then one more retry with a looser tolerance. A sign change gives the bracket to the private root solver; no sign change gives `NoSolution`. A last call of `equilibrium_tp` with the caller's options sets `n` for the returned `t`; `iterations` is the sum over all calls. Errors: `InvalidInput`, `NoSolution`, and those of `equilibrium_tp`.

Source: NASA RP-1311 part 1, equations (2.13a), (2.13b) and (2.14): the state of assigned enthalpy and pressure. The report solves ln T with the composition in one Newton step; the search above is this repository's own design.

## equilibrium_sp

As `equilibrium_hp` with `F(t) = mixture_s_r(n_eq(t), t, p_ratio) - s_r`, `s_r` in mol with the mixing term. Same search, same retries, same errors (`"s_r"` instead of `"h_r"`). Source: NASA RP-1311 part 1, equations (2.15a), (2.15b), (2.16) and (2.17); the search is as for `equilibrium_hp`.
