//! Uncertain forms of the functions of `rocket_gamma`.

use super::{Dual, INF, Limit, Measured, NormalShockU, Propagated, PropagatedField, Uncertain};
use super::{UncertainError, limit, run_p, run_p1, run_u, run_u1};
use crate::Float;
use crate::rocket_gamma::{
    area_ratio_from_mach, characteristic_velocity, exhaust_velocity, mach_from_area_ratio,
    mach_from_shock_pressure_ratio, normal_shock, pressure_ratio_from_mach, thrust_coefficient,
};

const GAMMA: Limit = limit!("gamma", 1.0, true, INF);
const R_SPECIFIC: Limit = limit!("r_specific", 0.0, true, INF);
const T_C: Limit = limit!("t_c", 0.0, true, INF);
const PE_PC: Limit = limit!("pe_pc", 0.0, true, 1.0);
const PA_PC: Limit = limit!("pa_pc", 0.0, false, INF);
const AREA_RATIO: Limit = limit!("area_ratio", 1.0, false, INF);
const MACH_POS: Limit = limit!("mach", 0.0, true, INF);
const MACH_SHOCK: Limit = limit!("mach", 1.0, false, INF);
const P2_P1: Limit = limit!("p2_p1", 1.0, false, INF);

fn minus_l<const N: usize>(gm: Dual<N>) -> Dual<N> {
    -((gm / 2.0).ln_1p())
}

fn cstar_d(x: &[Dual<3>; 3]) -> Dual<3> {
    let [gamma, r, t] = *x;
    let gm = gamma - 1.0;
    let gp = gamma + 1.0;
    let l = minus_l(gm);
    (r * t).sqrt() / (gamma.sqrt() * (gp / (2.0 * gm) * l).exp())
}

/// `characteristic_velocity` with numbers that have an uncertainty.
///
/// # Usage
///
/// Use this when inputs have a standard deviation; the plain call [`characteristic_velocity`] has no uncertainty.
///
/// # Errors
/// `Plain` for an invalid nominal input, `BadStdDev` for a bad standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::rocket_gamma::characteristic_velocity_u;
/// use ricemath_combustion::uncertain::Measured;
/// let c = characteristic_velocity_u(
///     Measured::new(1.2, 0.01)?, Measured::exact(300.0), Measured::new(3500.0, 20.0)?)?;
/// assert!(c.std_dev > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `characteristic_velocity`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`characteristic_velocity`].
pub fn characteristic_velocity_u<T: Float>(
    gamma: Measured<T>,
    r_specific: Measured<T>,
    t_c: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = characteristic_velocity(gamma.value(), r_specific.value(), t_c.value())?;
    run_u1(
        v,
        &[gamma, r_specific, t_c],
        &[GAMMA, R_SPECIFIC, T_C],
        &cstar_d,
    )
}

/// `characteristic_velocity` with arrays, an optional correlation matrix and the full gradient
/// (order `gamma`, `r_specific`, `t_c`).
///
/// # Usage
///
/// Use this when you need the gradient or correlated inputs; use [`characteristic_velocity_u`] for one result.
///
/// # Errors
/// As `characteristic_velocity_u`, and `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::rocket_gamma::characteristic_velocity_propagate;
/// let r = characteristic_velocity_propagate([1.2, 300.0, 3500.0], [0.01, 0.0, 20.0], None)?;
/// assert!(r.gradient[2] > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `characteristic_velocity`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`characteristic_velocity_u`].
pub fn characteristic_velocity_propagate<T: Float>(
    x: [T; 3],
    std_dev: [T; 3],
    correlation: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    let [g, r, t] = x;
    let v = characteristic_velocity(g, r, t)?;
    run_p1(
        v,
        x,
        std_dev,
        correlation,
        &[GAMMA, R_SPECIFIC, T_C],
        &cstar_d,
    )
}

