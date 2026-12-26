//! Uncertain forms of the functions of `falloff`.

use super::{Dual, INF, Limit, Measured, Propagated, Uncertain, UncertainError, limit};
use super::{run_p1, run_u1};
use crate::Float;
use crate::falloff::{falloff_rate_lindemann, falloff_rate_sri, falloff_rate_troe};
use crate::uncertain::Measured as M;

const LN10: f64 = core::f64::consts::LN_10;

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
/// # References
///
/// Same result as `falloff_rate_lindemann`; see its sources.
/// - Status: gap. same result as `falloff_rate_lindemann`, which is not complete: source not read; only named.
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
/// # References
///
/// Same result as `falloff_rate_lindemann`; see its sources.
/// - Status: gap. same result as `falloff_rate_lindemann`, which is not complete: source not read; only named.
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

const TROE_LIMITS: [Limit; 8] = [
    limit!("k0", 0.0, true, INF),
    limit!("kinf", 0.0, true, INF),
    limit!("m", 0.0, false, INF),
    limit!("t", 0.0, true, INF),
    limit!("a", -INF, false, INF),
    limit!("t3", 0.0, true, INF),
    limit!("t1", 0.0, true, INF),
    limit!("t2", -INF, false, INF),
];

/// Troe: inputs `k0, kinf, m, t, a, t3, t1, t2`. With `has_t2` false, `t2` has no effect.
/// At `m = 0` the value is 0; the only slope is that of `m`, `k0 F0`, where `F0` is the limit of
/// the broadening factor as `Pr -> 0`, `f_cent^(1 / (1 + (1 / 0.14)^2))`.
fn troe_d(x: &[Dual<8>; 8], has_t2: bool) -> Dual<8> {
    let [k0, kinf, m, t, a, t3, t1, t2] = *x;
    let mut fc = (1.0 - a) * (-t / t3).exp() + a * (-t / t1).exp();
    if has_t2 {
        fc = fc + (-t2 / t).exp();
    }
    if m.v <= 0.0 {
        let expo = 1.0 / (1.0 + 1.0 / (0.14 * 0.14));
        let f0 = libm::exp(libm::log(fc.v) * expo);
        return Dual {
            v: 0.0,
            g: [0.0, 0.0, k0.v * f0, 0.0, 0.0, 0.0, 0.0, 0.0],
        };
    }
    let ln_pr = k0.ln() + m.ln() - kinf.ln();
    let kl = kinf / (1.0 + (-ln_pr).exp());
    let log10_pr = ln_pr / LN10;
    let lg_fc = fc.ln() / LN10;
    let x_c = log10_pr - 0.4 - 0.67 * lg_fc;
    let n = 0.75 - 1.27 * lg_fc;
    let f1 = x_c / (n - 0.14 * x_c);
    let ln_f = fc.ln() / (1.0 + f1 * f1);
    kl * ln_f.exp()
}

/// `falloff_rate_troe` with numbers that have an uncertainty. `p` is `[a, t3, t1]` and `t2` is
/// optional; each real number is one measured input (`k0, kinf, m, t, a, t3, t1, t2`).
///
/// # Usage
///
/// Use this when inputs have a standard deviation; the plain call [`falloff_rate_troe`] has no uncertainty.
/// `m` within 2 standard deviations of 0 gives a `near_limit` warning.
///
/// # Errors
/// `Plain` for an invalid nominal input, `BadStdDev` for a bad standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::falloff::falloff_rate_troe_u;
/// use ricemath_combustion::uncertain::Measured;
/// let k = falloff_rate_troe_u(
///     Measured::exact(1.5e3), Measured::exact(2.0e6), Measured::new(40.0, 2.0)?,
///     Measured::exact(1000.0),
///     [Measured::exact(0.6), Measured::exact(100.0), Measured::exact(2000.0)], None)?;
/// assert!(k.std_dev > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `falloff_rate_troe`; see its sources.
/// - Status: gap. same result as `falloff_rate_troe`, which is not complete: source not read; only named.
///
/// # See also
///
/// [`falloff_rate_troe`].
pub fn falloff_rate_troe_u<T: Float>(
    k0: Measured<T>,
    kinf: Measured<T>,
    m: Measured<T>,
    t: Measured<T>,
    p: [Measured<T>; 3],
    t2: Option<Measured<T>>,
) -> Result<Uncertain<T>, UncertainError> {
    let [a, t3, t1] = p;
    let has_t2 = t2.is_some();
    let v = falloff_rate_troe(
        k0.value(),
        kinf.value(),
        m.value(),
        t.value(),
        [a.value(), t3.value(), t1.value()],
        t2.map(|x| x.value()),
    )?;
    let t2m = t2.unwrap_or(M::exact(T::ZERO));
    run_u1(v, &[k0, kinf, m, t, a, t3, t1, t2m], &TROE_LIMITS, &|d| {
        troe_d(d, has_t2)
    })
}

