//! Ideal-gas mixtures of a fixed composition: the heat capacity, enthalpy and entropy, and the
//! temperature at a given enthalpy or entropy.
//!
//! The specification is in `spec/mixture.yaml` and the tests are in `tests/mixture.rs`.
//!
//! The moles `n` (one value for each species, each at least 0) are in the unit of the
//! caller (for example mol, or mol per kg of mixture); the results are per that unit:
//!
//! ```text
//! Cp/R = sum n_j cp_j/R                                  (mol)
//! H/R  = t * sum n_j h_j/(R t)                           (mol K)
//! S/R  = sum over n_j > 0 of n_j (s_j/R - ln(n_j / n) - ln p_ratio),  n = sum n_j   (mol)
//! ```
//!
//! `p_ratio` is the pressure divided by the reference pressure of the species data. The
//! sums run over the species in their order, one plain accumulation each (design point D10).
//! The temperature inversions search the common temperature range of the species (the
//! largest `t_low`, the smallest `t_high`) with the private solver of `src/solver.rs` (design
//! point D9).

use crate::error::{Error, check_finite, check_moles, check_positive};
use crate::float::Float;
use crate::solver::root;
use crate::thermo::{Thermo, common_range};

/// The heat capacity of a mixture at constant pressure divided by `R`, `sum n_j cp_j/R`.
///
/// # Usage
/// For `Cp` of a fixed composition; for one species use [`crate::Thermo::cp_r`].
/// `n`: moles, one finite value >= 0 per species, positive sum.
/// `t`: K, finite, > 0, within each species range.
/// The result is `Cp/R` in the unit of `n` (an extensive sum, not per mole of mixture).
/// Common mistakes: forgetting to multiply by [`crate::GAS_CONSTANT`]; `t` in degrees Celsius.
///
/// # Errors
/// [`Error::InvalidInput`]: `"n"` (a length other than `thermo.len()`, a value not finite
/// or less than 0, a sum not greater than 0), then `"t"` (not finite, not greater than 0);
/// [`Error::OutOfRange`] `"t"` outside the range of a species.
///
/// # Examples
/// ```
/// use ricemath_combustion::mixture_cp_r;
/// use ricemath_combustion::Nasa7;
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// assert_eq!(mixture_cp_r(&sp, &[3.0], 1200.0).unwrap(), 10.5);
/// ```
///
/// # References
///
/// - Method: `docs/methods/mixture.md#mixture_cp_r`.
/// - Status: complete.
///
/// # See also
/// - [`mixture_h_r`]: enthalpy of the same mixture.
/// - [`mixture_s_r`]: entropy, with the mixing term.
/// - [`crate::frozen_gamma`]: heat capacity ratio at frozen composition.
pub fn mixture_cp_r<T: Float, S: Thermo<T>>(thermo: &[S], n: &[T], t: T) -> Result<T, Error> {
    check_moles("n", thermo.len(), n)?;
    check_positive("t", t)?;
    let mut acc = T::ZERO;
    for (s, &nj) in thermo.iter().zip(n) {
        acc = acc + nj * s.cp_r(t)?;
    }
    Ok(acc)
}

/// The enthalpy of a mixture divided by `R`, `t * sum n_j h_j/(R t)` (unit: mol K).
///
/// # Usage
/// For energy balances at constant pressure; use [`crate::mixture_u_r`] at constant volume.
/// `n`: moles, one finite value >= 0 per species, positive sum.
/// `t`: K, finite, > 0, within each species range.
/// The result is `H/R` in mol K (for `n` in mol), not J.
/// Common mistakes: comparing it with an enthalpy in J; `t` in degrees Celsius.
///
/// # Errors
/// As [`mixture_cp_r`]: [`Error::InvalidInput`] for `"n"`, then `"t"`;
/// [`Error::OutOfRange`] for `t` outside the range of a species.
///
/// # Examples
/// ```
/// use ricemath_combustion::mixture_h_r;
/// use ricemath_combustion::Nasa7;
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let h = mixture_h_r(&sp, &[2.0], 1000.0).unwrap();
/// assert!((h - 7000.0).abs() < 1e-9);
/// ```
///
/// # References
///
/// - Method: `docs/methods/mixture.md#mixture_h_r`.
/// - Status: complete.
///
/// # See also
/// - [`temperature_from_enthalpy`]: the inverse, `t` from `H/R`.
/// - [`crate::mixture_u_r`]: internal energy `U/R`.
/// - [`crate::reaction_h_r`]: enthalpy change of a reaction.
pub fn mixture_h_r<T: Float, S: Thermo<T>>(thermo: &[S], n: &[T], t: T) -> Result<T, Error> {
    check_moles("n", thermo.len(), n)?;
    check_positive("t", t)?;
    let mut acc = T::ZERO;
    for (s, &nj) in thermo.iter().zip(n) {
        acc = acc + nj * s.h_rt(t)?;
    }
    Ok(t * acc)
}