fn thrust_d(x: &[Dual<4>; 4]) -> Dual<4> {
    let [gamma, pe, pa, ar] = *x;
    let gm = gamma - 1.0;
    let gp = gamma + 1.0;
    let l = minus_l(gm);
    (2.0 * gamma * gamma / gm * (gp / gm * l).exp() * -((gm / gamma * pe.ln()).exp_m1())).sqrt()
        + (pe - pa) * ar
}

/// `thrust_coefficient` with numbers that have an uncertainty. At `pe_pc = 1` the square root
/// has an infinite slope: the result is an `Unavailable` error when `gamma` or `pe_pc` has a
/// standard deviation above 0; `pe_pc` within 2 standard deviations of 1 gives `near_limit`.
///
/// # Usage
///
/// Use this when inputs have a standard deviation; the plain call [`thrust_coefficient`] has no uncertainty.
///
/// # Errors
/// `Plain` for an invalid nominal input, `BadStdDev` for a bad standard deviation, `Unavailable`
/// for no slope.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::rocket_gamma::thrust_coefficient_u;
/// use ricemath_combustion::uncertain::Measured;
/// let c = thrust_coefficient_u(Measured::exact(1.2), Measured::new(0.02, 0.001)?,
///     Measured::exact(0.01), Measured::exact(10.0))?;
/// assert!(c.std_dev > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `thrust_coefficient`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`thrust_coefficient`].
pub fn thrust_coefficient_u<T: Float>(
    gamma: Measured<T>,
    pe_pc: Measured<T>,
    ambient_pc: Measured<T>,
    area_ratio: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = thrust_coefficient(
        gamma.value(),
        pe_pc.value(),
        ambient_pc.value(),
        area_ratio.value(),
    )?;
    run_u1(
        v,
        &[gamma, pe_pc, ambient_pc, area_ratio],
        &[GAMMA, PE_PC, PA_PC, AREA_RATIO],
        &thrust_d,
    )
}

/// `thrust_coefficient` with arrays, an optional correlation matrix and the full gradient
/// (order `gamma`, `pe_pc`, `pa_pc`, `area_ratio`).
///
/// # Usage
///
/// Use this when you need the gradient or correlated inputs; use [`thrust_coefficient_u`] for one result.
///
/// # Errors
/// As `thrust_coefficient_u`, and `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::rocket_gamma::thrust_coefficient_propagate;
/// let r = thrust_coefficient_propagate([1.2, 0.02, 0.01, 10.0], [0.0, 0.001, 0.0, 0.0], None)?;
/// assert!(r.gradient[2] < 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `thrust_coefficient`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`thrust_coefficient_u`].
pub fn thrust_coefficient_propagate<T: Float>(
    x: [T; 4],
    std_dev: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [g, pe, pa, ar] = x;
    let v = thrust_coefficient(g, pe, pa, ar)?;
    run_p1(
        v,
        x,
        std_dev,
        correlation,
        &[GAMMA, PE_PC, PA_PC, AREA_RATIO],
        &thrust_d,
    )
}

fn exhaust_d(x: &[Dual<4>; 4]) -> Dual<4> {
    let [gamma, r, t, pe] = *x;
    let gm = gamma - 1.0;
    (2.0 * gamma / gm * r * t * -((gm / gamma * pe.ln()).exp_m1())).sqrt()
}

