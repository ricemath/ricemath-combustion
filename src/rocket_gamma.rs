//! Ideal rocket relations for a perfect gas with a constant ratio of heat capacities `gamma`:
//! the characteristic velocity, the thrust coefficient, the exhaust velocity and the
//! isentropic area, pressure and Mach number relations, plus normal shocks.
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
//! pub fn normal_shock<T: Float>(gamma: T, mach: T) -> Result<[T; 5], Error>
//! pub fn mach_from_shock_pressure_ratio<T: Float>(gamma: T, p2_p1: T) -> Result<T, Error>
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

//! Normal shocks (`NORMAL-SHOCK-IDEAL-GAMMA`, `tests/normalshock.rs`): check
//! finite `gamma > 1`, then finite `mach >= 1` or finite `p2_p1 >= 1`.
//! In operation order: `gm = gamma - 1`, `gp = gamma + 1`,
//! `m2m1 = (mach - 1)(mach + 1)`, `dp = 2(gamma/gp)m2m1`,
//! `dr = 2 m2m1/(gp + gm m2m1)`, `p = 1 + dp`, `rho = 1 + dr`,
//! `M2 = sqrt((1 + gm/gp m2m1)/p)`, `T2/T1 = p/rho`,
//! `p02/p01 = exp((gamma ln_1p(dr) - ln_1p(dp))/gm)`.
//! These are the mass, momentum and energy jump relations; the inverse is
//! `sqrt(1 + (p2_p1 - 1)((gamma + 1)/gamma/2))`.
//! Bounds: 32 eps times `|o| + |gamma do/dgamma| + |input do/dinput|`.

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
/// # Usage
///
/// Use this for chamber characteristic velocity with constant `gamma`; use
/// [`crate::rocket_frozen()`] when heat capacity varies with temperature.
/// All inputs are finite: dimensionless `gamma > 1`, `r_specific > 0` in J/(kg K),
/// and `t_c > 0` in K. The result is in m/s.
/// Supply the specific gas constant, not the molar gas constant; `gamma = 1` is invalid.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid input, checked in order:
/// `"gamma"` nonfinite or at most 1; `"r_specific"` nonfinite or nonpositive;
/// `"t_c"` nonfinite or nonpositive.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::characteristic_velocity;
/// let c = characteristic_velocity(1.4_f64, 287.0, 3000.0)?;
/// let cooler = characteristic_velocity(1.4, 287.0, 750.0)?;
/// assert!((c - 2.0 * cooler).abs() <= 32.0 * f64::EPSILON * c);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # References
///
/// - Sutton, G. P. (not checked), missing; read: none.
/// - Method: `docs/methods/rocket_gamma.md#characteristic_velocity`.
/// - Status: complete.
///
/// # See also
///
/// [`exhaust_velocity`] gives exit speed; [`thrust_coefficient`] includes ambient pressure;
/// [`crate::rocket_frozen()`] allows variable heat capacity.
pub fn characteristic_velocity<T: Float>(gamma: T, r_specific: T, t_c: T) -> Result<T, Error> {
    check_lower("gamma", gamma, true)?;
    check_positive("r_specific", r_specific)?;
    check_positive("t_c", t_c)?;
    let gm = gamma - T::ONE;
    let gp = gamma + T::ONE;
    let l = -(gm / T::TWO).ln_1p();
    crate::error::finite_result(
        (r_specific * t_c).sqrt() / (gamma.sqrt() * (gp / (T::TWO * gm) * l).exp()),
    )
}