/// The entropy of an ideal-gas mixture divided by `R`, with the mixing term:
/// `sum over n_j > 0 of n_j (s_j/R - ln(n_j / n) - ln p_ratio)`.
///
/// # Usage
/// For the entropy of a fixed composition; for one species use [`crate::Thermo::s_r`].
/// `n`: moles, one finite value >= 0 per species, positive sum.
/// `t`: K, finite, > 0, within each species range.
/// `p_ratio`: pressure divided by the reference pressure of the species data, finite and > 0.
/// The result is `S/R` in the unit of `n`; a species with zero moles adds nothing.
/// Common mistakes: a pressure in Pa as `p_ratio`; adding the mixing term a second time.
///
/// # Errors
/// As [`mixture_cp_r`] for `"n"` and `"t"`, with [`Error::InvalidInput`] `"p_ratio"` (not finite,
/// not greater than 0) checked after them and before the species ranges ([`Error::OutOfRange`]).
///
/// # Examples
/// ```
/// use ricemath_combustion::mixture_s_r;
/// use ricemath_combustion::Nasa7;
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let s1 = mixture_s_r(&sp, &[1.0], 1000.0, 1.0).unwrap();
/// let s10 = mixture_s_r(&sp, &[1.0], 1000.0, 10.0).unwrap();
/// assert!((s1 - s10 - 10.0_f64.ln()).abs() < 1e-12);
/// ```
///
/// # References
///
/// - Gordon, S. (1994), section 2.3, equations (2.16) and (2.17), page 6; read: direct.
/// - Method: `docs/methods/mixture.md#mixture_s_r`.
/// - Status: complete.
///
/// # See also
/// - [`temperature_from_entropy`]: the inverse, `t` from `S/R`.
/// - [`mixture_h_r`]: enthalpy of the same mixture.
/// - [`crate::reaction_ln_kp`]: equilibrium constant of a reaction.
pub fn mixture_s_r<T: Float, S: Thermo<T>>(
    thermo: &[S],
    n: &[T],
    t: T,
    p_ratio: T,
) -> Result<T, Error> {
    let total = check_moles("n", thermo.len(), n)?;
    check_positive("t", t)?;
    check_positive("p_ratio", p_ratio)?;
    entropy_sum(thermo, n, total, t, p_ratio.ln())
}

/// The entropy sum of [`mixture_s_r`] after the checks.
fn entropy_sum<T: Float, S: Thermo<T>>(
    thermo: &[S],
    n: &[T],
    total: T,
    t: T,
    ln_p: T,
) -> Result<T, Error> {
    let mut acc = T::ZERO;
    for (s, &nj) in thermo.iter().zip(n) {
        let sj = s.s_r(t)?;
        if nj > T::ZERO {
            acc = acc + nj * (sj - (nj / total).ln() - ln_p);
        }
    }
    Ok(acc)
}

/// The common temperature range of the species, or `NoSolution`.
fn search_range<T: Float, S: Thermo<T>>(thermo: &[S]) -> Result<(T, T), Error> {
    common_range(thermo).ok_or(Error::NoSolution {
        reason: "the temperature ranges of the species do not overlap",
    })
}

/// The temperature in K at which a mixture of the moles `n` has the enthalpy `h_r` (`H/R`,
/// mol K), in the common temperature range of the species.
///
/// # Usage
/// The inverse of [`mixture_h_r`]; the composition stays fixed (no reaction).
/// `n`: moles, one finite value >= 0 per species, positive sum.
/// `h_r`: finite `H/R` in mol K for these `n`, between the values at the ends of the range.
/// A bracketing search; the result is within about `4 eps t` of the root of the computed function.
/// Common mistakes: `h_r` in J, or for a different amount of moles than `n`.
///
/// # Errors
/// [`Error::InvalidInput`] `"n"` (as [`mixture_cp_r`]), then `"h_r"` (not finite);
/// [`Error::NoSolution`] when the species ranges do not overlap or `h_r` is outside the
/// enthalpies at the ends of the range; [`Error::NoConvergence`] after 200 iterations.
///
/// # Examples
/// ```
/// use ricemath_combustion::temperature_from_enthalpy;
/// use ricemath_combustion::{Nasa7, mixture_h_r};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let h = mixture_h_r(&sp, &[2.0], 2500.0).unwrap();
/// let t = temperature_from_enthalpy(&sp, &[2.0], h).unwrap();
/// assert!((t - 2500.0).abs() < 1e-9);
/// ```
///
/// # References
///
/// - Method: `docs/methods/mixture.md#temperature_from_enthalpy`.
/// - Status: complete.
///
/// # See also
/// - [`mixture_h_r`]: the forward function.
/// - [`temperature_from_entropy`]: `t` from entropy and pressure.
/// - [`crate::flame_temperature_hp`]: takes reactants instead of `h_r`.
pub fn temperature_from_enthalpy<T: Float, S: Thermo<T>>(
    thermo: &[S],
    n: &[T],
    h_r: T,
) -> Result<T, Error> {
    check_moles("n", thermo.len(), n)?;
    check_finite("h_r", h_r)?;
    let (lo, hi) = search_range(thermo)?;
    root(|t| Ok(mixture_h_r(thermo, n, t)? - h_r), lo, hi)
}