/// `exhaust_velocity` with numbers that have an uncertainty. At `pe_pc = 1` the velocity is 0
/// and has no finite slope (an `Unavailable` error for an input with a standard deviation
/// above 0).
///
/// # Usage
///
/// Use this when inputs have a standard deviation; the plain call [`exhaust_velocity`] has no uncertainty.
///
/// # Errors
/// `Plain` for an invalid nominal input, `BadStdDev` for a bad standard deviation, `Unavailable`
/// for no slope.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::rocket_gamma::exhaust_velocity_u;
/// use ricemath_combustion::uncertain::Measured;
/// let c = exhaust_velocity_u(Measured::exact(1.2), Measured::exact(300.0),
///     Measured::new(3500.0, 20.0)?, Measured::exact(0.02))?;
/// assert!(c.std_dev > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `exhaust_velocity`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`exhaust_velocity`].
pub fn exhaust_velocity_u<T: Float>(
    gamma: Measured<T>,
    r_specific: Measured<T>,
    t_c: Measured<T>,
    pe_pc: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = exhaust_velocity(
        gamma.value(),
        r_specific.value(),
        t_c.value(),
        pe_pc.value(),
    )?;
    run_u1(
        v,
        &[gamma, r_specific, t_c, pe_pc],
        &[GAMMA, R_SPECIFIC, T_C, PE_PC],
        &exhaust_d,
    )
}

/// `exhaust_velocity` with arrays, an optional correlation matrix and the full gradient (order
/// `gamma`, `r_specific`, `t_c`, `pe_pc`).
///
/// # Usage
///
/// Use this when you need the gradient or correlated inputs; use [`exhaust_velocity_u`] for one result.
///
/// # Errors
/// As `exhaust_velocity_u`, and `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::rocket_gamma::exhaust_velocity_propagate;
/// let r = exhaust_velocity_propagate([1.2, 300.0, 3500.0, 0.02], [0.0, 0.0, 20.0, 0.0], None)?;
/// assert!(r.gradient[2] > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `exhaust_velocity`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`exhaust_velocity_u`].
pub fn exhaust_velocity_propagate<T: Float>(
    x: [T; 4],
    std_dev: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [g, r, t, pe] = x;
    let v = exhaust_velocity(g, r, t, pe)?;
    run_p1(
        v,
        x,
        std_dev,
        correlation,
        &[GAMMA, R_SPECIFIC, T_C, PE_PC],
        &exhaust_d,
    )
}

fn area_d<const N: usize>(gamma: Dual<N>, mach: Dual<N>) -> Dual<N> {
    let gm = gamma - 1.0;
    let gp = gamma + 1.0;
    let l = minus_l(gm);
    (gp / (2.0 * gm) * ((gm / 2.0 * mach * mach).ln_1p() + l)).exp() / mach
}

fn area_mach_d(x: &[Dual<2>; 2]) -> Dual<2> {
    let [gamma, mach] = *x;
    area_d(gamma, mach)
}

/// `area_ratio_from_mach` with numbers that have an uncertainty.
///
/// # Usage
///
/// Use this when inputs have a standard deviation; the plain call [`area_ratio_from_mach`] has no uncertainty.
///
/// # Errors
/// `Plain` for an invalid nominal input, `BadStdDev` for a bad standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::rocket_gamma::area_ratio_from_mach_u;
/// use ricemath_combustion::uncertain::Measured;
/// let a = area_ratio_from_mach_u(Measured::exact(1.2), Measured::new(3.0, 0.1)?)?;
/// assert!(a.std_dev > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `area_ratio_from_mach`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`area_ratio_from_mach`].
pub fn area_ratio_from_mach_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = area_ratio_from_mach(gamma.value(), mach.value())?;
    run_u1(v, &[gamma, mach], &[GAMMA, MACH_POS], &area_mach_d)
}

/// `area_ratio_from_mach` with arrays, an optional correlation matrix and the full gradient
/// (order `gamma`, `mach`).
///
/// # Usage
///
/// Use this when you need the gradient or correlated inputs; use [`area_ratio_from_mach_u`] for one result.
///
/// # Errors
/// As `area_ratio_from_mach_u`, and `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::rocket_gamma::area_ratio_from_mach_propagate;
/// let r = area_ratio_from_mach_propagate([1.2, 3.0], [0.0, 0.1], None)?;
/// assert!(r.gradient[1] > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `area_ratio_from_mach`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`area_ratio_from_mach_u`].
pub fn area_ratio_from_mach_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [g, m] = x;
    let v = area_ratio_from_mach(g, m)?;
    run_p1(v, x, std_dev, correlation, &[GAMMA, MACH_POS], &area_mach_d)
}

