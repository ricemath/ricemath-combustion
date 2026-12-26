//! The NASA 9-term polynomial form of the thermodynamic functions of an ideal-gas species.
//!
//! Validated by `tests/nasa9.rs` and `spec/nasa9.yaml`.
//!
//! Public API (the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct Nasa9<T> { count: usize, bounds: [T; 4], coefficients: [[T; 9]; 3] }   (private fields)
//! impl<T: Float> Nasa9<T> {
//!     pub fn new(bounds: &[T], coefficients: &[[T; 9]]) -> Result<Self, Error>
//! }
//! impl<T: Float> Thermo<T> for Nasa9<T> { t_range, cp_r, h_rt, s_r, g_rt }
//! ```
//!
//! `new`: 1 to 3 intervals. Checks, in this order, each an `Error::InvalidInput`
//! (`crate::error::invalid`): `"t"` when `coefficients.len()` is not 1, 2 or 3, or
//! `bounds.len()` is not `coefficients.len() + 1`, or a bound is not finite, or the first
//! bound is not greater than 0, or the bounds do not rise strictly; `"a"` when a coefficient is
//! not finite. Unused intervals of the arrays hold zeros.
//!
//! The temperature check of each `Thermo` function: `crate::thermo::check_temperature("t", t,
//! (first bound, last bound))`. Interval `i` is the first interval with `t <= bounds[i + 1]`
//! (so a shared bound takes the lower interval, as in `src/nasa7.rs`). With the 9
//! coefficients `a1 .. a7, b1, b2` of the interval (method, design point D7; keep the
//! operation order; `c(x)` is `T::from_f64(x)`):
//!
//! ```text
//! cp/R    = a1/t^2 + a2/t + a3 + t (a4 + t (a5 + t (a6 + t a7)))
//! h/(R t) = -a1/t^2 + a2 ln(t)/t + a3 + t (a4/c(2) + t (a5/c(3) + t (a6/c(4) + t a7/c(5)))) + b1/t
//! s/R     = -a1/(c(2) t^2) - a2/t + a3 ln(t) + t (a4 + t (a5/c(2) + t (a6/c(3) + t a7/c(4)))) + b2
//! g/(R t) = -a1/(c(2) t^2) + a2 (1 + ln t)/t + a3 (1 - ln t)
//!           - t (a4/c(2) + t (a5/c(6) + t (a6/c(12) + t a7/c(20)))) + b1/t - b2
//! ```
//!
//! `t^2` is `t * t`. These forms follow from `cp/R` by `h = integral of cp dt` and
//! `s = integral of cp/t dt`; route S of the fixtures checks that relation by quadrature.
//! Fixture rows: `nasa9_cp_r`, `nasa9_h_rt`, `nasa9_s_r`, `nasa9_g_rt` (index `value`) and
//! `nasa9_new` (error rows; the column `variant` names the change of the input).

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::thermo::{Thermo, check_temperature};

/// NASA 9-term coefficients of one ideal-gas species in one to three intervals.
///
/// Bounds are in K; results are dimensionless `cp/R`, `h/(R t)`, `s/R`, and
/// `g/(R t)`. The formulas are given in the module documentation. Coefficients
/// are caller data; shared bounds use the lower interval.
///
/// # Errors
///
/// Construction rejects invalid bounds and nonfinite coefficients; evaluation
/// rejects nonpositive, nonfinite, or out-of-range temperatures.
///
/// # Example
///
/// ```
/// use ricemath_combustion::{nasa9::Nasa9, Thermo};
/// let a = [0.0, 0.0, 2.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let sp = Nasa9::new(&[200.0_f64, 6000.0], &[a]).unwrap();
/// assert_eq!(sp.cp_r(1000.0).unwrap(), 2.5);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nasa9<T> {
    count: usize,
    bounds: [T; 4],
    coefficients: [[T; 9]; 3],
}

