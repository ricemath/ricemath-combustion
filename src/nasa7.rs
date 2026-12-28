//! The NASA 7-term polynomial form of the thermodynamic functions of an ideal-gas species.
//!
//! The specification is in `spec/nasa7.yaml` and the tests are in `tests/nasa7.rs`.
//!
//! Two temperature intervals, `[t_low, t_mid]` (coefficients `low`) and `(t_mid, t_high]`
//! (coefficients `high`); `t = t_mid` takes `low`. With the coefficients `a1 .. a7` of the
//! interval:
//!
//! ```text
//! cp/R     = a1 + a2 t + a3 t^2 + a4 t^3 + a5 t^4
//! h/(R t)  = a1 + a2 t/2 + a3 t^2/3 + a4 t^3/4 + a5 t^4/5 + a6/t
//! s/R      = a1 ln t + a2 t + a3 t^2/2 + a4 t^3/3 + a5 t^4/4 + a7
//! g/(R t)  = h/(R t) - s/R
//!          = a1 (1 - ln t) - a2 t/2 - a3 t^2/6 - a4 t^3/12 - a5 t^4/20 + a6/t - a7
//! ```
//!
//! The method (design point D7): each polynomial part by Horner's rule in `t`, with the
//! divided coefficients (`a3 / 3` and so on) computed in the type; `g/(R t)` in its own
//! combined form, not as a difference of two calls. The crate holds no species data: the
//! caller gives the coefficients (`PLAN.md`, adjustment 2).

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::thermo::{Thermo, check_temperature};

/// The NASA 7-term coefficients of one species: two temperature intervals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nasa7<T> {
    t_low: T,
    t_mid: T,
    t_high: T,
    low: [T; 7],
    high: [T; 7],
}

impl<T: Float> Nasa7<T> {
    /// Makes the data of one species from the interval bounds in K and the 7 coefficients of
    /// each interval (`low` on `[t_low, t_mid]`, `high` on `(t_mid, t_high]`).
    ///
    /// # Usage
    /// For two-interval, 7-coefficient data; use [`crate::Nasa9`] for 9-term data.
    /// Bounds in K with `0 < t_low < t_mid < t_high`; every coefficient finite, in order `a1 .. a7`.
    /// `t = t_mid` takes `low`. The crate holds no species data, and continuity is not checked.
    /// Common mistakes: giving the high-temperature row as `low`; passing 9-term coefficients.
    ///
    /// # Errors
    /// [`Error::InvalidInput`], checked in this order: `"t_low"` (not finite or not greater
    /// than 0), `"t_mid"` (not finite or not greater than `t_low`), `"t_high"` (not finite
    /// or not greater than `t_mid`), `"low"` and `"high"` (a coefficient that is not
    /// finite).
    ///
    /// # Examples
    /// ```
    /// use ricemath_combustion::Nasa7;
    /// use ricemath_combustion::Thermo;
    /// // A species with cp/R = 3.5 at every temperature and h = 0 at 0 K.
    /// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    /// let sp = Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap();
    /// assert_eq!(sp.cp_r(1500.0).unwrap(), 3.5);
    /// assert_eq!(sp.h_rt(1500.0).unwrap(), 3.5);
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/nasa7.md#nasa7new`.
    /// - Status: complete.
    ///
    /// # See also
    /// - [`crate::Nasa9::new`]: the 9-term form with 1 to 3 intervals.
    /// - [`crate::Thermo`]: the functions of the species made here.
    /// - [`crate::System::new`]: groups species for an equilibrium solve.
    pub fn new(t_low: T, t_mid: T, t_high: T, low: [T; 7], high: [T; 7]) -> Result<Self, Error> {
        if !(t_low.is_finite() && t_low > T::ZERO) {
            return Err(invalid("t_low", "must be finite and greater than 0"));
        }
        if !(t_mid.is_finite() && t_mid > t_low) {
            return Err(invalid("t_mid", "must be finite and greater than t_low"));
        }
        if !(t_high.is_finite() && t_high > t_mid) {
            return Err(invalid("t_high", "must be finite and greater than t_mid"));
        }
        if !low.iter().all(|v| v.is_finite()) {
            return Err(invalid("low", "each coefficient must be finite"));
        }
        if !high.iter().all(|v| v.is_finite()) {
            return Err(invalid("high", "each coefficient must be finite"));
        }
        Ok(Self {
            t_low,
            t_mid,
            t_high,
            low,
            high,
        })
    }

    /// The bounds `(t_low, t_mid, t_high)` and the two coefficient rows, for the batch kernels.
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    pub(crate) fn parts(&self) -> ([T; 3], &[T; 7], &[T; 7]) {
        ([self.t_low, self.t_mid, self.t_high], &self.low, &self.high)
    }