fn pressure_mach_d(x: &[Dual<2>; 2]) -> Dual<2> {
    let [gamma, mach] = *x;
    let gm = gamma - 1.0;
    (-gamma / gm * (gm / 2.0 * mach * mach).ln_1p()).exp()
}

/// `pressure_ratio_from_mach` with numbers that have an uncertainty.
///
/// # Usage
///
/// Use this when inputs have a standard deviation; the plain call [`pressure_ratio_from_mach`] has no uncertainty.
///
/// # Errors
/// `Plain` for an invalid nominal input, `BadStdDev` for a bad standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::rocket_gamma::pressure_ratio_from_mach_u;
/// use ricemath_combustion::uncertain::Measured;
/// let p = pressure_ratio_from_mach_u(Measured::exact(1.2), Measured::new(3.0, 0.1)?)?;
/// assert!(p.std_dev > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `pressure_ratio_from_mach`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`pressure_ratio_from_mach`].
pub fn pressure_ratio_from_mach_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = pressure_ratio_from_mach(gamma.value(), mach.value())?;
    run_u1(v, &[gamma, mach], &[GAMMA, MACH_POS], &pressure_mach_d)
}

/// `pressure_ratio_from_mach` with arrays, an optional correlation matrix and the full
/// gradient (order `gamma`, `mach`).
///
/// # Usage
///
/// Use this when you need the gradient or correlated inputs; use [`pressure_ratio_from_mach_u`] for one result.
///
/// # Errors
/// As `pressure_ratio_from_mach_u`, and `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::rocket_gamma::pressure_ratio_from_mach_propagate;
/// let r = pressure_ratio_from_mach_propagate([1.2, 3.0], [0.0, 0.1], None)?;
/// assert!(r.gradient[1] < 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `pressure_ratio_from_mach`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`pressure_ratio_from_mach_u`].
pub fn pressure_ratio_from_mach_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [g, m] = x;
    let v = pressure_ratio_from_mach(g, m)?;
    run_p1(
        v,
        x,
        std_dev,
        correlation,
        &[GAMMA, MACH_POS],
        &pressure_mach_d,
    )
}

/// The Mach number is the root of `ln A(M, gamma) = ln area_ratio`; the implicit derivative is
/// `dM = -(dlnA/dgamma) / (dlnA/dM) dgamma + dar / (ar dlnA/dM)`.
fn mach_root_d(mach: f64) -> impl Fn(&[Dual<2>; 2]) -> Dual<2> {
    move |x| {
        let [gamma, ar] = *x;
        let ln_a = area_d(Dual::<2>::var(gamma.v, 0), Dual::<2>::var(mach, 1)).ln();
        let [dg, dm] = ln_a.g;
        let (c_gamma, c_ar) = if dm == 0.0 {
            // M = 1: the slope with respect to the area ratio is infinite, M = 1 for any gamma.
            (0.0, INF)
        } else {
            (-dg / dm, 1.0 / (ar.v * dm))
        };
        let mut g = [0.0; 2];
        for ((o, a), b) in g.iter_mut().zip(gamma.g).zip(ar.g) {
            let ta = if a == 0.0 { 0.0 } else { a * c_gamma };
            let tb = if b == 0.0 { 0.0 } else { b * c_ar };
            *o = ta + tb;
        }
        Dual { v: mach, g }
    }
}

