# Methods: flame

Products are given by the caller (no dissociation). Species lists are those of `thermo`; the caller keeps the element balance.

## mixture_u_r

`U/R = H/R - (sum_j n_j) t`, in mol K, with `H/R` from `mixture_h_r`. Derivation: for an ideal gas `U = H - N R t`; divide by `R`. Errors are those of `mixture_h_r`.

## flame_temperature_hp

Derivation: for a steady adiabatic flow at constant pressure with no work, the first law gives `H_in = H_out`. So the product temperature `T` solves `H_products(T) = H_reactants(t_reactants)` with `H/R = mixture_h_r`. Steps: check `reactants`, the common range (`NoSolution` if disjoint), `t_reactants`, `products`; compute the target; call the private root solver on `mixture_h_r(products, T) - target` over the common range. Errors: `InvalidInput`, `OutOfRange`, `NoSolution` (target not in range), `NoConvergence` after 200 iterations.

## flame_temperature_uv

As `flame_temperature_hp` with `U` in place of `H`. Derivation: in a closed adiabatic rigid vessel with no work the first law gives `U_in = U_out`; `U/R = mixture_u_r`.

## explosion_pressure_ratio

`p2/p1 = (sum products) t_products / ((sum reactants) t_reactants)`. Derivation: an ideal gas obeys `p V = N R T`; the vessel volume is the same before and after, so `p2/p1 = (N2 T2)/(N1 T1)`. Checks in order: `reactants`, `t_reactants`, `products` (same length), `t_products`. No species data.

## flame_temperature_hp_loss

As `flame_temperature_hp` with heat removed: `H_products(T)/R = H_reactants(t_reactants)/R - heat_loss_r`. Derivation: the first law `H_in - Q_loss = H_out`, divided by `R`. With zero loss the result is the same bits as `flame_temperature_hp`. Checks in order: `reactants`, common range, `t_reactants`, `products`, `heat_loss_r`.

## preheat_temperature_hp

Finds the reactant temperature `t` for a wanted product temperature `t_flame`: `H_reactants(t) = H_products(t_flame)`, the same first-law balance solved for the other side. Steps: compute the product enthalpy, then root-search the reactant temperature over the common range. Checks in order: `reactants`, `products`, common range, `t_flame`.

## cj_detonation

Gives `[M_cj, p2/p1, rho2/rho1, T2/T1]` of a Chapman-Jouguet detonation of a perfect gas with one `gamma` and `q_rt = q/(R_specific T1)`. The code computes `h = (gamma^2 - 1) q_rt / (2 gamma)`, `M = sqrt(1 + h) + sqrt(h)`, `m2 = M^2`, `p = (1 + gamma m2)/(gamma + 1)`, `rho = (gamma + 1) m2/(1 + gamma m2)`, `T = p (1 + gamma m2)/((gamma + 1) m2)`. Checks: `gamma` finite and > 1, `q_rt` finite and >= 0; a nonfinite result is `NoSolution`. The module comment says `M` is the root above 1 of `M^4 - 2(1 + 2h)M^2 + 1 = 0` from the conservation laws with `M2 = 1`; a full derivation of that quadratic is not written here. Gap: no source was read.
