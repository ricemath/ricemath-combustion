# Methods: rocket_gamma

Ideal gas with a constant ratio of specific heats `gamma`, steady one-dimensional isentropic flow, stagnation (chamber) state `p_c`, `T_c`. Starting equations: energy `h + u^2/2 = h_c` with `h = cp T` and `cp = gamma R/(gamma - 1)`; the isentrope `T/T_c = (p/p_c)^((gamma-1)/gamma)`; mass flow `mdot = rho u A`, `rho = p/(R T)`; Mach number `M = u/sqrt(gamma R T)`. `R` is the specific gas constant in J/(kg K). The `_u` and `_propagate` forms give the same nominal result (see their `same-as` entries).

## characteristic_velocity

`c* = sqrt(R T_c) / (sqrt(gamma) (2/(gamma+1))^((gamma+1)/(2(gamma-1))))`, in m/s. Derivation: `c* = p_c A*/mdot`. At the throat `M = 1`, and the energy equation gives `T*/T_c = 2/(gamma+1)`; the isentrope gives `p*/p_c = (2/(gamma+1))^(gamma/(gamma-1))`. Then `mdot = p* A* sqrt(gamma/(R T*))`, which is `p_c A* sqrt(gamma/(R T_c)) (2/(gamma+1))^((gamma+1)/(2(gamma-1)))`. Divide `p_c A*` by it. Steps in the code: check `gamma > 1` (finite), `r_specific > 0`, `t_c > 0`; `gm = gamma-1`, `gp = gamma+1`, `l = -ln_1p(gm/2)` (this is `ln(2/gp)`); result `sqrt(R t_c) / (sqrt(gamma) exp(gp/(2 gm) l))`. Errors: `InvalidInput` for `"gamma"`, `"r_specific"`, `"t_c"` in that order.

## thrust_coefficient

`Cf = sqrt(2 gamma^2/(gamma-1) (2/(gamma+1))^((gamma+1)/(gamma-1)) (1 - pe_pc^((gamma-1)/gamma))) + (pe_pc - pa_pc) area_ratio`. Derivation: thrust `F = mdot u_e + (p_e - p_a) A_e` and `Cf = F/(p_c A*)`. The momentum term is `mdot u_e/(p_c A*) = u_e/c*`; with `u_e` from `exhaust_velocity` and `c*` from `characteristic_velocity` the ratio is the square root above. The pressure term is `(p_e/p_c - p_a/p_c) A_e/A*`. Steps: check `gamma`, `pe_pc` in (0, 1], `pa_pc >= 0` finite, `area_ratio >= 1`; the square root uses `exp_m1` for `1 - pe_pc^((gamma-1)/gamma)`. Errors: `InvalidInput` for `"gamma"`, `"pe_pc"`, `"pa_pc"`, `"area_ratio"` in that order.

## exhaust_velocity

`u_e = sqrt(2 gamma/(gamma-1) R T_c (1 - pe_pc^((gamma-1)/gamma)))`, in m/s. Derivation: the energy equation from the chamber at rest gives `u_e^2 = 2 cp (T_c - T_e)`; with `cp = gamma R/(gamma-1)` and the isentrope `T_e/T_c = pe_pc^((gamma-1)/gamma)` this is the formula. Steps: check `gamma`, `r_specific`, `t_c`, `pe_pc` in (0, 1]; the bracket is computed as `-expm1(((gamma-1)/gamma) ln pe_pc)`. Errors: `InvalidInput` in that order.

## area_ratio_from_mach

`A/A* = (1/M) ((2/(gamma+1))(1 + (gamma-1) M^2/2))^((gamma+1)/(2(gamma-1)))`. Derivation: `mdot` is the same at the section and at the throat, so `A/A* = (rho* u*)/(rho u)`. With `rho u = p M sqrt(gamma/(R T))`, `p/p_c = (T/T_c)^(gamma/(gamma-1))` and `T_c/T = 1 + (gamma-1) M^2/2` (energy equation with `u^2 = M^2 gamma R T`), the ratio reduces to the formula; the throat is the case `M = 1`. Steps: check `gamma`, `mach > 0`; compute in logarithms with `ln_1p` and one `exp`. Errors: `InvalidInput` for `"gamma"`, `"mach"`.

## pressure_ratio_from_mach

`p/p_c = (1 + (gamma-1) M^2/2)^(-gamma/(gamma-1))`. Derivation: `T_c/T = 1 + (gamma-1) M^2/2` as above and `p/p_c = (T/T_c)^(gamma/(gamma-1))` by the isentrope. Steps: check `gamma`, `mach > 0`; `exp(-gamma/(gamma-1) ln_1p((gamma-1) M^2/2))`. Errors: `InvalidInput` for `"gamma"`, `"mach"`.

## mach_from_area_ratio

Inverse of `area_ratio_from_mach` on one branch: the root of `f(M) = ln A/A*(M) - ln(area_ratio)`. Steps: check `gamma`, `area_ratio >= 1`; `area_ratio == 1` returns 1. Supersonic: start at `M = 2`, double up to 64 times until `f > 0`, then solve on `[1, M]`. Subsonic: start at `M = 0.5`, halve up to 200 times until `f > 0`, then solve on `[M, 1]`. The solver is the private root finder of the crate (at most 200 iterations). Errors: `InvalidInput` (`"gamma"`, `"area_ratio"`); `NoSolution` when no bracket is found; `NoConvergence` from the solver. Near `area_ratio = 1` the inverse is ill-conditioned because `dA/dM = 0` at `M = 1`.

## normal_shock

Returns `[M2, p2/p1, rho2/rho1, T2/T1, p02/p01]` for a stationary normal shock in a perfect gas. Derivation: mass `rho1 u1 = rho2 u2`, momentum `p1 + rho1 u1^2 = p2 + rho2 u2^2`, energy `cp T1 + u1^2/2 = cp T2 + u2^2/2`, `p = rho R T`. Solving for the upstream Mach number `M = M1` gives `p2/p1 = 1 + 2 gamma (M^2-1)/(gamma+1)`, `rho2/rho1 = (gamma+1) M^2/(2 + (gamma-1) M^2) = 1 + 2 (M^2-1)/((gamma+1) + (gamma-1)(M^2-1))`, `T2/T1 = (p2/p1)/(rho2/rho1)`, `M2^2 = (1 + (gamma-1)(M^2-1)/(gamma+1))/(p2/p1)`. The stagnation temperature is the same on both sides, so `p02/p01 = exp(-(s2-s1)/R)` and `(s2-s1)/R = ln(p2/p1)/(gamma-1) - gamma ln(rho2/rho1)/(gamma-1)`, which gives `p02/p01 = exp((gamma ln(rho2/rho1) - ln(p2/p1))/(gamma-1))`. Steps: check `gamma`, `mach >= 1`; `m2m1 = (M-1)(M+1)`; the two jumps as above; the last is computed with `ln_1p`. Errors: `InvalidInput` for `"gamma"`, `"mach"`.

## mach_from_shock_pressure_ratio

`M = sqrt(1 + (p2/p1 - 1)(gamma+1)/(2 gamma))`. Derivation: solve `p2/p1 = 1 + 2 gamma (M^2-1)/(gamma+1)` of `normal_shock` for `M^2`. Steps: check `gamma`, `p2_p1 >= 1`; the formula. Errors: `InvalidInput` for `"gamma"`, `"p2_p1"`.