/// `mach_from_area_ratio` with numbers that have an uncertainty. The derivative is the implicit
/// derivative of the equation that the plain call solves. At `area_ratio = 1` the slope with
/// respect to `area_ratio` is infinite: the result is an `Unavailable` error when `area_ratio`
/// has a standard deviation above 0, and the plain value with standard deviation 0 when the
/// inputs are exact. A nominal `area_ratio` within 2 standard deviations of 1 gives `near_limit`.
///
/// # Usage
///
/// Use this when inputs have a standard deviation; the plain call [`mach_from_area_ratio`] has no uncertainty.
///
/// # Errors
/// `Plain` for an invalid nominal input, `BadStdDev` for a bad standard deviation, `Unavailable`
/// for no slope.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::rocket_gamma::mach_from_area_ratio_u;
/// use ricemath_combustion::uncertain::Measured;
/// let m = mach_from_area_ratio_u(Measured::exact(1.2), Measured::new(5.0, 0.1)?, true)?;
/// assert!(m.std_dev > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `mach_from_area_ratio`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`mach_from_area_ratio`].
pub fn mach_from_area_ratio_u<T: Float>(
    gamma: Measured<T>,
    area_ratio: Measured<T>,
    supersonic: bool,
) -> Result<Uncertain<T>, UncertainError> {
    let v = mach_from_area_ratio(gamma.value(), area_ratio.value(), supersonic)?;
    let d = mach_root_d(v.to_f64());
    run_u1(v, &[gamma, area_ratio], &[GAMMA, AREA_RATIO], &d)
}

/// `mach_from_area_ratio` with arrays, an optional correlation matrix and the full gradient
/// (order `gamma`, `area_ratio`). At `area_ratio = 1` the output is unavailable.
///
/// # Usage
///
/// Use this when you need the gradient or correlated inputs; use [`mach_from_area_ratio_u`] for one result.
///
/// # Errors
/// As `mach_from_area_ratio_u`, and `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::rocket_gamma::mach_from_area_ratio_propagate;
/// let r = mach_from_area_ratio_propagate([1.2, 5.0], [0.0, 0.1], true, None)?;
/// assert!(r.gradient[1] > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `mach_from_area_ratio`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`mach_from_area_ratio_u`].
pub fn mach_from_area_ratio_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    supersonic: bool,
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [g, ar] = x;
    let v = mach_from_area_ratio(g, ar, supersonic)?;
    let d = mach_root_d(v.to_f64());
    run_p1(v, x, std_dev, correlation, &[GAMMA, AREA_RATIO], &d)
}

fn normal_shock_d(x: &[Dual<2>; 2]) -> [Dual<2>; 5] {
    let [gamma, mach] = *x;
    let gm = gamma - 1.0;
    let gp = gamma + 1.0;
    let m2m1 = (mach - 1.0) * (mach + 1.0);
    let dp = 2.0 * (gamma / gp) * m2m1;
    let dr = 2.0 * m2m1 / (gp + gm * m2m1);
    let pressure = 1.0 + dp;
    let density = 1.0 + dr;
    let downstream = ((1.0 + gm / gp * m2m1) / pressure).sqrt();
    let stagnation = ((gamma * dr.ln_1p() - dp.ln_1p()) / gm).exp();
    [
        downstream,
        pressure,
        density,
        pressure / density,
        stagnation,
    ]
}

/// `normal_shock` with numbers that have an uncertainty. `mach` within 2 standard deviations of
/// 1 gives a `near_limit` warning.
///
/// # Usage
///
/// Use this when inputs have a standard deviation; the plain call [`normal_shock`] has no uncertainty.
///
/// # Errors
/// `Plain` for an invalid nominal input, `BadStdDev` for a bad standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::rocket_gamma::normal_shock_u;
/// use ricemath_combustion::uncertain::Measured;
/// let s = normal_shock_u(Measured::exact(1.4), Measured::new(2.0, 0.05)?)?;
/// assert!(s.pressure_ratio.is_ok());
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `normal_shock`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`normal_shock`].
pub fn normal_shock_u<T: Float>(
    gamma: Measured<T>,
    mach: Measured<T>,
) -> Result<NormalShockU<T>, UncertainError> {
    let v = normal_shock(gamma.value(), mach.value())?;
    let [m2, pr, dr, tr, st] = run_u(v, &[gamma, mach], &[GAMMA, MACH_SHOCK], &normal_shock_d)?;
    Ok(NormalShockU {
        mach_downstream: m2,
        pressure_ratio: pr,
        density_ratio: dr,
        temperature_ratio: tr,
        stagnation_pressure_ratio: st,
    })
}