/// Returns dimensionless `Cf = sqrt(2 gamma²/(gamma-1) (2/(gamma+1))^((gamma+1)/(gamma-1))
/// (1-pe_pc^((gamma-1)/gamma))) + (pe_pc-pa_pc) area_ratio`.
/// Inputs are finite: `gamma > 1`, `0 < pe_pc <= 1`, `pa_pc >= 0`, `area_ratio >= 1`.
///
/// # Usage
///
/// Use this for constant-gamma thrust including the ambient-pressure correction;
/// use [`exhaust_velocity`] when only the exit speed is needed.
/// All inputs are finite: `gamma > 1`, `0 < pe_pc <= 1`, `ambient_pc >= 0`,
/// and `area_ratio = A_exit/A_throat >= 1`; all are dimensionless.
/// `ambient_pc` is ambient/chamber pressure (called `pa_pc` in errors).
/// Use exit/chamber pressure, not its reciprocal; `pe_pc = 1` gives zero momentum thrust.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid input, checked in order:
/// `"gamma"` nonfinite or at most 1; `"pe_pc"` nonfinite or outside `(0, 1]`;
/// `"pa_pc"` for nonfinite or negative `ambient_pc`;
/// `"area_ratio"` nonfinite or less than 1.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::thrust_coefficient;
/// let cf = thrust_coefficient(1.4, 1.0, 1.0, 1.0)?;
/// assert_eq!(cf, 0.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # References
///
/// - Sutton, G. P. (not checked), missing; read: none.
/// - Method: `docs/methods/rocket_gamma.md#thrust_coefficient`.
/// - Status: complete.
///
/// # See also
///
/// [`exhaust_velocity`] gives momentum speed; [`characteristic_velocity`] gives `c*`;
/// [`pressure_ratio_from_mach`] supplies exit/chamber pressure.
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
    crate::error::finite_result(
        (T::TWO * gamma * gamma / gm * (gp / gm * l).exp() * -(gm / gamma * pe_pc.ln()).exp_m1())
            .sqrt()
            + (pe_pc - ambient_pc) * area_ratio,
    )
}

/// Returns `u_e = sqrt(2 gamma/(gamma-1) R T_c (1-pe_pc^((gamma-1)/gamma)))`, in m/s.
/// Inputs are finite: `gamma > 1`, `r_specific > 0` in J/(kg K), `t_c > 0` in K,
/// and dimensionless `0 < pe_pc <= 1`.
///
/// # Usage
///
/// Use this for exit speed with constant `gamma`; use [`crate::rocket_frozen()`]
/// for a fixed composition with temperature-dependent heat capacity.
/// All inputs are finite: `gamma > 1`, `r_specific > 0` in J/(kg K), `t_c > 0` in K,
/// and dimensionless `0 < pe_pc <= 1`. The result is in m/s.
/// Use the specific gas constant, not the molar one; `pe_pc` is exit/chamber pressure.
/// At `pe_pc = 1` there is no expansion and the speed is zero.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid input, checked in order:
/// `"gamma"` nonfinite or at most 1; `"r_specific"` or `"t_c"` nonfinite or nonpositive;
/// `"pe_pc"` nonfinite, nonpositive, or greater than 1.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::exhaust_velocity;
/// let u = exhaust_velocity(1.4, 287.0, 3000.0, 1.0)?;
/// assert_eq!(u, 0.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # References
///
/// - Sutton, G. P. (not checked), missing; read: none.
/// - Method: `docs/methods/rocket_gamma.md#exhaust_velocity`.
/// - Status: complete.
///
/// # See also
///
/// [`characteristic_velocity`] gives chamber performance; [`thrust_coefficient`] includes pressure thrust;
/// [`crate::rocket_frozen()`] allows variable heat capacity.
pub fn exhaust_velocity<T: Float>(gamma: T, r_specific: T, t_c: T, pe_pc: T) -> Result<T, Error> {
    check_lower("gamma", gamma, true)?;
    check_positive("r_specific", r_specific)?;
    check_positive("t_c", t_c)?;
    check_pressure(pe_pc)?;
    let gm = gamma - T::ONE;
    crate::error::finite_result(
        (T::TWO * gamma / gm * r_specific * t_c * -(gm / gamma * pe_pc.ln()).exp_m1()).sqrt(),
    )
}

