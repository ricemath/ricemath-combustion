//! Uncertain forms of `cj_detonation` (module `flame`) and `reflected_shock`.

use super::{CjDetonationU, Dual, INF, Limit, Measured, PropagatedField, ReflectedShockU};
use super::{UncertainError, limit, run_p, run_u};
use crate::Float;
use crate::flame::cj_detonation;
use crate::reflected_shock::reflected_shock;

const CJ_LIMITS: [Limit; 2] = [
    limit!("gamma", 1.0, true, INF),
    limit!("q_rt", 0.0, false, INF),
];

fn cj_d(x: &[Dual<2>; 2]) -> [Dual<2>; 4] {
    let [gamma, q_rt] = *x;
    let h = (gamma * gamma - 1.0) * q_rt / (2.0 * gamma);
    let mach = (1.0 + h).sqrt() + h.sqrt();
    let m2 = mach * mach;
    let d = 1.0 + gamma * m2;
    let p = d / (gamma + 1.0);
    let rho = (gamma + 1.0) * m2 / d;
    let t = p * d / ((gamma + 1.0) * m2);
    [mach, p, rho, t]
}

/// `cj_detonation` with numbers that have an uncertainty. Each output is available or has a
/// reason. At `q_rt = 0` (a square root at 0) an output with an infinite slope for an input
/// with a standard deviation above 0 is unavailable; `q_rt` within 2 standard deviations of 0
/// gives a `near_limit` warning.
///
/// # Usage
///
/// Use this when inputs have a standard deviation; the plain call [`cj_detonation`] has no uncertainty.
///
/// # Errors
/// `Plain` for an invalid nominal input, `BadStdDev` for a bad standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::flame::cj_detonation_u;
/// use ricemath_combustion::uncertain::Measured;
/// let r = cj_detonation_u(Measured::exact(1.4), Measured::new(10.0, 0.5)?)?;
/// assert!(r.mach.is_ok());
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `cj_detonation`; see its sources.
/// - Status: gap. same result as `cj_detonation`, which is not complete: no source read; derivation of the quadratic not written.
///
/// # See also
///
/// [`cj_detonation`].
pub fn cj_detonation_u<T: Float>(
    gamma: Measured<T>,
    q_rt: Measured<T>,
) -> Result<CjDetonationU<T>, UncertainError> {
    let v = cj_detonation(gamma.value(), q_rt.value())?;
    let [mach, pressure_ratio, density_ratio, temperature_ratio] =
        run_u(v, &[gamma, q_rt], &CJ_LIMITS, &cj_d)?;
    Ok(CjDetonationU {
        mach,
        pressure_ratio,
        density_ratio,
        temperature_ratio,
    })
}

/// `cj_detonation` with arrays, an optional correlation matrix and the full gradient of each
/// output (order `gamma`, `q_rt`). The outputs are `[mach, p2/p1, rho2/rho1, T2/T1]`; an output
/// with a gradient that is not finite is unavailable, also when the inputs are exact.
///
/// # Usage
///
/// Use this when you need the gradient or correlated inputs; use [`cj_detonation_u`] for one result.
///
/// # Errors
/// As `cj_detonation_u`, and `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::flame::cj_detonation_propagate;
/// let r = cj_detonation_propagate([1.4, 10.0], [0.0, 0.5], None)?;
/// assert!(r[0].is_ok());
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `cj_detonation`; see its sources.
/// - Status: gap. same result as `cj_detonation`, which is not complete: no source read; derivation of the quadratic not written.
///
/// # See also
///
/// [`cj_detonation_u`].
pub fn cj_detonation_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<[PropagatedField<T, 2>; 4], UncertainError> {
    let [gamma, q_rt] = x;
    let v = cj_detonation(gamma, q_rt)?;
    run_p(v, x, std_dev, correlation, &CJ_LIMITS, &cj_d)
}

const REFLECTED_LIMITS: [Limit; 2] = [
    limit!("gamma", 1.0, true, INF),
    limit!("mach", 1.0, false, INF),
];

fn reflected_d(x: &[Dual<2>; 2]) -> [Dual<2>; 4] {
    let [gamma, mach] = *x;
    let q = 1.0 / mach;
    let b = 1.0 / gamma;
    let h = (gamma - 1.0) / gamma;
    let d = ((mach - 1.0) / mach) * (1.0 + q);
    let a = (1.0 + b) * d / ((2.0 - h * q * q) * (h + 2.0 * b * q * q)).sqrt();
    let mr = (a + (a * a + 4.0).sqrt()) / 2.0;
    let jump = (mr - 1.0) * (mr + 1.0);
    let pressure = 1.0 + (2.0 / (1.0 + b)) * jump;
    let r = 1.0 / mr;
    let density = 1.0 + (2.0 * b) * (1.0 - r * r) / (h + 2.0 * b * r * r);
    [mr, pressure, density, pressure / density]
}

/// `reflected_shock` with numbers that have an uncertainty. At `mach = 1` the formula is smooth;
/// `mach` within 2 standard deviations of 1 gives a `near_limit` warning.
///
/// # Usage
///
/// Use this when inputs have a standard deviation; the plain call [`reflected_shock`] has no uncertainty.
///
/// # Errors
/// `Plain` for an invalid nominal input, `BadStdDev` for a bad standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::reflected_shock::reflected_shock_u;
/// use ricemath_combustion::uncertain::Measured;
/// let r = reflected_shock_u(Measured::exact(1.4), Measured::new(2.0, 0.05)?)?;
/// assert!(r.pressure_ratio.is_ok());
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `reflected_shock`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`reflected_shock`].
pub fn reflected_shock_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<ReflectedShockU<T>, UncertainError> {
    let v = reflected_shock(gamma.value(), mach.value())?;
    let [
        mach_reflected,
        pressure_ratio,
        density_ratio,
        temperature_ratio,
    ] = run_u(v, &[gamma, mach], &REFLECTED_LIMITS, &reflected_d)?;
    Ok(ReflectedShockU {
        mach_reflected,
        pressure_ratio,
        density_ratio,
        temperature_ratio,
    })
}

/// `reflected_shock` with arrays, an optional correlation matrix and the full gradient of each
/// output (order `gamma`, `mach`).
///
/// # Usage
///
/// Use this when you need the gradient or correlated inputs; use [`reflected_shock_u`] for one result.
///
/// # Errors
/// As `reflected_shock_u`, and `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::reflected_shock::reflected_shock_propagate;
/// let r = reflected_shock_propagate([1.4, 2.0], [0.0, 0.05], None)?;
/// assert!(r[1].is_ok());
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `reflected_shock`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`reflected_shock_u`].
pub fn reflected_shock_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<[PropagatedField<T, 2>; 4], UncertainError> {
    let [gamma, mach] = x;
    let v = reflected_shock(gamma, mach)?;
    run_p(v, x, std_dev, correlation, &REFLECTED_LIMITS, &reflected_d)
}
