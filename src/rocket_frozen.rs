//! Rocket performance with a frozen composition (variable heat capacity): the frozen ratio of
//! heat capacities, the frozen speed of sound, and the ideal expansion from a chamber through
//! the throat to an exit pressure.
//!
//! Status: implemented. Row `ROCKET-FROZEN` writes this module and its test file
//! `tests/rocket_frozen.rs`, and sets `status: implemented` in `spec/rocket_frozen.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn frozen_gamma<T: Float, S: Thermo<T>>(thermo: &[S], n: &[T], t: T) -> Result<T, Error>
//! pub fn frozen_sound_speed<T: Float, S: Thermo<T>>(thermo: &[S], n: &[T], molar_mass: &[T], t: T) -> Result<T, Error>
//! pub fn rocket_frozen<T: Float, S: Thermo<T>>(thermo: &[S], n: &[T], molar_mass: &[T], t_c: T, pc_pe: T) -> Result<Rocket<T>, Error>
//! pub(crate) fn max_flux<T: Float, F: FnMut(T) -> Result<T, Error>>(flux: F) -> Result<T, Error>
//! ```
//!
//! Units: `molar_mass` in kg/mol (one value for each species), temperatures in K, velocities
//! in m/s; `R = crate::GAS_CONSTANT`. `N = sum n_j`, `m = sum n_j M_j`.
//! `frozen_gamma = Cp / (Cp - N)` with `Cp = crate::mixture_cp_r(thermo, n, t)`;
//! `frozen_sound_speed = sqrt(frozen_gamma N R t / m)`. Checks: the errors of
//! `mixture_cp_r` (`"n"`, `"t"`), then `"molar_mass"` (a length other than the species, a
//! value not finite or not greater than 0).
//!
//! `rocket_frozen` checks, in this order: `"n"` (`check_moles`), `"molar_mass"`, `"t_c"`
//! (`check_temperature("t_c", ..)` on the common range: outside is `OutOfRange { name: "t_c"
//! }`), `"pc_pe"` (finite and greater than 1). The method (design point D15; pressures as
//! `p = p / p_c`):
//!
//! ```text
//! H_c = mixture_h_r(n, t_c);  S_c = mixture_s_r(n, t_c, 1)
//! state(p): T(p) = temperature_from_entropy(n, S_c, p);  H(p) = mixture_h_r(n, T(p))
//!           u(p) = sqrt(2 R (H_c - H(p)) / m);  flux(p) = p / (N T(p)) u(p)
//! throat: p_t = max_flux(flux)   (the maximum of the mass flux; for a frozen flow it is the sonic point)
//! 1 / pc_pe >= p_t: Err(InvalidInput { name: "pc_pe", .. })  (the exit must be below the throat)
//! exit: p_e = 1 / pc_pe, state(p_e)
//! cstar = N R T_t / (p_t m u_t);  area_ratio = (p_t u_t / T_t) / (p_e u_e / T_e)
//! cf = u_e / cstar;  isp_vacuum = u_e + N R T_e / (m u_e)
//! Rocket::from_array([t_c, T_t, p_t, T_e, u_e, area_ratio, cstar, cf, isp_vacuum])
//! ```
//!
//! `max_flux`: golden-section search for the maximum of `flux` on `[0.25, 0.95]`:
//! `g = 0.381_966_011_250_105_1`, `x1 = lo + g (hi - lo)`, `x2 = hi - g (hi - lo)`; keep the
//! part with the larger value (`f1 >= f2`: `hi = x2`, else `lo = x1`); stop when
//! `hi - lo <= sqrt(eps) hi`; return `(lo + hi) / 2`. An error of `flux` passes through. The
//! row `ROCKET-SHIFTING-EQUILIBRIUM` calls it too.
//!
//! Fixture rows: `frozen_gamma`, `frozen_sound_speed` (index `value`) and `rocket_frozen`
//! (one row for each field of `Rocket`; the throat fields `t_throat` and `pt_pc` have the
//! wider tolerance of the fixture header, because the maximum of the flux is flat).

