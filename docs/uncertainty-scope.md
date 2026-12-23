# Uncertain numbers: scope, limits and seams

<!-- Written by tools/oracle/gen_uncertainty_scope.py. Do not edit by hand: run the script again. -->

This page lists each public function of the library. A function is **in scope** for numbers
with an uncertainty when it takes real numbers (`f64` or `f32`) and returns a number or a small
record of numbers. It is **not in scope** when it is exact or integer, when it takes arrays or
callbacks, when it is a batch or SIMD function, or when it is a helper.

A plain call must not change. `tests/plain_api_unchanged.rs` pins the signatures and the result
bits. `tests/uncertainty_scope.rs` checks that this table has each public function of `src/`.

## Public functions

| Function | Module | Scope | Reason or limits |
|---|---|---|---|
| `batch_kernel` | batch | not in scope | helper: kernel name or kernel switch, no real input |
| `nasa7_cp_r_batch` | batch | not in scope | batch function (arrays, SIMD kernel) |
| `nasa7_h_rt_batch` | batch | not in scope | batch function (arrays, SIMD kernel) |
| `force_scalar_kernel` | batch | not in scope | helper: kernel name or kernel switch, no real input |
| `equilibrium_condensed_work_len` | equilibrium_condensed | not in scope | exact integer function: sizes in, size out |
| `equilibrium_condensed_tp` | equilibrium_condensed | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `equilibrium_derivatives_work_len` | equilibrium_derivatives | not in scope | exact integer function: sizes in, size out |
| `equilibrium_derivatives` | equilibrium_derivatives | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `equilibrium_sound_speed` | equilibrium_derivatives | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `equilibrium_hp` | equilibrium_hs | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `equilibrium_sp` | equilibrium_hs | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `equilibrium_ions_work_len` | equilibrium_ions | not in scope | exact integer function: sizes in, size out |
| `equilibrium_ions_tp` | equilibrium_ions | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `equilibrium_newton_work_len` | equilibrium_newton | not in scope | exact integer function: sizes in, size out |
| `equilibrium_newton_tp` | equilibrium_newton | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `equilibrium_newton_hp` | equilibrium_newton | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `equilibrium_newton_sp` | equilibrium_newton | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `equilibrium_work_len` | equilibrium_tp | not in scope | exact integer function: sizes in, size out |
| `equilibrium_tp` | equilibrium_tp | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `falloff_rate_lindemann` | falloff | in scope | k0 > 0, kinf > 0 (finite); m finite and >= 0; result finite |
| `falloff_rate_troe` | falloff | in scope | as lindemann; t > 0; a finite; t3 > 0; t1 > 0; optional t2 finite; Fcent finite and > 0 |
| `falloff_rate_sri` | falloff | in scope | as lindemann; t > 0; a, b, e finite; c > 0; d > 0; base finite and > 0 |
| `mixture_u_r` | flame | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `flame_temperature_hp` | flame | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `flame_temperature_uv` | flame | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `explosion_pressure_ratio` | flame | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `flame_temperature_hp_loss` | flame | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `preheat_temperature_hp` | flame | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `cj_detonation` | flame | in scope | gamma finite and > 1; q_rt finite and >= 0 |
| `solve_dense` | linalg | not in scope | takes arrays (matrix and right side), works in place |
| `mixture_cp_r` | mixture | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `mixture_h_r` | mixture | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `mixture_s_r` | mixture | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `temperature_from_enthalpy` | mixture | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `temperature_from_entropy` | mixture | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `element_totals` | reaction | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `stoichiometric_ratio` | reaction | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `equivalence_ratio` | reaction | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `reaction_h_r` | reaction | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `reaction_ln_kp` | reaction | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `reaction_s_r` | reaction | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `reaction_cp_r` | reaction | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `reaction_ln_kc` | reaction | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `arrhenius_rate` | reaction | in scope | a > 0; b, ea_r finite; t > 0; result finite |
| `reverse_rate_constant` | reaction | in scope | kf finite and >= 0; ln_kc finite; result finite |
| `rate_of_progress` | reaction | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `reflected_shock` | reflected_shock | in scope | gamma finite and > 1; mach finite and >= 1 |
| `rocket_finite_area` | rocket_finite_area | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `rocket_finite_area_with_options` | rocket_finite_area | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `frozen_gamma` | rocket_frozen | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `frozen_sound_speed` | rocket_frozen | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `rocket_frozen` | rocket_frozen | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |
| `characteristic_velocity` | rocket_gamma | in scope | gamma finite and > 1; r_specific > 0; t_c > 0 |
| `thrust_coefficient` | rocket_gamma | in scope | gamma finite and > 1; 0 < pe_pc <= 1; pa_pc finite and >= 0; area_ratio finite and >= 1 |
| `exhaust_velocity` | rocket_gamma | in scope | gamma finite and > 1; r_specific > 0; t_c > 0; 0 < pe_pc <= 1 |
| `area_ratio_from_mach` | rocket_gamma | in scope | gamma finite and > 1; mach > 0 |
| `pressure_ratio_from_mach` | rocket_gamma | in scope | gamma finite and > 1; mach > 0 |
| `mach_from_area_ratio` | rocket_gamma | in scope | gamma finite and > 1; area_ratio finite and >= 1; supersonic is a flag (not a real number) |
| `normal_shock` | rocket_gamma | in scope | gamma finite and > 1; mach finite and >= 1 |
| `mach_from_shock_pressure_ratio` | rocket_gamma | in scope | gamma finite and > 1; p2_p1 finite and >= 1 |
| `rocket_shifting` | rocket_shifting | not in scope | takes arrays (amounts, coefficients) or callbacks (thermo data), not only real numbers |

