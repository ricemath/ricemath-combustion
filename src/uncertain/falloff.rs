//! Uncertain forms of the functions of `falloff`.

use super::{Dual, INF, Limit, Measured, Propagated, Uncertain, UncertainError, limit};
use super::{run_p1, run_u1};
use crate::Float;
use crate::falloff::falloff_rate_lindemann;

const LINDEMANN_LIMITS: [Limit; 3] = [
    limit!("k0", 0.0, true, INF),
    limit!("kinf", 0.0, true, INF),
    limit!("m", 0.0, false, INF),
];

fn lindemann_d(x: &[Dual<3>; 3]) -> Dual<3> {
    let [k0, kinf, m] = *x;
    if m.v <= 0.0 {
        // The plain call returns 0 at m = 0; the rate is k0 m kinf / (k0 m + kinf), so only m
        // has a slope there (the value k0).
        return Dual {
            v: 0.0,
            g: [0.0, 0.0, k0.v],
        };
    }
    let ln_pr = k0.ln() + m.ln() - kinf.ln();
    kinf / (1.0 + (-ln_pr).exp())
}

/// `falloff_rate_lindemann` with numbers that have an uncertainty. At `m = 0` the value is 0 and
/// only `m` has a slope; `m` within 2 standard deviations of 0 gives a `near_limit` warning.
///
/// # Usage
///
/// Use this when inputs have a standard deviation; the plain call [`falloff_rate_lindemann`] has no uncertainty.
///
/// # Errors
/// `Plain` for an invalid nominal input, `BadStdDev` for a bad standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::falloff::falloff_rate_lindemann_u;
/// use ricemath_combustion::uncertain::Measured;
/// let k = falloff_rate_lindemann_u(
///     Measured::exact(1.0e3), Measured::exact(1.0e9), Measured::new(40.0, 2.0)?)?;
/// assert!(k.std_dev > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`falloff_rate_lindemann`].
pub fn falloff_rate_lindemann_u<T: Float>(
    k0: Measured<T>,
    kinf: Measured<T>,
    m: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = falloff_rate_lindemann(k0.value(), kinf.value(), m.value())?;
    run_u1(v, &[k0, kinf, m], &LINDEMANN_LIMITS, &lindemann_d)
}

/// `falloff_rate_lindemann` with arrays, an optional correlation matrix and the full gradient
/// (order `k0`, `kinf`, `m`).
///
/// # Usage
///
/// Use this when you need the gradient or correlated inputs; use [`falloff_rate_lindemann_u`] for one result.
///
/// # Errors
/// As `falloff_rate_lindemann_u`, and `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::falloff::falloff_rate_lindemann_propagate;
/// let r = falloff_rate_lindemann_propagate([1.0e3, 1.0e9, 40.0], [0.0, 0.0, 2.0], None)?;
/// assert!(r.gradient[2] > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`falloff_rate_lindemann_u`].
pub fn falloff_rate_lindemann_propagate<T: Float>(
    x: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [k0, kinf, m] = x;
    let v = falloff_rate_lindemann(k0, kinf, m)?;
    run_p1(v, x, std_dev, correlation, &LINDEMANN_LIMITS, &lindemann_d)
}
