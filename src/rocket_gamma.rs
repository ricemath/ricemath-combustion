//! Ideal rocket relations for a perfect gas with a constant ratio of heat capacities `gamma`:
//! the characteristic velocity, the thrust coefficient, the exhaust velocity and the
//! isentropic area, pressure and Mach number relations.
//!
//! Status: planned. Row `ROCKET-IDEAL-GAMMA` writes this module and its test file
//! `tests/rocket_gamma.rs`, and sets `status: implemented` in `spec/rocket_gamma.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn characteristic_velocity<T: Float>(gamma: T, r_specific: T, t_c: T) -> Result<T, Error>
//! pub fn thrust_coefficient<T: Float>(gamma: T, pe_pc: T, pa_pc: T, area_ratio: T) -> Result<T, Error>
//! pub fn exhaust_velocity<T: Float>(gamma: T, r_specific: T, t_c: T, pe_pc: T) -> Result<T, Error>
//! pub fn area_ratio_from_mach<T: Float>(gamma: T, mach: T) -> Result<T, Error>
//! pub fn pressure_ratio_from_mach<T: Float>(gamma: T, mach: T) -> Result<T, Error>
//! pub fn mach_from_area_ratio<T: Float>(gamma: T, area_ratio: T, supersonic: bool) -> Result<T, Error>
//! ```
//!
//! Units: `r_specific` in J/(kg K), `t_c` in K, velocities in m/s; the other values are
//! ratios. Checks, in the order of the arguments (`Error::InvalidInput` with the argument
//! name): `gamma` finite and greater than 1; `r_specific`, `t_c`, `mach` finite and greater
//! than 0; `pe_pc` finite, greater than 0 and at most 1; `pa_pc` finite and at least 0;
//! `area_ratio` finite and at least 1.
//!
//! The method (design point D14): stable forms with `gm = gamma - 1`, `gp = gamma + 1`,
//! `L = -ln_1p(gm / 2)` (that is `ln(2 / gp)`, with no cancellation for `gamma` near 1);
//! `exp`, `ln`, `ln_1p`, `exp_m1`, `sqrt` are the `Float` methods:
//!
//! ```text
//! characteristic_velocity  = sqrt(r_specific t_c) / (sqrt(gamma) exp(gp / (2 gm) L))
//! exhaust_velocity         = sqrt(2 gamma / gm r_specific t_c (-exp_m1(gm / gamma ln pe_pc)))
//! thrust_coefficient       = sqrt(2 gamma^2 / gm exp(gp / gm L) (-exp_m1(gm / gamma ln pe_pc)))
//!                            + (pe_pc - pa_pc) area_ratio
//! area_ratio_from_mach     = exp(gp / (2 gm) (ln_1p(gm / 2 mach^2) + L)) / mach
//! pressure_ratio_from_mach = exp(-gamma / gm ln_1p(gm / 2 mach^2))
//! mach_from_area_ratio: area_ratio = 1 gives 1. Else the root of
//!     ln(area_ratio_from_mach(gamma, M)) - ln(area_ratio)
//!     supersonic: on [1, M_hi], M_hi = 2, doubled until the function is > 0 (at most 64 times)
//!     subsonic:   on [M_lo, 1], M_lo = 0.5, halved until the function is > 0 (at most 200 times)
//!     with crate::solver::root
//! ```
//!
//! Fixture rows: the functions of the same names (index `value`); the tolerance of each row
//! is `32 eps` times the condition scale of the formula (`|o| + sum |a_i do/da_i|`), so the
//! naive forms (`pow` of `2 / gp` at `gamma` near 1, `1 - pow(pe_pc, ..)`) can fail rows.
