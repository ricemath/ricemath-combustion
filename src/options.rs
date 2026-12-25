//! The options of the iterative functions (the equilibrium and the rocket expansions).
//!
//! Design point D5 (`PLAN.md`).

use crate::error::{Error, invalid};
use crate::float::Float;

/// The tolerance and the iteration limit of an iterative function.
///
/// The equilibrium iteration stops when the full step (factor 1) is taken and its size (the
/// largest of `|d ln n|` and of `n_j |d ln n_j| / n` over the species) is at most `tol`. The
/// default `tol` is the square root of the machine epsilon: Newton's method converges
/// quadratically, so the error after that step is near the rounding level.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Options<T> {
    /// The step tolerance; finite, greater than 0 and less than 1.
    pub tol: T,
    /// The iteration limit of one equilibrium solve; at least 1 (default 200).
    pub max_iter: u32,
}

impl<T: Float> Default for Options<T> {
    fn default() -> Self {
        Self {
            tol: T::EPSILON.sqrt(),
            max_iter: 200,
        }
    }
}

impl<T: Float> Options<T> {
    /// Checks the options.
    ///
    /// # Usage
    /// Call it to test your `tol` and `max_iter` early; [`crate::equilibrium_tp()`] also calls it.
    /// `tol`: dimensionless step size, finite, `0 < tol < 1`. `max_iter`: at least 1 (default 200).
    /// The default `tol` is the square root of the machine epsilon of the float type.
    /// Common mistake: an `f64`-sized `tol` for `f32`, which may never be met.
    ///
    /// # Errors
    /// [`Error::InvalidInput`] with the name `"tol"` (not finite, not in `(0, 1)`) or
    /// `"max_iter"` (0).
    ///
    /// # Examples
    /// ```
    /// use ricemath_combustion::Options;
    /// let mut options = Options::<f64>::default();
    /// assert!(options.validate().is_ok());
    /// options.max_iter = 0;
    /// assert!(options.validate().is_err());
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/options.md#optionsvalidate`.
    /// - Status: complete.
    ///
    /// # See also
    /// - [`crate::equilibrium_tp()`]: takes these options.
    /// - [`crate::equilibrium_hp`]: the fixed-enthalpy solve.
    /// - [`crate::rocket_shifting()`]: the shifting-equilibrium rocket.
    pub fn validate(&self) -> Result<(), Error> {
        if !(self.tol.is_finite() && self.tol > T::ZERO && self.tol < T::ONE) {
            return Err(invalid(
                "tol",
                "must be finite, greater than 0 and less than 1",
            ));
        }
        if self.max_iter == 0 {
            return Err(invalid("max_iter", "must be at least 1"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Options;
    use crate::error::Error;

    #[test]
    fn defaults_and_checks() {
        let o = Options::<f64>::default();
        assert_eq!(o.tol.to_bits(), f64::EPSILON.sqrt().to_bits());
        assert_eq!(o.max_iter, 200);
        assert_eq!(o.validate(), Ok(()));
        let bad = Options::<f32> {
            tol: 1.0,
            ..Options::default()
        };
        assert!(matches!(
            bad.validate(),
            Err(Error::InvalidInput { name: "tol", .. })
        ));
        let bad = Options::<f32> {
            max_iter: 0,
            ..Options::default()
        };
        assert!(matches!(
            bad.validate(),
            Err(Error::InvalidInput {
                name: "max_iter",
                ..
            })
        ));
    }
}
