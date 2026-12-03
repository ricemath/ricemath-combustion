//! The private bracketing root solver of the crate (the Illinois form of regula falsi).
//!
//! Design point D9 (`PLAN.md`). Crate-internal: the temperature inversions of `mixture`
//! call it, and the rows call it for their temperature and Mach-number searches.
//!
//! The method:
//!
//! ```text
//! fa = f(a); fb = f(b); fa = 0: return a; fb = 0: return b
//! fa and fb of the same sign: NoSolution
//! repeat (at most MAX_ITER times):
//!     c = (a fb - b fa) / (fb - fa); c not strictly between a and b: c = a + (b - a) / 2
//!     fc = f(c); fc = 0: return c
//!     fc has the sign of fb: b = c, fb = fc; when b was also replaced last time: fa = fa / 2
//!     else:                  a = c, fa = fc; when a was also replaced last time: fb = fb / 2
//!     |b - a| <= 4 eps max(|a|, |b|): return the end with the smaller |f|
//! NoConvergence
//! ```

use crate::error::Error;
use crate::float::Float;

/// The iteration limit of [`root`].
pub(crate) const MAX_ITER: u32 = 200;

/// The side that the last step replaced.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    None,
    A,
    B,
}

/// The sign class of a value: -1, 0 or 1 (NaN is 0 here; the callers give finite values).
fn sign<T: Float>(v: T) -> i8 {
    if v > T::ZERO {
        1
    } else if v < T::ZERO {
        -1
    } else {
        0
    }
}

/// Finds a root of `f` between `a` and `b` (either order), where `f(a)` and `f(b)` have
/// opposite signs. An error of `f` ends the search with that error.
pub(crate) fn root<T: Float, F: FnMut(T) -> Result<T, Error>>(
    mut f: F,
    a: T,
    b: T,
) -> Result<T, Error> {
    let (mut a, mut b) = (a, b);
    let (mut fa, mut fb) = (f(a)?, f(b)?);
    if sign(fa) == 0 {
        return Ok(a);
    }
    if sign(fb) == 0 {
        return Ok(b);
    }
    if sign(fa) == sign(fb) || !fa.is_finite() || !fb.is_finite() {
        return Err(Error::NoSolution {
            reason: "the target is outside the range of the search",
        });
    }
    let mut last = Side::None;
    let four_eps = T::from_f64(4.0) * T::EPSILON;
    for _ in 0..MAX_ITER {
        let (lo, hi) = if a < b { (a, b) } else { (b, a) };
        let mut c = (a * fb - b * fa) / (fb - fa);
        if !(c > lo && c < hi) {
            c = a + (b - a) * T::HALF;
        }
        let fc = f(c)?;
        if sign(fc) == 0 {
            return Ok(c);
        }
        if sign(fc) == sign(fb) {
            b = c;
            fb = fc;
            if last == Side::B {
                fa = fa * T::HALF;
            }
            last = Side::B;
        } else {
            a = c;
            fa = fc;
            if last == Side::A {
                fb = fb * T::HALF;
            }
            last = Side::A;
        }
        let size = if a.abs() > b.abs() { a.abs() } else { b.abs() };
        if (b - a).abs() <= four_eps * size {
            return Ok(if fa.abs() < fb.abs() { a } else { b });
        }
    }
    Err(Error::NoConvergence {
        iterations: MAX_ITER,
    })
}

#[cfg(test)]
mod tests {
    use super::root;
    use crate::error::Error;

    #[test]
    fn finds_roots_and_reports_no_bracket() {
        let r = root(|x: f64| Ok(x * x - 2.0), 0.0, 2.0).unwrap();
        assert!((r - core::f64::consts::SQRT_2).abs() <= 4.0 * f64::EPSILON * 2.0);
        let r = root(|x: f32| Ok(x * x * x - 8.0), 3.0, 1.0).unwrap();
        assert!((r - 2.0).abs() <= 1e-6);
        assert_eq!(root(|x: f64| Ok(x - 1.0), 1.0, 3.0), Ok(1.0));
        assert!(matches!(
            root(|x: f64| Ok(x * x + 1.0), -1.0, 2.0),
            Err(Error::NoSolution { .. })
        ));
        assert_eq!(
            root(|_: f64| Err(Error::Singular), 0.0, 1.0),
            Err(Error::Singular)
        );
    }
    #[test]
    fn nonfinite_endpoint_is_rejected_before_iteration() {
        for (bad, other) in [(f64::INFINITY, -1.0), (f64::NEG_INFINITY, 1.0)] {
            let mut calls = 0;
            let r = root(
                |x: f64| {
                    calls += 1;
                    Ok(if x == 0.0 { bad } else { other })
                },
                0.0,
                1.0,
            );
            assert!(matches!(r, Err(Error::NoSolution { .. })));
            assert_eq!(calls, 2);
        }
    }

    #[test]
    fn bracket_width_uses_larger_endpoint_magnitude() {
        // After one midpoint update the width is exactly 4 eps times 2.
        let eps = f64::EPSILON;
        for (a, b, cut, expected) in [
            (2.0 - 16.0 * eps, 2.0, 2.0 - 4.0 * eps, 2.0),
            (-2.0, -2.0 + 16.0 * eps, -2.0 + 4.0 * eps, -2.0 + 8.0 * eps),
        ] {
            let mut calls = 0;
            let r = root(
                |x: f64| {
                    calls += 1;
                    Ok(if x < cut { -1.0 } else { 1.0 })
                },
                a,
                b,
            )
            .unwrap();
            assert_eq!(r, expected);
            assert_eq!(calls, 3);
        }
    }

    #[test]
    fn secant_root_is_used_in_either_bracket_order() {
        for (a, b) in [(0.0_f64, 1.0), (1.0, 0.0)] {
            let mut calls = 0;
            assert_eq!(
                root(
                    |x| {
                        calls += 1;
                        Ok(x - 0.25)
                    },
                    a,
                    b
                ),
                Ok(0.25)
            );
            assert_eq!(calls, 3);
        }
    }
}