/// Returns A/A* = ((2/(gamma+1))(1+(gamma-1) M²/2))^((gamma+1)/(2(gamma-1))) / M.
/// Both inputs are dimensionless and finite: `gamma > 1`, `mach > 0`.
///
/// # Usage
///
/// Use this to size a constant-gamma nozzle from its Mach number; use
/// [`mach_from_area_ratio`] to invert the relation on a chosen branch.
/// Inputs are finite and dimensionless: `gamma > 1`, `mach > 0`.
/// The result is local area/throat area; Mach 1 gives area ratio 1.
/// Mach zero is invalid, and area ratios above 1 have two Mach branches.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"gamma"` nonfinite or at most 1, then `"mach"`
/// nonfinite or nonpositive.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::area_ratio_from_mach;
/// let a = area_ratio_from_mach(1.4, 1.0)?;
/// assert!((a - 1.0_f64).abs() <= 4.0 * f64::EPSILON);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # References
///
/// - Sutton, G. P. (not checked), missing; read: none.
/// - Method: `docs/methods/rocket_gamma.md#area_ratio_from_mach`.
/// - Status: complete.
///
/// # See also
///
/// [`mach_from_area_ratio`] inverts either branch; [`pressure_ratio_from_mach`] gives pressure.
pub fn area_ratio_from_mach<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_lower("gamma", gamma, true)?;
    check_positive("mach", mach)?;
    let gm = gamma - T::ONE;
    let gp = gamma + T::ONE;
    let l = -(gm / T::TWO).ln_1p();
    crate::error::finite_result(
        (gp / (T::TWO * gm) * ((gm / T::TWO * mach * mach).ln_1p() + l)).exp() / mach,
    )
}

/// Returns `p/p_c = (1+(gamma-1) M²/2)^(-gamma/(gamma-1))`.
/// Both inputs and the result are dimensionless; inputs are finite: `gamma > 1`, `mach > 0`.
///
/// # Usage
///
/// Use this to convert Mach number to static/chamber pressure for a constant-gamma
/// isentrope; use [`area_ratio_from_mach`] for the corresponding nozzle area.
/// Inputs are finite and dimensionless: `gamma > 1`, `mach > 0`.
/// The result is local pressure divided by chamber pressure, not its reciprocal.
/// Mach zero is invalid even though the limiting pressure ratio is 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"gamma"` nonfinite or at most 1, then `"mach"`
/// nonfinite or nonpositive.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::pressure_ratio_from_mach;
/// let p = pressure_ratio_from_mach(1.4, 1.0)?;
/// let sonic = (2.0_f64 / (1.4 + 1.0)).powf(1.4 / (1.4 - 1.0));
/// assert!((p - sonic).abs() <= 32.0 * f64::EPSILON * sonic);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # References
///
/// - Sutton, G. P. (not checked), missing; read: none.
/// - Method: `docs/methods/rocket_gamma.md#pressure_ratio_from_mach`.
/// - Status: complete.
///
/// # See also
///
/// [`area_ratio_from_mach`] gives nozzle geometry; [`exhaust_velocity`] uses exit/chamber pressure.
pub fn pressure_ratio_from_mach<T: Float>(gamma: T, mach: T) -> Result<T, Error> {
    check_lower("gamma", gamma, true)?;
    check_positive("mach", mach)?;
    let gm = gamma - T::ONE;
    crate::error::finite_result((-gamma / gm * (gm / T::TWO * mach * mach).ln_1p()).exp())
}

/// Inverts A/A*(M) on the selected branch by solving `ln(A/A*(M)) - ln(area_ratio) = 0`.
/// Inputs and result are dimensionless: finite `gamma > 1`, finite `area_ratio >= 1`.
/// `supersonic` selects M > 1; otherwise M < 1. An area ratio of 1 returns M = 1.
///
/// # Usage
///
/// Use this to infer Mach number from local area/throat area for constant `gamma`;
/// use [`area_ratio_from_mach`] for the forward calculation.
/// Inputs are finite and dimensionless: `gamma > 1`, `area_ratio >= 1`.
/// `supersonic = true` chooses Mach > 1; false chooses Mach < 1.
/// At area ratio 1 both branches return Mach 1. Near 1 the inverse is ill-conditioned;
/// prefer `f64` when resolving small departures from the throat in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"gamma"` nonfinite or at most 1, then `"area_ratio"`
/// nonfinite or less than 1. [`Error::NoSolution`] if the selected branch has no
/// bracket in the search range; [`Error::NoConvergence`] if the root search exceeds
/// 200 iterations.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::mach_from_area_ratio;
/// assert_eq!(mach_from_area_ratio(1.4, 1.0, true)?, 1.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # References
///
/// - Method: `docs/methods/rocket_gamma.md#mach_from_area_ratio`.
/// - Status: complete.
///
/// # See also
///
/// [`area_ratio_from_mach`] is the forward relation; [`pressure_ratio_from_mach`] converts the result to pressure.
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

