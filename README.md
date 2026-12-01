# ricemath-combustion

Combustion thermochemistry in Rust for `f32` and `f64`: ideal-gas species data in the NASA 7-term
and 9-term polynomial forms (the caller gives the coefficients), mixture properties, element and
stoichiometry calculations, gas-phase chemical equilibrium by Gibbs-energy minimization at fixed
`(T, p)`, `(H, p)` and `(S, p)`, adiabatic flame temperatures, and ideal rocket performance
(constant gamma, frozen and shifting equilibrium). `no_std`, no allocation (the caller gives the work
memory as slices), no unsafe code, results bit-identical on every platform (all transcendental math
through `libm`).

## Status: release 0.1 prepared, nothing published

All planned 0.1 rows are complete. Nothing is published; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 40 digits (two independent calculations that
must agree), against numpy and scipy in float64 where they have an independent method (the dense
solve and the equilibrium at fixed `T` and `p`), and by properties (derivatives, round trips,
element balance, f32 against f64).

The crate holds no species data. The test species are synthetic (elements X, Y, Z).

```rust
use ricemath_combustion::{Nasa7, Thermo, mixture_cp_r};

// One species with cp/R = 3.5 + 0.0005 t (the same coefficients on both intervals).
let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
let sp = Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap();
assert!((sp.cp_r(1000.0).unwrap() - 4.0).abs() < 1e-12);
let cp = mixture_cp_r(&[sp], &[2.0], 1000.0).unwrap();
assert!((cp - 8.0).abs() < 1e-12);
```

Units: temperatures in K; enthalpies and entropies divided by the gas constant `R`; pressures as
ratios; velocities in m/s with molar masses in kg/mol (`GAS_CONSTANT` in J/(mol K)).

## Functions

Worst agreement is the maximum fixture error in units of its bound, shown as f64 / f32.

| Item | Gives | Input range | Worst (f64 / f32) |
|---|---|---|---:|
| `Nasa7` | NASA 7-term species data | `t_low > 0`, `t_mid > t_low`, `t_high > t_mid`; evaluation in `[t_low, t_high]` K | 1.523 / 1.037 |
| `Nasa7::new` | Checked species data | Two intervals; finite coefficients | 0.000 / 0.000 |
| `Nasa9` | NASA 9-term species data | 1–3 intervals; positive increasing bounds; evaluation within bounds | 0.917 / 0.781 |
| `Nasa9::new` | Checked species data | 1–3 intervals; finite coefficients | 0.000 / 0.000 |
| `solve_dense` | Solves dense linear system in place | Order `n`; matrix `n*n`, vector `n` | 0.415 / 0.253 |
| `mixture_cp_r` | Mixture heat capacity divided by R | Nonnegative moles with positive sum; valid species temperature | 0.895 / 0.659 |
| `mixture_h_r` | Mixture enthalpy divided by R | Nonnegative moles with positive sum; valid species temperature | 1.503 / 0.596 |
| `mixture_s_r` | Mixture entropy divided by R | Positive pressure ratio; valid species temperature | 0.940 / 1.410 |
| `temperature_from_enthalpy` | Temperature at target enthalpy | Target within enthalpy over common species range | 0.663 / 0.586 |
| `temperature_from_entropy` | Temperature at target entropy | Positive pressure ratio; target within common species range | 0.727 / 0.606 |
| `element_totals` | Element amounts from formula and moles | Finite formula and nonnegative moles | 0.549 / 0.281 |
| `stoichiometric_ratio` | Stoichiometric oxidizer/fuel ratio | Fuel and oxidizer valence sums have opposite signs | 0.488 / 0.252 |
| `equivalence_ratio` | Equivalence ratio | Positive oxidizer ratio; valid valence sums | 0.325 / 0.168 |
| `reaction_h_r` | Reaction enthalpy divided by R | Valid species temperature | 0.439 / 0.592 |
| `reaction_ln_kp` | Natural log of equilibrium constant | Valid species temperature | 0.368 / 0.425 |
| `equilibrium_work_len` | Required work-slice length | Element and species counts | 0.000 / 0.000 |
| `equilibrium_tp` | Equilibrium moles at fixed T and pressure | Common species temperature range; positive pressure ratio | 0.001 / 0.621 |
| `equilibrium_hp` | Equilibrium at fixed enthalpy and pressure | Target within common species temperature range; positive pressure ratio | 0.000 / 0.058 |
| `equilibrium_sp` | Equilibrium at fixed entropy and pressure | Target within common species temperature range; positive pressure ratio | 0.000 / 0.008 |
| `mixture_u_r` | Mixture internal energy divided by R | Valid species temperature; nonnegative moles | 0.012 / 0.038 |
| `flame_temperature_hp` | Constant-pressure flame temperature | Reactant and product states within common range | 0.238 / 0.303 |
| `flame_temperature_uv` | Constant-volume flame temperature | Reactant and product states within common range | 0.302 / 0.259 |
| `explosion_pressure_ratio` | Closed-vessel pressure ratio | Positive product temperature; valid reactants and products | 0.221 / 0.171 |
| `characteristic_velocity` | Ideal rocket characteristic velocity | `gamma > 1`, positive gas constant and chamber temperature | 0.844 / 0.685 |
| `area_ratio_from_mach` | Area ratio from Mach number | `gamma > 1`, `mach >= 1` | 0.985 / 0.591 |
| `pressure_ratio_from_mach` | Pressure ratio from Mach number | `gamma > 1`, `mach >= 1` | 0.406 / 0.768 |
| `mach_from_area_ratio` | Mach number from area ratio | `gamma > 1`, `area_ratio >= 1`; selected branch | 1.736 / 2.562 |
| `exhaust_velocity` | Ideal exhaust velocity | `gamma > 1`, positive gas constant and temperature, `0 < pe_pc <= 1` | 0.372 / 0.267 |
| `thrust_coefficient` | Ideal thrust coefficient | `gamma > 1`, `0 < pe_pc <= 1`, nonnegative ambient ratio and area | 0.586 / 0.447 |
| `frozen_gamma` | Frozen heat-capacity ratio | Nonnegative moles with positive sum; valid species temperature | 0.000 / 0.012 |
| `frozen_sound_speed` | Frozen sound speed | Positive molar masses; valid species temperature | 0.010 / 0.015 |
| `rocket_frozen` | Frozen rocket performance | Common species temperature range; positive chamber pressure ratio | 0.047 / 0.143 |
| `rocket_shifting` | Shifting-equilibrium rocket performance | Equilibrium chamber and expansion states in common species range | 0.421 / 0.647 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