impl<T: Float> Nasa9<T> {
    /// Constructs one species from temperature bounds in K and rows
    /// `[a1, a2, a3, a4, a5, a6, a7, b1, b2]` for the module formulas.
    ///
    /// # Usage
    /// For 9-term data; use [`crate::Nasa7::new`] for two-interval 7-term data.
    /// One to three rows, and one more bound than rows. Bounds in K: finite, first > 0, strictly rising.
    /// All coefficients finite. A shared bound takes the lower interval; continuity is not checked.
    /// Common mistakes: giving `[low, high]` per interval instead of one shared list of bounds;
    /// putting `b1`, `b2` anywhere but last.
    ///
    /// # Errors
    /// [`Error::InvalidInput`] with `"t"` for an invalid interval count, bound
    /// count, nonfinite bound, nonpositive first bound, or nonrising bounds
    /// (checked in that order); then `"a"` for a nonfinite coefficient.
    ///
    /// # Examples
    /// ```
    /// use ricemath_combustion::Nasa9;
    /// use ricemath_combustion::Thermo;
    /// let a = [0.0, 0.0, 2.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    /// let sp = Nasa9::new(&[200.0_f64, 6000.0], &[a]).unwrap();
    /// assert_eq!(sp.h_rt(1000.0).unwrap(), 2.5);
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/nasa9.md#nasa9new`.
    /// - Status: complete.
    ///
    /// # See also
    /// - [`crate::Nasa7::new`]: the 7-term form.
    /// - [`crate::Thermo`]: the functions of the species made here.
    /// - [`crate::System::new`]: groups species for an equilibrium solve.
    pub fn new(bounds: &[T], coefficients: &[[T; 9]]) -> Result<Self, Error> {
        let count = coefficients.len();
        if !(1..=3).contains(&count) {
            return Err(invalid("t", "must have 1 to 3 intervals"));
        }
        if bounds.len() != count + 1 {
            return Err(invalid("t", "must have one more bound than intervals"));
        }
        if !bounds.iter().all(|v| v.is_finite()) {
            return Err(invalid("t", "each bound must be finite"));
        }
        if !bounds.first().is_some_and(|&v| v > T::ZERO) {
            return Err(invalid("t", "first bound must be greater than 0"));
        }
        if !bounds.iter().zip(bounds.iter().skip(1)).all(|(a, b)| a < b) {
            return Err(invalid("t", "bounds must rise strictly"));
        }
        if !coefficients.iter().flatten().all(|v| v.is_finite()) {
            return Err(invalid("a", "each coefficient must be finite"));
        }
        let mut result = Self {
            count,
            bounds: [T::ZERO; 4],
            coefficients: [[T::ZERO; 9]; 3],
        };
        for (target, &value) in result.bounds.iter_mut().zip(bounds) {
            *target = value;
        }
        for (target, &value) in result.coefficients.iter_mut().zip(coefficients) {
            *target = value;
        }
        Ok(result)
    }

    /// Checks the temperature and selects the first interval ending at or above it.
    fn coefficients(&self, t: T) -> Result<&[T; 9], Error> {
        check_temperature("t", t, self.t_range())?;
        self.bounds
            .iter()
            .skip(1)
            .zip(self.coefficients.iter())
            .take(self.count)
            .find_map(|(&upper, a)| (t <= upper).then_some(a))
            .ok_or(Error::OutOfRange { name: "t" })
    }
}

impl<T: Float> Thermo<T> for Nasa9<T> {
    fn t_range(&self) -> (T, T) {
        let [low, _, _, _] = self.bounds;
        (low, self.bounds.get(self.count).copied().unwrap_or(low))
    }

    fn cp_r(&self, t: T) -> Result<T, Error> {
        let [a1, a2, a3, a4, a5, a6, a7, _, _] = *self.coefficients(t)?;
        Ok(a1 / (t * t) + a2 / t + a3 + t * (a4 + t * (a5 + t * (a6 + t * a7))))
    }

    fn h_rt(&self, t: T) -> Result<T, Error> {
        let [a1, a2, a3, a4, a5, a6, a7, b1, _] = *self.coefficients(t)?;
        let c = |k: f64| T::from_f64(k);
        Ok(-a1 / (t * t)
            + a2 * t.ln() / t
            + a3
            + t * (a4 / c(2.0) + t * (a5 / c(3.0) + t * (a6 / c(4.0) + t * a7 / c(5.0))))
            + b1 / t)
    }

    fn s_r(&self, t: T) -> Result<T, Error> {
        let [a1, a2, a3, a4, a5, a6, a7, _, b2] = *self.coefficients(t)?;
        let c = |k: f64| T::from_f64(k);
        Ok(-a1 / (c(2.0) * (t * t)) - a2 / t
            + a3 * t.ln()
            + t * (a4 + t * (a5 / c(2.0) + t * (a6 / c(3.0) + t * a7 / c(4.0))))
            + b2)
    }

    fn g_rt(&self, t: T) -> Result<T, Error> {
        let [a1, a2, a3, a4, a5, a6, a7, b1, b2] = *self.coefficients(t)?;
        let c = |k: f64| T::from_f64(k);
        Ok(
            -a1 / (c(2.0) * (t * t)) + a2 * (T::ONE + t.ln()) / t + a3 * (T::ONE - t.ln())
                - t * (a4 / c(2.0) + t * (a5 / c(6.0) + t * (a6 / c(12.0) + t * a7 / c(20.0))))
                + b1 / t
                - b2,
        )
    }
}
