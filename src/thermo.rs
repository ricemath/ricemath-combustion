//! The thermodynamic functions of one ideal-gas species, as a trait, and the gas constant.
//!
//! Design point D2 (`PLAN.md`). [`Nasa7`](crate::Nasa7) implements the trait in the seed; the
//! NASA 9-term type of a later row implements it too. Every mixture, equilibrium and rocket
//! function takes a slice of a type that implements [`Thermo`], so a caller can bring other
//! data forms.

use crate::error::Error;
use crate::float::Float;

/// The molar gas constant in J/(mol K) (exact in the SI since 2019).
pub const GAS_CONSTANT: f64 = 8.314_462_618_153_24;

/// The dimensionless thermodynamic functions of one ideal-gas species at the reference
/// pressure, as functions of the temperature `t` in K.
///
/// Each function checks `t` first: not finite or not greater than 0 gives
/// [`Error::InvalidInput`] with the name `"t"`; outside [`Thermo::t_range`] gives
/// [`Error::OutOfRange`] with the name `"t"`.
pub trait Thermo<T: Float> {
    /// The temperature range `(t_low, t_high)` of the data, both ends included.
    fn t_range(&self) -> (T, T);
    /// The heat capacity at constant pressure divided by `R`.
    ///
    /// # Errors
    ///
    /// See the trait doc.
    fn cp_r(&self, t: T) -> Result<T, Error>;
    /// The enthalpy divided by `R t`.
    ///
    /// # Errors
    ///
    /// See the trait doc.
    fn h_rt(&self, t: T) -> Result<T, Error>;
    /// The entropy at the reference pressure divided by `R`.
    ///
    /// # Errors
    ///
    /// See the trait doc.
    fn s_r(&self, t: T) -> Result<T, Error>;
    /// The Gibbs energy at the reference pressure divided by `R t`: `h_rt - s_r`.
    ///
    /// # Errors
    ///
    /// See the trait doc.
    fn g_rt(&self, t: T) -> Result<T, Error>;
}

/// The common temperature range of a set of species: the largest `t_low` and the smallest
/// `t_high`. `None` for an empty set or when the ranges do not overlap.
pub(crate) fn common_range<T: Float, S: Thermo<T>>(thermo: &[S]) -> Option<(T, T)> {
    let mut it = thermo.iter();
    let (mut lo, mut hi) = it.next()?.t_range();
    for s in it {
        let (a, b) = s.t_range();
        if a > lo {
            lo = a;
        }
        if b < hi {
            hi = b;
        }
    }
    (lo < hi).then_some((lo, hi))
}

/// Checks a temperature against a range: `InvalidInput` (not finite, not greater than 0) or
/// `OutOfRange`, both with the given name.
pub(crate) fn check_temperature<T: Float>(
    name: &'static str,
    t: T,
    range: (T, T),
) -> Result<(), Error> {
    crate::error::check_positive(name, t)?;
    if t < range.0 || t > range.1 {
        return Err(Error::OutOfRange { name });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::common_range;
    use crate::Nasa7;

    #[test]
    fn intersection_selects_inner_bounds_and_rejects_touching_ranges() {
        let c = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let wide = Nasa7::new(100.0_f64, 500.0, 900.0, c, c).unwrap();
        let inner = Nasa7::new(200.0, 500.0, 800.0, c, c).unwrap();
        assert_eq!(common_range(&[wide, inner]), Some((200.0, 800.0)));
        assert_eq!(common_range(&[inner, wide]), Some((200.0, 800.0)));
        assert_eq!(common_range(&[inner, inner]), Some((200.0, 800.0)));
        let touching = Nasa7::new(800.0, 900.0, 1000.0, c, c).unwrap();
        assert_eq!(common_range(&[inner, touching]), None);
        assert_eq!(common_range::<f64, Nasa7<f64>>(&[]), None);
    }

    /// A species with only a temperature range, to reach bounds that `Nasa7::new` rejects.
    #[derive(Clone, Copy)]
    struct Range(f64, f64);

    impl super::Thermo<f64> for Range {
        fn t_range(&self) -> (f64, f64) {
            (self.0, self.1)
        }
        fn cp_r(&self, _t: f64) -> Result<f64, crate::Error> {
            Ok(1.0)
        }
        fn h_rt(&self, _t: f64) -> Result<f64, crate::Error> {
            Ok(1.0)
        }
        fn s_r(&self, _t: f64) -> Result<f64, crate::Error> {
            Ok(1.0)
        }
        fn g_rt(&self, _t: f64) -> Result<f64, crate::Error> {
            Ok(0.0)
        }
    }

    fn bits(r: Option<(f64, f64)>) -> Option<(u64, u64)> {
        r.map(|(lo, hi)| (lo.to_bits(), hi.to_bits()))
    }

    #[test]
    fn equal_bounds_keep_the_first_species_bound() {
        // +0 and -0 compare equal; a bound that is only equal must not replace the first one.
        let lows = [Range(0.0, 1.0), Range(-0.0, 1.0)];
        assert_eq!(
            bits(common_range(&lows)),
            Some((0.0_f64.to_bits(), 1.0_f64.to_bits()))
        );
        let lows = [Range(-0.0, 1.0), Range(0.0, 1.0)];
        assert_eq!(
            bits(common_range(&lows)),
            Some(((-0.0_f64).to_bits(), 1.0_f64.to_bits()))
        );
        let highs = [Range(-1.0, 0.0), Range(-1.0, -0.0)];
        assert_eq!(
            bits(common_range(&highs)),
            Some(((-1.0_f64).to_bits(), 0.0_f64.to_bits()))
        );
        let highs = [Range(-1.0, -0.0), Range(-1.0, 0.0)];
        assert_eq!(
            bits(common_range(&highs)),
            Some(((-1.0_f64).to_bits(), (-0.0_f64).to_bits()))
        );
    }
}
