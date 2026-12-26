//! Uncertain forms of the functions of `reaction`.

use super::{Dual, INF, Limit, Measured, Propagated, Uncertain, UncertainError, limit};
use super::{run_p1, run_u1};
use crate::Float;
use crate::reaction::{arrhenius_rate, reverse_rate_constant};

const ARRHENIUS_LIMITS: [Limit; 4] = [
    limit!("a", 0.0, true, INF),
    limit!("b", -INF, false, INF),
    limit!("ea_r", -INF, false, INF),
    limit!("t", 0.0, true, INF),
];

fn arrhenius_d(x: &[Dual<4>; 4]) -> Dual<4> {
    let [a, b, ea_r, t] = *x;
    (a.ln() + b * t.ln() - ea_r / t).exp()
}

/// `arrhenius_rate` with numbers that have an uncertainty: the rate and its standard
/// deviation. The value has the bits of the plain result. A `near_limit` warning names the input
/// whose range (`a > 0`, `t > 0`) is within 2 standard deviations.
///
/// # Usage
///
/// Use this when inputs have a standard deviation; the plain call [`arrhenius_rate`] has no uncertainty.
///
/// # Errors
/// `Plain` for an invalid nominal input, `BadStdDev` for a bad standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::reaction::arrhenius_rate_u;
/// use ricemath_combustion::uncertain::Measured;
/// let m = |v| Measured::exact(v);
/// let k = arrhenius_rate_u(m(1.0e10), m(0.5), m(8000.0), Measured::new(1000.0, 10.0)?)?;
/// assert!(k.std_dev > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `arrhenius_rate`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`arrhenius_rate`].
pub fn arrhenius_rate_u<T: Float>(
    a: Measured<T>,
    b: Measured<T>,
    ea_r: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = arrhenius_rate(a.value(), b.value(), ea_r.value(), t.value())?;
    run_u1(v, &[a, b, ea_r, t], &ARRHENIUS_LIMITS, &arrhenius_d)
}

/// `arrhenius_rate` with arrays of values and standard deviations, an optional correlation
/// matrix, and the full gradient (order `a`, `b`, `ea_r`, `t`).
///
/// # Usage
///
/// Use this when you need the gradient or correlated inputs; use [`arrhenius_rate_u`] for one result.
///
/// # Errors
/// As `arrhenius_rate_u`, and `BadCorrelation` for a matrix that is not symmetric, has a
/// diagonal other than 1 or is not positive semidefinite.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::reaction::arrhenius_rate_propagate;
/// let r = arrhenius_rate_propagate([1.0e10, 0.5, 8000.0, 1000.0], [0.0, 0.0, 0.0, 10.0], None)?;
/// assert!(r.gradient[3] > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `arrhenius_rate`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`arrhenius_rate_u`].
pub fn arrhenius_rate_propagate<T: Float>(
    x: [T; 4],
    std_dev: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [a, b, ea_r, t] = x;
    let v = arrhenius_rate(a, b, ea_r, t)?;
    run_p1(v, x, std_dev, correlation, &ARRHENIUS_LIMITS, &arrhenius_d)
}

const REVERSE_LIMITS: [Limit; 2] = [
    limit!("kf", 0.0, false, INF),
    limit!("ln_kc", -INF, false, INF),
];

fn reverse_d(x: &[Dual<2>; 2]) -> Dual<2> {
    let [kf, ln_kc] = *x;
    kf * (-ln_kc).exp()
}

/// `reverse_rate_constant` with numbers that have an uncertainty.
///
/// # Usage
///
/// Use this when inputs have a standard deviation; the plain call [`reverse_rate_constant`] has no uncertainty.
///
/// # Errors
/// `Plain` for an invalid nominal input, `BadStdDev` for a bad standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::reaction::reverse_rate_constant_u;
/// use ricemath_combustion::uncertain::Measured;
/// let r = reverse_rate_constant_u(Measured::new(2.0, 0.1)?, Measured::exact(1.0))?;
/// assert!(r.std_dev > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `reverse_rate_constant`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`reverse_rate_constant`].
pub fn reverse_rate_constant_u<T: Float>(
    kf: Measured<T>,
    ln_kc: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = reverse_rate_constant(kf.value(), ln_kc.value())?;
    run_u1(v, &[kf, ln_kc], &REVERSE_LIMITS, &reverse_d)
}

/// `reverse_rate_constant` with arrays, an optional correlation matrix and the full gradient
/// (order `kf`, `ln_kc`).
///
/// # Usage
///
/// Use this when you need the gradient or correlated inputs; use [`reverse_rate_constant_u`] for one result.
///
/// # Errors
/// As `reverse_rate_constant_u`, and `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::reaction::reverse_rate_constant_propagate;
/// let r = reverse_rate_constant_propagate([2.0, 1.0], [0.1, 0.0], None)?;
/// assert!(r.gradient[0] > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `reverse_rate_constant`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`reverse_rate_constant_u`].
pub fn reverse_rate_constant_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [kf, ln_kc] = x;
    let v = reverse_rate_constant(kf, ln_kc)?;
    run_p1(v, x, std_dev, correlation, &REVERSE_LIMITS, &reverse_d)
}
