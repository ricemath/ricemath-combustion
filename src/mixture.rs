//! Ideal-gas mixtures of a fixed composition: the heat capacity, enthalpy and entropy, and the
//! temperature at a given enthalpy or entropy.
//!
//! Status: implemented in the seed; validated by `tests/mixture.rs` and `spec/mixture.yaml`.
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
/// # Errors
///
/// [`Error::InvalidInput`]: `"n"` (a length other than `thermo.len()`, a value not finite
/// or less than 0, a sum not greater than 0), then `"t"` (not finite, not greater than 0);
/// [`Error::OutOfRange`] `"t"` outside the range of a species.
///
/// # Example
///
/// ```
/// use ricemath_combustion::{Nasa7, mixture_cp_r};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap(); 2];
/// assert_eq!(mixture_cp_r(&sp, &[1.0, 2.0], 1200.0).unwrap(), 10.5);
/// ```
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
/// # Errors
///
/// As [`mixture_cp_r`].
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
/// # Errors
///
/// As [`mixture_cp_r`], then [`Error::InvalidInput`] `"p_ratio"` (not finite, not greater
/// than 0).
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
/// The search: the private bracketing solver on `mixture_h_r(t) - h_r` between the ends of
/// the common range; the result is within about `4 eps t` of the root of the computed
/// function.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"n"` (as [`mixture_cp_r`]), then `"h_r"` (not finite);
/// [`Error::NoSolution`] when `h_r` is outside the enthalpies at the ends of the range;
/// [`Error::NoConvergence`] after 200 iterations.
///
/// # Example
///
/// ```
/// use ricemath_combustion::{Nasa7, mixture_h_r, temperature_from_enthalpy};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let h = mixture_h_r(&sp, &[2.0], 2500.0).unwrap();
/// let t = temperature_from_enthalpy(&sp, &[2.0], h).unwrap();
/// assert!((t - 2500.0).abs() < 1e-9);
/// ```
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
/// # Errors
///
/// [`Error::InvalidInput`] `"n"`, then `"s_r"` (not finite), then `"p_ratio"` (not finite,
/// not greater than 0); [`Error::NoSolution`] when `s_r` is outside the entropies at the ends
/// of the range; [`Error::NoConvergence`] after 200 iterations.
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
