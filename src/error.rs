//! The error type of every function, and the shared input checks.
//!
//! Design point D3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, outside its domain, or a slice of the wrong
    /// length.
    InvalidInput {
        /// The name of the argument (for example `"t"`, `"n"`, `"b"`, `"work"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// A temperature is outside the temperature range of the data of a species (the data
    /// are not extrapolated).
    OutOfRange {
        /// The name of the argument (for example `"t"`, `"t_c"`).
        name: &'static str,
    },
    /// The inputs are valid, but the problem has no solution in the range of the data (for
    /// example an enthalpy above the enthalpy of the mixture at the highest temperature).
    NoSolution {
        /// Why.
        reason: &'static str,
    },
    /// An iteration did not meet its tolerance in its iteration limit.
    NoConvergence {
        /// The iterations made.
        iterations: u32,
    },
    /// A linear system is singular (a pivot is 0), for example an element that is in no
    /// species.
    Singular,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::OutOfRange { name } => {
                write!(
                    f,
                    "{name} is outside the temperature range of the species data"
                )
            }
            Self::NoSolution { reason } => write!(f, "no solution: {reason}"),
            Self::NoConvergence { iterations } => {
                write!(f, "no convergence after {iterations} iterations")
            }
            Self::Singular => write!(f, "the linear system is singular"),
        }
    }
}

impl core::error::Error for Error {}

/// The `InvalidInput` error.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Checks that `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks the moles of a mixture: the same length as the species, each finite and at least
/// 0, and a sum greater than 0. Returns the sum.
pub(crate) fn check_moles<T: Float>(
    name: &'static str,
    species: usize,
    n: &[T],
) -> Result<T, Error> {
    if n.len() != species {
        return Err(invalid(name, "must have one value for each species"));
    }
    let mut total = T::ZERO;
    for &v in n {
        if !(v.is_finite() && v >= T::ZERO) {
            return Err(invalid(name, "each value must be finite and at least 0"));
        }
        total = total + v;
    }
    if total > T::ZERO && total.is_finite() {
        Ok(total)
    } else {
        Err(invalid(name, "the sum must be finite and greater than 0"))
    }
}

/// Returns `v` when it is finite; else the error `InvalidInput` with the name `result`.
pub(crate) fn finite_result<T: Float>(v: T) -> Result<T, Error> {
    check_finite("result", v).map(|()| v)
}

#[cfg(test)]
mod tests {
    use super::{Error, check_finite, check_moles, check_positive};

    #[test]
    fn checks() {
        assert_eq!(check_positive("t", 1e-300_f64), Ok(()));
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                check_positive("t", bad),
                Err(Error::InvalidInput { name: "t", .. })
            ));
        }
        assert_eq!(check_finite("h_r", -3.0_f32), Ok(()));
        assert!(check_finite("h_r", f32::NAN).is_err());
        assert_eq!(check_moles("n", 3, &[0.0, 1.0, 0.5_f64]), Ok(1.5));
        assert!(check_moles("n", 2, &[1.0_f64]).is_err());
        assert!(check_moles("n", 2, &[1.0, -0.5_f32]).is_err());
        assert!(check_moles("n", 2, &[0.0, 0.0_f64]).is_err());
        assert!(check_moles("n", 2, &[f64::MAX, f64::MAX]).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "t",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input t: x");
        assert_eq!(
            Error::OutOfRange { name: "t" }.to_string(),
            "t is outside the temperature range of the species data"
        );
        assert_eq!(
            Error::NoSolution { reason: "r" }.to_string(),
            "no solution: r"
        );
        assert_eq!(
            Error::NoConvergence { iterations: 3 }.to_string(),
            "no convergence after 3 iterations"
        );
        assert_eq!(Error::Singular.to_string(), "the linear system is singular");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