## Seams of the functions in scope

A seam is a place where a formula, a table row, a clamp or a regime changes, or where the
limits end. The step is the difference between the value that the code gives at the seam and
the limit of the formula next to it. The slopes are one-sided, taken at a distance of 1e-20.
All values are calculated with mpmath at 50 digits, from formulas in the script, with gamma
= 1.4 where a gas is needed. The typical std_dev is 5 % of the result at the typical point
named in the last column. By rule, the result is a corner when the step is at most 1 % of the
typical std_dev, else a jump. The only rows marked jump are the choices of the caller (an
optional argument given or not), not points on a real input axis.

| Function | Seam | Step | Slope on the lower side | Slope on the upper side | Typical std_dev | Result | Note |
|---|---|---|---|---|---|---|---|
| `falloff_rate_lindemann` | m = 0 (the code returns 0) | 1.5e-37 | outside the limits (m < 0 is an error) | 1500.0 | 2912.6214 | corner | typical point m = 40 |
| `falloff_rate_troe` | m = 0 (the code returns 0) | 1.4578966e-37 | outside the limits (m < 0 is an error) | 1444.7953 | 1810.176 | corner | typical point m = 40 |
| `falloff_rate_sri` | m = 0 (the code returns 0) | 2.9925446e-37 | outside the limits (m < 0 is an error) | 2991.682 | 5443.8143 | corner | typical point m = 40 |
| `falloff_rate_troe` | t2 absent against t2 = 1e6 K | 0.0 | same formula | same formula | 1810.176 | corner | t2 -> infinity removes the term |
| `falloff_rate_troe` | t2 absent against t2 = 5000 K | 483.7886 | same formula | same formula | 1810.176 | jump | a caller choice, not a point on a real axis |
| `mach_from_area_ratio` | area_ratio = 1 (code returns 1) | 1.0954451e-20 | outside the limits (area_ratio < 1 is an error) | unbounded (grows as 1/sqrt(distance)) | 0.15873901 | corner (slope unbounded on the right) | typical point area_ratio = 5; supersonic branch (the subsonic branch has the same value and a slope of the other sign) |
| `normal_shock` | mach = 1, M2 (code returns 1) | 1.0e-40 | outside the limits (mach < 1 is an error) | -1.0 | 0.028867513 | corner | typical point mach = 2 |
| `normal_shock` | mach = 1, p2/p1 (code returns 1) | 2.3333333e-40 | outside the limits (mach < 1 is an error) | 2.3333333 | 0.225 | corner | typical point mach = 2 |
| `mach_from_shock_pressure_ratio` | p2_p1 = 1 | 4.2857143e-41 | outside the limits (p2_p1 < 1 is an error) | 0.42857143 | 0.10522086 | corner | typical point p2_p1 = 5 |
| `reflected_shock` | mach = 1, Mr | 1.0e-40 | outside the limits (mach < 1 is an error) | 1.0 | 0.08660254 | corner | typical point mach = 2 |
| `reflected_shock` | mach = 1, p5/p2 | 2.3333333e-40 | outside the limits (mach < 1 is an error) | 2.3333333 | 0.16666667 | corner | typical point mach = 2 |
| `cj_detonation` | q_rt = 0 (Mach 1) | 5.8554004e-21 | outside the limits (q_rt < 0 is an error) | unbounded (grows as 1/sqrt(distance)) | 0.19780287 | corner (slope unbounded on the right) | typical point q_rt = 10 |
| `exhaust_velocity` | pe_pc = 1 (upper limit) | 1.3552859e-17 | unbounded (grows as 1/sqrt(distance)) | outside the limits (pe_pc > 1 is an error) | 108.44525 | corner (slope unbounded on the left) | typical point pe_pc = 0.01 |
| `thrust_coefficient` | pe_pc = 1 (upper limit) | 9.6835651e-21 | unbounded (grows as 1/sqrt(distance)) | outside the limits (pe_pc > 1 is an error) | 0.079984504 | corner (slope unbounded on the left) | typical point pe_pc = 0.01 |
| `reverse_rate_constant` | kf = 0 | 1.3533528e-41 | outside the limits (kf < 0 is an error) | 0.13533528 | 10.150146 | corner | typical point kf = 1500, ln_kc = 2 |

Functions in scope with no seam inside their limits (a smooth formula, no table, no clamp):
`arrhenius_rate`, `characteristic_velocity`, `area_ratio_from_mach`, `pressure_ratio_from_mach`.

The functions `falloff_rate_lindemann`, `falloff_rate_troe` and `falloff_rate_sri` return 0 at
`m = 0` by a separate branch; the step above shows that this branch joins the formula.
`mach_from_area_ratio` returns 1 at `area_ratio = 1` by a separate branch, and finds the root by
a search for the other values; the root is the same function on both sides of the branch.
