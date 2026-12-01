//! Ideal rocket relations for a perfect gas with a constant ratio of heat capacities `gamma`:
//! the characteristic velocity, the thrust coefficient, the exhaust velocity and the
//! isentropic area, pressure and Mach number relations.
//!
//! Implemented by row `ROCKET-IDEAL-GAMMA`; validated in `tests/rocket_gamma.rs`.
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

use crate::error::{Error, check_positive, invalid};
use crate::float::Float;
use crate::solver::root;

/// Checks a finite lower bound, strict for gamma and inclusive for area ratios.
fn check_lower<T: Float>(name: &'static str, value: T, strict: bool) -> Result<(), Error> {
    if value.is_finite() && (value > T::ONE || (!strict && value == T::ONE)) {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and above the lower bound"))
    }
}

/// Checks an exit-to-chamber pressure ratio.
fn check_pressure<T: Float>(pe_pc: T) -> Result<(), Error> {
    check_positive("pe_pc", pe_pc)?;
    if pe_pc > T::ONE {
        return Err(invalid("pe_pc", "must be at most 1"));
    }
    Ok(())
}

/// Returns `c* = sqrt(R T_c) / [sqrt(gamma) (2/(gamma+1))^((gamma+1)/(2(gamma-1)))]`, in m/s.
/// Inputs are finite: `gamma > 1`, `r_specific > 0` in J/(kg K), `t_c > 0` in K.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument.
///
/// # Example
/// ```
/// let c = ricemath_combustion::rocket_gamma::characteristic_velocity(1.4, 287.0, 3000.0)?;
/// assert!(c > 1000.0 && c < 2000.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
pub fn characteristic_velocity<T: Float>(gamma: T, r_specific: T, t_c: T) -> Result<T, Error> {
    check_lower("gamma", gamma, true)?;
    check_positive("r_specific", r_specific)?;
    check_positive("t_c", t_c)?;
    let gm = gamma - T::ONE;
    let gp = gamma + T::ONE;
    let l = -(gm / T::TWO).ln_1p();
    Ok((r_specific * t_c).sqrt() / (gamma.sqrt() * (gp / (T::TWO * gm) * l).exp()))
}

/// Returns dimensionless `Cf = sqrt(2 gamma²/(gamma-1) (2/(gamma+1))^((gamma+1)/(gamma-1))
/// (1-pe_pc^((gamma-1)/gamma))) + (pe_pc-pa_pc) area_ratio`.
/// Inputs are finite: `gamma > 1`, `0 < pe_pc <= 1`, `pa_pc >= 0`, `area_ratio >= 1`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument.
///
/// # Example
/// ```
/// let cf = ricemath_combustion::rocket_gamma::thrust_coefficient(1.4, 1.0, 1.0, 1.0)?;
/// assert_eq!(cf, 0.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
pub fn thrust_coefficient<T: Float>(
    gamma: T,
    pe_pc: T,
    ambient_pc: T,
    area_ratio: T,
) -> Result<T, Error> {
    check_lower("gamma", gamma, true)?;
    check_pressure(pe_pc)?;
    if !(ambient_pc.is_finite() && ambient_pc >= T::ZERO) {
        return Err(invalid("pa_pc", "must be finite and at least 0"));
    }
    check_lower("area_ratio", area_ratio, false)?;
    let gm = gamma - T::ONE;
    let gp = gamma + T::ONE;
    let l = -(gm / T::TWO).ln_1p();
    Ok(
        (T::TWO * gamma * gamma / gm * (gp / gm * l).exp() * -(gm / gamma * pe_pc.ln()).exp_m1())
            .sqrt()
            + (pe_pc - ambient_pc) * area_ratio,
    )
}