use crate::error::{Error, check_moles, check_positive, invalid};
use crate::float::Float;
use crate::outcome::Rocket;
use crate::thermo::{Thermo, check_temperature, common_range};

/// The dimensionless frozen heat-capacity ratio `Cp / (Cp - N)`, where `Cp` is divided
/// by `R` and `N` is the total moles. The temperature `t` is in K.
///
/// # Usage
///
/// Use this for the local heat-capacity ratio of a mixture whose composition stays
/// fixed; use [`frozen_sound_speed`] for its acoustic speed or [`rocket_frozen()`]
/// for an expansion with changing temperature.
/// `n` has one finite, nonnegative mole amount per species and a positive finite sum.
/// `t` is finite, positive and inside every species range, in K; the result is dimensionless.
/// A local gamma is not generally constant along the nozzle; all-zero moles are invalid.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"n"` for a species-count mismatch, nonfinite or negative
/// amounts, or a nonpositive or nonfinite total; then `"t"` for nonfinite or
/// nonpositive temperature. [`Error::OutOfRange`] `"t"` outside any species range,
/// including a species with zero moles. Custom [`Thermo`] errors propagate.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::{Nasa7, frozen_gamma};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// assert_eq!(frozen_gamma(&sp, &[1.0], 1200.0).unwrap(), 1.4);
/// ```
///
/// # See also
///
/// [`frozen_sound_speed`] includes molar mass; [`crate::mixture_cp_r`] gives heat capacity.
pub fn frozen_gamma<T: Float, S: Thermo<T>>(thermo: &[S], n: &[T], t: T) -> Result<T, Error> {
    let cp = crate::mixture_cp_r(thermo, n, t)?;
    let total = n.iter().copied().fold(T::ZERO, |a, b| a + b);
    Ok(cp / (cp - total))
}

/// The frozen speed of sound `sqrt(gamma N R t / m)` in m/s, with `t` in K and
/// each species' `molar_mass` in kg/mol; `m = sum n_j M_j`.
///
/// # Usage
///
/// Use this for local acoustic speed at fixed composition; use [`frozen_gamma`]
/// for just the heat-capacity ratio or [`rocket_frozen()`] for nozzle exit speed.
/// `n` has one finite, nonnegative mole amount per species and a positive finite sum.
/// `molar_mass` has one finite, positive value per species in kg/mol.
/// `t` is finite, positive and within every species range, in K; speed is in m/s.
/// Do not supply g/mol or confuse acoustic speed with the nozzle flow velocity.
///
/// # Errors
///
/// As [`frozen_gamma`]: [`Error::InvalidInput`] for invalid `"n"` or `"t"`,
/// [`Error::OutOfRange`] for `"t"` outside species data, and custom [`Thermo`] errors.
/// Then [`Error::InvalidInput`] `"molar_mass"` for a species-count mismatch or a
/// nonfinite or nonpositive value.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::{Nasa7, frozen_sound_speed};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let a = frozen_sound_speed(&sp, &[1.0], &[0.028], 1200.0).unwrap();
/// let expected = (1.4 * ricemath_combustion::GAS_CONSTANT * 1200.0 / 0.028).sqrt();
/// assert!((a - expected).abs() <= 1e-9 * expected);
/// ```
///
/// # See also
///
/// [`frozen_gamma`] gives the local heat-capacity ratio; [`rocket_frozen()`] computes nozzle flow.
pub fn frozen_sound_speed<T: Float, S: Thermo<T>>(
    thermo: &[S],
    n: &[T],
    molar_mass: &[T],
    t: T,
) -> Result<T, Error> {
    let gamma = frozen_gamma(thermo, n, t)?;
    let mass = mixture_mass(n, molar_mass)?;
    let total = n.iter().copied().fold(T::ZERO, |a, b| a + b);
    Ok((gamma * total * T::from_f64(crate::GAS_CONSTANT) * t / mass).sqrt())
}