/// The temperature in K at which a mixture of the moles `n` at the pressure ratio `p_ratio`
/// has the entropy `s_r` (`S/R`, mol, with the mixing term of [`mixture_s_r`]), in the
/// common temperature range of the species.
///
/// # Usage
/// The inverse of [`mixture_s_r`], for an isentropic change at fixed composition.
/// `n`: moles, one finite value >= 0 per species, positive sum.
/// `s_r`: finite `S/R` for these `n`; `p_ratio`: final pressure / data pressure, finite, > 0.
/// `s_r` must lie between the entropies at the ends of the common species range.
/// Common mistakes: passing the initial pressure; leaving the mixing term out of `s_r`.
///
/// # Errors
/// [`Error::InvalidInput`] `"n"`, then `"s_r"` (not finite), then `"p_ratio"` (not finite,
/// not greater than 0); [`Error::NoSolution`] when the species ranges do not overlap or `s_r` is
/// outside the entropies at the ends of the range; [`Error::NoConvergence`] after 200 iterations.
///
/// # Examples
/// ```
/// use ricemath_combustion::temperature_from_entropy;
/// use ricemath_combustion::{Nasa7, mixture_s_r};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let s = mixture_s_r(&sp, &[2.0], 800.0, 5.0).unwrap();
/// let t = temperature_from_entropy(&sp, &[2.0], s, 5.0).unwrap();
/// assert!((t - 800.0).abs() < 1e-9);
/// ```
///
/// # References
///
/// - Method: `docs/methods/mixture.md#temperature_from_entropy`.
/// - Status: complete.
///
/// # See also
/// - [`mixture_s_r`]: the forward function.
/// - [`temperature_from_enthalpy`]: `t` from enthalpy.
/// - [`crate::equilibrium_sp`]: lets the composition change.
pub fn temperature_from_entropy<T: Float, S: Thermo<T>>(
    thermo: &[S],
    n: &[T],
    s_r: T,
    p_ratio: T,
) -> Result<T, Error> {
    let total = check_moles("n", thermo.len(), n)?;
    check_finite("s_r", s_r)?;
    check_positive("p_ratio", p_ratio)?;
    let ln_p = p_ratio.ln();
    let (lo, hi) = search_range(thermo)?;
    root(
        |t| Ok(entropy_sum(thermo, n, total, t, ln_p)? - s_r),
        lo,
        hi,
    )
}

#[rustfmt::skip]
#[path = "generated/mixture.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{mixture_s_r, temperature_from_entropy};
    use crate::error::Error;
    use crate::float::Float;
    use crate::nasa7::Nasa7;

    #[test]
    fn mixing_term_and_inverse() {
        let c = [2.5_f64, 0.0, 0.0, 0.0, 0.0, 0.0, 5.0];
        let sp = [Nasa7::new(200.0, 1000.0, 6000.0, c, c).unwrap(); 2];
        // Two equal parts: the mixing term is 2 ln 2.
        let s = mixture_s_r(&sp, &[1.0, 1.0], 500.0, 1.0).unwrap();
        let pure = mixture_s_r(&sp, &[2.0, 0.0], 500.0, 1.0).unwrap();
        let ln2 = Float::ln(2.0_f64);
        assert!(Float::abs(s - pure - 2.0 * ln2) < 1e-13);
        let t = temperature_from_entropy(&sp, &[1.0, 1.0], s, 1.0).unwrap();
        assert!(Float::abs(t - 500.0) < 1e-10);
        assert!(matches!(
            temperature_from_entropy(&sp, &[1.0, 1.0], 1e6, 1.0),
            Err(Error::NoSolution { .. })
        ));
    }
}