/// Returns `[M2, p2/p1, rho2/rho1, T2/T1, p02/p01]` across a normal shock.
/// # Usage
/// For a perfect gas: dimensionless finite `gamma > 1`, upstream `mach >= 1`.
/// Mach 1 gives five ones; stagnation pressure decreases across a shock.
/// # Errors
/// [`Error::InvalidInput`] for `"gamma"` nonfinite or at most 1, then `"mach"`
/// nonfinite or less than 1.
/// # Examples
/// ```
/// use ricemath_combustion::rocket_gamma::normal_shock;
/// assert_eq!(normal_shock(1.4_f64, 1.0)?, [1.0; 5]);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
/// # References
///
/// - Sutton, G. P. (not checked), missing; read: none.
/// - Method: `docs/methods/rocket_gamma.md#normal_shock`.
/// - Status: complete.
///
/// # See also
/// [`mach_from_shock_pressure_ratio`] inverts the static pressure jump.
pub fn normal_shock<T: Float>(gamma: T, mach: T) -> Result<[T; 5], Error> {
    check_lower("gamma", gamma, true)?;
    check_lower("mach", mach, false)?;
    let gm = gamma - T::ONE;
    let gp = gamma + T::ONE;
    let m2m1 = (mach - T::ONE) * (mach + T::ONE);
    let dp = T::TWO * (gamma / gp) * m2m1;
    let dr = T::TWO * m2m1 / (gp + gm * m2m1);
    let pressure = T::ONE + dp;
    let density = T::ONE + dr;
    let downstream = ((T::ONE + gm / gp * m2m1) / pressure).sqrt();
    let stagnation = ((gamma * dr.ln_1p() - dp.ln_1p()) / gm).exp();
    let out = [
        downstream,
        pressure,
        density,
        pressure / density,
        stagnation,
    ];
    if !out.iter().all(|v| v.is_finite()) {
        return Err(Error::NoSolution {
            reason: "a result is not finite",
        });
    }
    Ok(out)
}

/// Returns the upstream Mach number from the normal-shock static pressure ratio.
/// # Usage
/// Inputs and result are dimensionless: finite `gamma > 1`, finite `p2_p1 >= 1`.
/// Use downstream/upstream static pressure; a ratio of 1 gives Mach 1.
/// # Errors
/// [`Error::InvalidInput`] for `"gamma"` nonfinite or at most 1, then `"p2_p1"`
/// nonfinite or less than 1.
/// # Examples
/// ```
/// use ricemath_combustion::rocket_gamma::mach_from_shock_pressure_ratio;
/// assert_eq!(mach_from_shock_pressure_ratio(1.4_f64, 1.0)?, 1.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
/// # References
///
/// - Sutton, G. P. (not checked), missing; read: none.
/// - Method: `docs/methods/rocket_gamma.md#mach_from_shock_pressure_ratio`.
/// - Status: complete.
///
/// # See also
/// [`normal_shock`] returns all five shock quantities.
pub fn mach_from_shock_pressure_ratio<T: Float>(gamma: T, p2_p1: T) -> Result<T, Error> {
    check_lower("gamma", gamma, true)?;
    check_lower("p2_p1", p2_p1, false)?;
    Ok((T::ONE + (p2_p1 - T::ONE) * ((gamma + T::ONE) / gamma / T::TWO)).sqrt())
}

pub use crate::uncertain::rocket::{
    area_ratio_from_mach_propagate, area_ratio_from_mach_u, characteristic_velocity_propagate,
    characteristic_velocity_u, exhaust_velocity_propagate, exhaust_velocity_u,
    mach_from_area_ratio_propagate, mach_from_area_ratio_u,
    mach_from_shock_pressure_ratio_propagate, mach_from_shock_pressure_ratio_u,
    normal_shock_propagate, normal_shock_u, pressure_ratio_from_mach_propagate,
    pressure_ratio_from_mach_u, thrust_coefficient_propagate, thrust_coefficient_u,
};

#[rustfmt::skip]
#[path = "generated/rocket_gamma.rs"]
mod forms;
pub use forms::*;