/// Checks the species molar masses and accumulates the mixture mass in species order.
fn mixture_mass<T: Float>(n: &[T], molar_mass: &[T]) -> Result<T, Error> {
    if molar_mass.len() != n.len() {
        return Err(invalid(
            "molar_mass",
            "must have one value for each species",
        ));
    }
    let mut mass = T::ZERO;
    for (&nj, &mj) in n.iter().zip(molar_mass) {
        check_positive("molar_mass", mj)?;
        mass = mass + nj * mj;
    }
    Ok(mass)
}

/// Ideal frozen-composition expansion with variable heat capacity from a chamber at rest.
/// The isentropic state has `u = sqrt(2 R (H_c - H) / m)`; the throat maximizes mass flux.
/// See the module equations for `cstar`, area ratio and thrust. Temperatures are in K,
/// molar masses in kg/mol, velocities (including vacuum specific impulse) in m/s.
///
/// # Usage
///
/// Use this for nozzle performance with fixed composition and variable heat capacity;
/// use [`crate::rocket_shifting()`] when composition changes through equilibrium.
/// `n` has one finite, nonnegative mole amount per species and a positive finite sum;
/// `molar_mass` has one finite, positive kg/mol value per species.
/// `t_c` is finite, positive and in the common species range, in K. Finite `pc_pe > 1`
/// is chamber/exit pressure, with exit pressure below the throat; do not invert it.
/// Velocities and vacuum specific impulse are in m/s, not seconds. Prefer `f64` for
/// tighter accuracy: relative bounds (`f64`/`f32`) are `1e-9`/`2e-3`, or `1e-6`/`1e-2` for throat fields.
///
/// # Errors
///
/// [`Error::InvalidInput`], checked in order: invalid `"n"` as in [`frozen_gamma`];
/// `"molar_mass"` with wrong length or nonfinite/nonpositive values; nonfinite or
/// nonpositive `"t_c"`; nonfinite `"pc_pe"` or a value at most 1.
/// [`Error::OutOfRange`] `"t_c"` if species ranges have no common interval or exclude it.
/// [`Error::InvalidInput`] `"pc_pe"` also occurs if exit pressure is at or above the throat.
/// Entropy inversions return [`Error::NoSolution`] for states outside the temperature
/// range or [`Error::NoConvergence`] after 200 root iterations. Species errors propagate;
/// nonfinite computed entropy returns [`Error::InvalidInput`] `"s_r"`.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::{Nasa7, rocket_frozen};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let r = rocket_frozen(&sp, &[1.0], &[0.028], 3000.0, 10.0).unwrap();
/// assert_eq!(r.cf, r.velocity_exit / r.cstar);
/// assert!(r.t_exit < r.t_throat && r.t_throat < r.t_chamber);
/// ```
///
/// # See also
///
/// [`crate::rocket_shifting()`] allows equilibrium composition changes; [`frozen_sound_speed`] gives local sound speed;
/// [`crate::exhaust_velocity`] assumes constant gamma.
pub fn rocket_frozen<T: Float, S: Thermo<T>>(
    thermo: &[S],
    n: &[T],
    molar_mass: &[T],
    t_c: T,
    pc_pe: T,
) -> Result<Rocket<T>, Error> {
    let total = check_moles("n", thermo.len(), n)?;
    let mass = mixture_mass(n, molar_mass)?;
    let range = common_range(thermo).ok_or(Error::OutOfRange { name: "t_c" })?;
    check_temperature("t_c", t_c, range)?;
    if !(pc_pe.is_finite() && pc_pe > T::ONE) {
        return Err(invalid("pc_pe", "must be finite and greater than 1"));
    }
    let gas = T::from_f64(crate::GAS_CONSTANT);
    let hc = crate::mixture_h_r(thermo, n, t_c)?;
    let sc = crate::mixture_s_r(thermo, n, t_c, T::ONE)?;
    let state = |p| -> Result<(T, T), Error> {
        let t = crate::temperature_from_entropy(thermo, n, sc, p)?;
        let h = crate::mixture_h_r(thermo, n, t)?;
        Ok((t, (T::TWO * gas * (hc - h) / mass).sqrt()))
    };
    let pt = max_flux(|p| {
        let (t, u) = state(p)?;
        Ok(p / (total * t) * u)
    })?;
    let pe = T::ONE / pc_pe;
    if pe >= pt {
        return Err(invalid(
            "pc_pe",
            "the exit pressure must be below the throat",
        ));
    }
    let (tt, ut) = state(pt)?;
    let (te, ue) = state(pe)?;
    let cstar = total * gas * tt / (pt * mass * ut);
    let area_ratio = (pt * ut / tt) / (pe * ue / te);
    let cf = ue / cstar;
    let isp_vacuum = ue + total * gas * te / (mass * ue);
    Ok(Rocket::from_array([
        t_c, tt, pt, te, ue, area_ratio, cstar, cf, isp_vacuum,
    ]))
}