/// Returns `u_e = sqrt(2 gamma/(gamma-1) R T_c (1-pe_pc^((gamma-1)/gamma)))`, in m/s.
/// Inputs are finite: `gamma > 1`, `r_specific > 0` in J/(kg K), `t_c > 0` in K,
/// and dimensionless `0 < pe_pc <= 1`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument.
///
/// # Example
/// ```
/// let u = ricemath_combustion::rocket_gamma::exhaust_velocity(1.4, 287.0, 3000.0, 1.0)?;
/// assert_eq!(u, 0.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
pub fn exhaust_velocity<T: Float>(gamma: T, r_specific: T, t_c: T, pe_pc: T) -> Result<T, Error> {
    check_lower("gamma", gamma, true)?;
    check_positive("r_specific", r_specific)?;
    check_positive("t_c", t_c)?;
    check_pressure(pe_pc)?;
    let gm = gamma - T::ONE;
    Ok((T::TWO * gamma / gm * r_specific * t_c * -(gm / gamma * pe_pc.ln()).exp_m1()).sqrt())
}

/// Returns A/A* = ((2/(gamma+1))(1+(gamma-1) M²/2))^((gamma+1)/(2(gamma-1))) / M.
/// Both inputs are dimensionless and finite: `gamma > 1`, `mach > 0`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument.
///
/// # Example
/// ```
/// let a = ricemath_combustion::rocket_gamma::area_ratio_from_mach(1.4, 1.0)?;
/// assert!((a - 1.0_f64).abs() <= 4.0 * f64::EPSILON);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
pub fn area_ratio_from_mach<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_lower("gamma", gamma, true)?;
    check_positive("mach", mach)?;
    let gm = gamma - T::ONE;
    let gp = gamma + T::ONE;
    let l = -(gm / T::TWO).ln_1p();
    Ok((gp / (T::TWO * gm) * ((gm / T::TWO * mach * mach).ln_1p() + l)).exp() / mach)
}

/// Returns `p/p_c = (1+(gamma-1) M²/2)^(-gamma/(gamma-1))`.
/// Both inputs and the result are dimensionless; inputs are finite: `gamma > 1`, `mach > 0`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument.
///
/// # Example
/// ```
/// let p = ricemath_combustion::rocket_gamma::pressure_ratio_from_mach(1.4, 1.0)?;
/// assert!(p > 0.5 && p < 0.6);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
pub fn pressure_ratio_from_mach<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_lower("gamma", gamma, true)?;
    check_positive("mach", mach)?;
    let gm = gamma - T::ONE;
    Ok((-gamma / gm * (gm / T::TWO * mach * mach).ln_1p()).exp())
}

/// Inverts A/A*(M) on the selected branch by solving `ln(A/A*(M)) - ln(area_ratio) = 0`.
/// Inputs and result are dimensionless: finite `gamma > 1`, finite `area_ratio >= 1`.
/// `supersonic` selects M > 1; otherwise M < 1. An area ratio of 1 returns M = 1.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for the first invalid argument, [`Error::NoSolution`]
/// if no bracket is found, or [`Error::NoConvergence`] if the root iteration limit is reached.
///
/// # Example
/// ```
/// assert_eq!(ricemath_combustion::rocket_gamma::mach_from_area_ratio(1.4, 1.0, true)?, 1.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
pub fn mach_from_area_ratio<T: Float>(
    gamma: T,
    area_ratio: T,
    supersonic: bool,
) -> Result<T, Error> {
    check_lower("gamma", gamma, true)?;
    check_lower("area_ratio", area_ratio, false)?;
    if area_ratio == T::ONE {
        return Ok(T::ONE);
    }
    let target = area_ratio.ln();
    let f = |mach| Ok(area_ratio_from_mach(gamma, mach)?.ln() - target);
    let (mut end, factor, limit) = if supersonic {
        (T::TWO, T::TWO, 64)
    } else {
        (T::HALF, T::HALF, 200)
    };
    for step in 0..=limit {
        if f(end)? > T::ZERO {
            return if supersonic {
                root(f, T::ONE, end)
            } else {
                root(f, end, T::ONE)
            };
        }
        if step < limit {
            end = end * factor;
        }
    }
    Err(Error::NoSolution {
        reason: "no Mach number bracket in the search range",
    })
}