    /// The checked temperature and the coefficients of its interval.
    pub(crate) fn coefficients(&self, t: T) -> Result<&[T; 7], Error> {
        check_temperature("t", t, (self.t_low, self.t_high))?;
        Ok(if t <= self.t_mid {
            &self.low
        } else {
            &self.high
        })
    }
}

impl<T: Float> Thermo<T> for Nasa7<T> {
    fn t_range(&self) -> (T, T) {
        (self.t_low, self.t_high)
    }

    fn cp_r(&self, t: T) -> Result<T, Error> {
        let [a1, a2, a3, a4, a5, _, _] = *self.coefficients(t)?;
        Ok(a1 + t * (a2 + t * (a3 + t * (a4 + t * a5))))
    }

    fn h_rt(&self, t: T) -> Result<T, Error> {
        let [a1, a2, a3, a4, a5, a6, _] = *self.coefficients(t)?;
        let c = |k: f64| T::from_f64(k);
        let poly =
            a1 + t * (a2 / c(2.0) + t * (a3 / c(3.0) + t * (a4 / c(4.0) + t * (a5 / c(5.0)))));
        Ok(poly + a6 / t)
    }

    fn s_r(&self, t: T) -> Result<T, Error> {
        let [a1, a2, a3, a4, a5, _, a7] = *self.coefficients(t)?;
        let c = |k: f64| T::from_f64(k);
        let poly = t * (a2 + t * (a3 / c(2.0) + t * (a4 / c(3.0) + t * (a5 / c(4.0)))));
        Ok(a1 * t.ln() + poly + a7)
    }

    fn g_rt(&self, t: T) -> Result<T, Error> {
        let [a1, a2, a3, a4, a5, a6, a7] = *self.coefficients(t)?;
        let c = |k: f64| T::from_f64(k);
        let poly = t * (a2 / c(2.0) + t * (a3 / c(6.0) + t * (a4 / c(12.0) + t * (a5 / c(20.0)))));
        Ok(a1 * (T::ONE - t.ln()) - poly + a6 / t - a7)
    }
}

#[cfg(test)]
mod tests {
    use super::Nasa7;
    use crate::error::Error;
    use crate::float::Float;
    use crate::thermo::Thermo;

    #[test]
    fn interval_choice_and_checks() {
        let low = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0_f64];
        let high = [2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0_f64];
        let sp = Nasa7::new(200.0, 1000.0, 6000.0, low, high).unwrap();
        assert_eq!(sp.cp_r(1000.0), Ok(1.0));
        assert_eq!(sp.cp_r(1_000.000_000_000_1), Ok(2.0));
        assert_eq!(sp.cp_r(200.0), Ok(1.0));
        assert_eq!(sp.cp_r(6000.0), Ok(2.0));
        assert_eq!(sp.cp_r(199.0), Err(Error::OutOfRange { name: "t" }));
        assert_eq!(sp.h_rt(6000.5), Err(Error::OutOfRange { name: "t" }));
        assert!(matches!(
            sp.s_r(f64::NAN),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert_eq!(sp.t_range(), (200.0, 6000.0));
    }

    #[test]
    fn g_is_h_minus_s() {
        let low = [3.1, 1e-3, -2e-7, 3e-11, -1e-15, -900.0, 4.2_f64];
        let sp = Nasa7::new(200.0, 1000.0, 6000.0, low, low).unwrap();
        for t in [300.0, 999.0, 2500.0] {
            let g = sp.g_rt(t).unwrap();
            let d = sp.h_rt(t).unwrap() - sp.s_r(t).unwrap();
            assert!(Float::abs(g - d) < 1e-12 * Float::abs(d));
        }
    }

    #[test]
    fn new_checks_in_order() {
        let c = [1.0_f32; 7];
        let mut nan = c;
        nan[6] = f32::NAN;
        let name = |r: Result<Nasa7<f32>, Error>| match r {
            Err(Error::InvalidInput { name, .. }) => name,
            _ => "ok",
        };
        assert_eq!(name(Nasa7::new(0.0, 1.0, 2.0, c, c)), "t_low");
        assert_eq!(name(Nasa7::new(1.0, 1.0, 2.0, c, c)), "t_mid");
        assert_eq!(name(Nasa7::new(1.0, 2.0, 2.0, c, c)), "t_high");
        assert_eq!(name(Nasa7::new(1.0, 2.0, 3.0, nan, c)), "low");
        assert_eq!(name(Nasa7::new(1.0, 2.0, 3.0, c, nan)), "high");
        assert_eq!(name(Nasa7::new(1.0, 2.0, 3.0, c, c)), "ok");
    }
}