/// `falloff_rate_troe` with arrays, an optional correlation matrix and the full gradient
/// (order `k0`, `kinf`, `m`, `t`, `a`, `t3`, `t1`, `t2`). With `has_t2` false, `t2` is not used
/// and its gradient is 0.
///
/// # Usage
///
/// Use this when you need the gradient or correlated inputs; use [`falloff_rate_troe_u`] for one result.
///
/// # Errors
/// As `falloff_rate_troe_u`, and `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::falloff::falloff_rate_troe_propagate;
/// let r = falloff_rate_troe_propagate(
///     [1.5e3, 2.0e6, 40.0, 1000.0, 0.6, 100.0, 2000.0, 0.0],
///     [0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0], false, None)?;
/// assert!(r.gradient[2] > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `falloff_rate_troe`; see its sources.
/// - Status: gap. same result as `falloff_rate_troe`, which is not complete: source not read; only named.
///
/// # See also
///
/// [`falloff_rate_troe_u`].
pub fn falloff_rate_troe_propagate<T: Float>(
    x: [T; 8],
    std_dev: [T; 8],
    has_t2: bool,
    correlation: Option<&[[T; 8]; 8]>,
) -> Result<Propagated<T, 8>, UncertainError> {
    let [k0, kinf, m, t, a, t3, t1, t2] = x;
    let v = falloff_rate_troe(
        k0,
        kinf,
        m,
        t,
        [a, t3, t1],
        if has_t2 { Some(t2) } else { None },
    )?;
    run_p1(v, x, std_dev, correlation, &TROE_LIMITS, &|d| {
        troe_d(d, has_t2)
    })
}

const SRI_LIMITS: [Limit; 9] = [
    limit!("k0", 0.0, true, INF),
    limit!("kinf", 0.0, true, INF),
    limit!("m", 0.0, false, INF),
    limit!("t", 0.0, true, INF),
    limit!("a", -INF, false, INF),
    limit!("b", -INF, false, INF),
    limit!("c", 0.0, true, INF),
    limit!("d", 0.0, true, INF),
    limit!("e", -INF, false, INF),
];

/// SRI: inputs `k0, kinf, m, t, a, b, c, d, e`. At `m = 0` the value is 0; the slope of `m` is
/// `k0 d t^e`, the limit of the broadening factor as `Pr -> 0` (the base term has power 0).
fn sri_d(x: &[Dual<9>; 9]) -> Dual<9> {
    let [k0, kinf, m, t, a, b, c, d, e] = *x;
    if m.v <= 0.0 {
        let f0 = d.v * libm::exp(e.v * libm::log(t.v));
        let mut g = [0.0; 9];
        g[2] = k0.v * f0;
        return Dual { v: 0.0, g };
    }
    let ln_pr = k0.ln() + m.ln() - kinf.ln();
    let kl = kinf / (1.0 + (-ln_pr).exp());
    let log10_pr = ln_pr / LN10;
    let xs = 1.0 / (1.0 + log10_pr * log10_pr);
    let base = a * (-b / t).exp() + (-t / c).exp();
    let ln_f = d.ln() + xs * base.ln() + e * t.ln();
    kl * ln_f.exp()
}

/// `falloff_rate_sri` with numbers that have an uncertainty. `p` is `[a, b, c, d, e]`; each real
/// number is one measured input (`k0, kinf, m, t, a, b, c, d, e`).
///
/// # Usage
///
/// Use this when inputs have a standard deviation; the plain call [`falloff_rate_sri`] has no uncertainty.
/// `m` within 2 standard deviations of 0 gives a `near_limit` warning.
///
/// # Errors
/// `Plain` for an invalid nominal input, `BadStdDev` for a bad standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::falloff::falloff_rate_sri_u;
/// use ricemath_combustion::uncertain::Measured;
/// let k = falloff_rate_sri_u(
///     Measured::exact(1.5e3), Measured::exact(2.0e6), Measured::new(40.0, 2.0)?,
///     Measured::exact(1000.0),
///     [Measured::exact(0.54), Measured::exact(201.0), Measured::exact(1024.0),
///      Measured::exact(1.0), Measured::exact(0.0)])?;
/// assert!(k.std_dev > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `falloff_rate_sri`; see its sources.
/// - Status: gap. same result as `falloff_rate_sri`, which is not complete: source not read; only named.
///
/// # See also
///
/// [`falloff_rate_sri`].
pub fn falloff_rate_sri_u<T: Float>(
    k0: Measured<T>,
    kinf: Measured<T>,
    m: Measured<T>,
    t: Measured<T>,
    p: [Measured<T>; 5],
) -> Result<Uncertain<T>, UncertainError> {
    let [a, b, c, d, e] = p;
    let v = falloff_rate_sri(
        k0.value(),
        kinf.value(),
        m.value(),
        t.value(),
        [a.value(), b.value(), c.value(), d.value(), e.value()],
    )?;
    run_u1(v, &[k0, kinf, m, t, a, b, c, d, e], &SRI_LIMITS, &sri_d)
}

/// `falloff_rate_sri` with arrays, an optional correlation matrix and the full gradient
/// (order `k0`, `kinf`, `m`, `t`, `a`, `b`, `c`, `d`, `e`).
///
/// # Usage
///
/// Use this when you need the gradient or correlated inputs; use [`falloff_rate_sri_u`] for one result.
///
/// # Errors
/// As `falloff_rate_sri_u`, and `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::falloff::falloff_rate_sri_propagate;
/// let r = falloff_rate_sri_propagate(
///     [1.5e3, 2.0e6, 40.0, 1000.0, 0.54, 201.0, 1024.0, 1.0, 0.0],
///     [0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], None)?;
/// assert!(r.gradient[2] > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `falloff_rate_sri`; see its sources.
/// - Status: gap. same result as `falloff_rate_sri`, which is not complete: source not read; only named.
///
/// # See also
///
/// [`falloff_rate_sri_u`].
pub fn falloff_rate_sri_propagate<T: Float>(
    x: [T; 9],
    std_dev: [T; 9],
    correlation: Option<&[[T; 9]; 9]>,
) -> Result<Propagated<T, 9>, UncertainError> {
    let [k0, kinf, m, t, a, b, c, d, e] = x;
    let v = falloff_rate_sri(k0, kinf, m, t, [a, b, c, d, e])?;
    run_p1(v, x, std_dev, correlation, &SRI_LIMITS, &sri_d)
}