/// `normal_shock` with arrays, an optional correlation matrix and the full gradient of each
/// output (order `gamma`, `mach`).
///
/// # Usage
///
/// Use this when you need the gradient or correlated inputs; use [`normal_shock_u`] for one result.
///
/// # Errors
/// As `normal_shock_u`, and `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::rocket_gamma::normal_shock_propagate;
/// let r = normal_shock_propagate([1.4, 2.0], [0.0, 0.05], None)?;
/// assert!(r[1].is_ok());
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `normal_shock`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`normal_shock_u`].
pub fn normal_shock_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<[PropagatedField<T, 2>; 5], UncertainError> {
    let [g, m] = x;
    let v = normal_shock(g, m)?;
    run_p(
        v,
        x,
        std_dev,
        correlation,
        &[GAMMA, MACH_SHOCK],
        &normal_shock_d,
    )
}

fn shock_ratio_d(x: &[Dual<2>; 2]) -> Dual<2> {
    let [gamma, p] = *x;
    (1.0 + (p - 1.0) * ((gamma + 1.0) / gamma / 2.0)).sqrt()
}

/// `mach_from_shock_pressure_ratio` with numbers that have an uncertainty. `p2_p1` within 2
/// standard deviations of 1 gives a `near_limit` warning.
///
/// # Usage
///
/// Use this when inputs have a standard deviation; the plain call [`mach_from_shock_pressure_ratio`] has no uncertainty.
///
/// # Errors
/// `Plain` for an invalid nominal input, `BadStdDev` for a bad standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::rocket_gamma::mach_from_shock_pressure_ratio_u;
/// use ricemath_combustion::uncertain::Measured;
/// let m = mach_from_shock_pressure_ratio_u(Measured::exact(1.4), Measured::new(4.0, 0.1)?)?;
/// assert!(m.std_dev > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `mach_from_shock_pressure_ratio`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`mach_from_shock_pressure_ratio`].
pub fn mach_from_shock_pressure_ratio_u<T: Float>(
    gamma: Measured<T>,
    p2_p1: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let v = mach_from_shock_pressure_ratio(gamma.value(), p2_p1.value())?;
    run_u1(v, &[gamma, p2_p1], &[GAMMA, P2_P1], &shock_ratio_d)
}

/// `mach_from_shock_pressure_ratio` with arrays, an optional correlation matrix and the full
/// gradient (order `gamma`, `p2_p1`).
///
/// # Usage
///
/// Use this when you need the gradient or correlated inputs; use [`mach_from_shock_pressure_ratio_u`] for one result.
///
/// # Errors
/// As `mach_from_shock_pressure_ratio_u`, and `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::rocket_gamma::mach_from_shock_pressure_ratio_propagate;
/// let r = mach_from_shock_pressure_ratio_propagate([1.4, 4.0], [0.0, 0.1], None)?;
/// assert!(r.gradient[1] > 0.0);
/// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
/// ```
///
/// # References
///
/// Same result as `mach_from_shock_pressure_ratio`; see its sources.
/// - Status: complete.
///
/// # See also
///
/// [`mach_from_shock_pressure_ratio_u`].
pub fn mach_from_shock_pressure_ratio_propagate<T: Float>(
    x: [T; 2],
    std_dev: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    let [g, p] = x;
    let v = mach_from_shock_pressure_ratio(g, p)?;
    run_p1(v, x, std_dev, correlation, &[GAMMA, P2_P1], &shock_ratio_d)
}