/// Maximizes the mass flux on the prescribed pressure interval by golden-section search.
pub(crate) fn max_flux<T: Float, F: FnMut(T) -> Result<T, Error>>(mut flux: F) -> Result<T, Error> {
    let (mut lo, mut hi) = (T::from_f64(0.25), T::from_f64(0.95));
    let g = T::from_f64(0.381_966_011_250_105_1);
    let mut x1 = lo + g * (hi - lo);
    let mut x2 = hi - g * (hi - lo);
    let mut f1 = flux(x1)?;
    let mut f2 = flux(x2)?;
    while hi - lo > T::EPSILON.sqrt() * hi {
        if f1 >= f2 {
            hi = x2;
            x2 = x1;
            f2 = f1;
            x1 = lo + g * (hi - lo);
            f1 = flux(x1)?;
        } else {
            lo = x1;
            x1 = x2;
            f1 = f2;
            x2 = hi - g * (hi - lo);
            f2 = flux(x2)?;
        }
    }
    Ok((lo + hi) / T::TWO)
}

#[cfg(test)]
mod tests {
    use super::max_flux;
    use crate::{Error, Float};

    #[test]
    fn search_contracts_for_increasing_and_decreasing_flux() {
        for increasing in [false, true] {
            let mut calls = 0;
            let p = max_flux(|p: f64| {
                calls += 1;
                assert!(calls < 100, "search must contract on either branch");
                Ok(if increasing { p } else { -p })
            })
            .unwrap();
            let endpoint = if increasing { 0.95 } else { 0.25 };
            assert!(Float::abs(p - endpoint) < 1e-7);
        }
    }

    #[test]
    fn tmp_search_equal_width() {
        let s = f32::EPSILON.sqrt();
        let g = 0.381_966_011_250_105_1_f64 as f32;
        let mut hits = 0;
        for k in 0..700_000u32 {
            let p0 = 0.25_f32 + k as f32 * 1e-6;
            let fl = |x: f32| -(x - p0) * (x - p0);
            let (mut lo, mut hi) = (0.25_f32, 0.95_f32);
            let mut x1 = lo + g * (hi - lo);
            let mut x2 = hi - g * (hi - lo);
            let mut f1 = fl(x1);
            let mut f2 = fl(x2);
            loop {
                if hi - lo == s * hi {
                    if hits < 10 {
                        println!("HIT k={k} p0bits={:#x} lo={lo} hi={hi}", p0.to_bits());
                    }
                    hits += 1;
                }
                if !(hi - lo > s * hi) {
                    break;
                }
                if f1 >= f2 {
                    hi = x2; x2 = x1; f2 = f1; x1 = lo + g * (hi - lo); f1 = fl(x1);
                } else {
                    lo = x1; x1 = x2; f1 = f2; x2 = hi - g * (hi - lo); f2 = fl(x2);
                }
            }
        }
        println!("HITS {hits}");
    }

    #[test]
    fn quadratic_maximum_and_error() {
        let mut calls = 0;
        let p = max_flux(|p: f64| {
            calls += 1;
            assert!(
                calls < 100,
                "golden-section search must contract the bracket"
            );
            Ok(-(p - 0.6) * (p - 0.6))
        })
        .unwrap();
        assert!(Float::abs(p - 0.6) < 1e-7);
        assert_eq!(
            max_flux::<f64, _>(|_| Err(Error::Singular)),
            Err(Error::Singular)
        );
    }
}
