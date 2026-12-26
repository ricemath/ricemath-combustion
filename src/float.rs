//! The float trait of the crate: the operations that the functions need, for `f32` and `f64`.
//!
//! Design point D1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
    + num_core::measured::MeasuredFloat
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// The real cube root (libm).
    #[must_use]
    fn cbrt(self) -> Self;
    /// `self` raised to the power `p` (libm `pow`).
    #[must_use]
    fn powf(self, p: Self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `exp(self) - 1`, exact also for small `self` (libm).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

impl Float for f32 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const TWO: Self = 2.0;
    const HALF: Self = 0.5;
    const NAN: Self = Self::NAN;
    const EPSILON: Self = Self::EPSILON;
    const MAX: Self = Self::MAX;
    const MIN_POSITIVE: Self = Self::MIN_POSITIVE;
    const MANTISSA_DIGITS: u32 = Self::MANTISSA_DIGITS;

    #[inline]
    fn from_f64(v: f64) -> Self {
        // Convert the IEEE 754 encoding with round-to-nearest, ties-to-even.
        // Work in u64 until the result is a binary32 encoding, then extract its bytes.
        let bits = v.to_bits();
        let sign = (bits >> 32) & 0x8000_0000;
        let exponent = (bits >> 52) & 0x7ff;
        let fraction = bits & 0x000f_ffff_ffff_ffff;
        let magnitude = if exponent == 0x7ff {
            // Retain the high payload bits and quiet NaNs, as in a narrowing cast.
            0x7f80_0000
                | if fraction == 0 {
                    0
                } else {
                    (fraction >> 29) | 0x0040_0000
                }
        } else if exponent > 1150 {
            0x7f80_0000
        } else if exponent < 873 {
            0
        } else {
            // Binary64 exponents 897..=1150 yield normal binary32 values.
            // Smaller exponents need extra shifts to yield binary32 subnormals.
            let (shift, base) = if exponent < 897 {
                (926 - exponent, 0)
            } else {
                (29, (exponent - 897) << 23)
            };
            let significand = fraction | (1 << 52);
            let retained = significand >> shift;
            let remainder = significand & ((1 << shift) - 1);
            let halfway = 1 << (shift - 1);
            let round_up = remainder > halfway || (remainder == halfway && retained & 1 != 0);
            base + retained + u64::from(round_up)
        };
        let [a, b, c, d, _, _, _, _] = (sign | magnitude).to_le_bytes();
        Self::from_bits(u32::from_le_bytes([a, b, c, d]))
    }
    #[inline]
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
    #[inline]
    fn abs(self) -> Self {
        libm::fabsf(self)
    }
    #[inline]
    fn sqrt(self) -> Self {
        libm::sqrtf(self)
    }
    #[inline]
    fn cbrt(self) -> Self {
        libm::cbrtf(self)
    }
    #[inline]
    fn powf(self, p: Self) -> Self {
        libm::powf(self, p)
    }
    #[inline]
    fn exp(self) -> Self {
        libm::expf(self)
    }
    #[inline]
    fn exp_m1(self) -> Self {
        libm::expm1f(self)
    }
    #[inline]
    fn ln(self) -> Self {
        libm::logf(self)
    }
    #[inline]
    fn ln_1p(self) -> Self {
        libm::log1pf(self)
    }
    #[inline]
    fn is_nan(self) -> bool {
        Self::is_nan(self)
    }
    #[inline]
    fn is_finite(self) -> bool {
        Self::is_finite(self)
    }
}

impl Float for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const TWO: Self = 2.0;
    const HALF: Self = 0.5;
    const NAN: Self = Self::NAN;
    const EPSILON: Self = Self::EPSILON;
    const MAX: Self = Self::MAX;
    const MIN_POSITIVE: Self = Self::MIN_POSITIVE;
    const MANTISSA_DIGITS: u32 = Self::MANTISSA_DIGITS;

    #[inline]
    fn from_f64(v: f64) -> Self {
        v
    }
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }
    #[inline]
    fn abs(self) -> Self {
        libm::fabs(self)
    }
    #[inline]
    fn sqrt(self) -> Self {
        libm::sqrt(self)
    }
    #[inline]
    fn cbrt(self) -> Self {
        libm::cbrt(self)
    }
    #[inline]
    fn powf(self, p: Self) -> Self {
        libm::pow(self, p)
    }
    #[inline]
    fn exp(self) -> Self {
        libm::exp(self)
    }
    #[inline]
    fn exp_m1(self) -> Self {
        libm::expm1(self)
    }
    #[inline]
    fn ln(self) -> Self {
        libm::log(self)
    }
    #[inline]
    fn ln_1p(self) -> Self {
        libm::log1p(self)
    }
    #[inline]
    fn is_nan(self) -> bool {
        Self::is_nan(self)
    }
    #[inline]
    fn is_finite(self) -> bool {
        Self::is_finite(self)
    }
}

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::sqrt(9.0_f32), 3.0);
        assert_eq!(Float::cbrt(27.0_f64), 3.0);
        assert_eq!(Float::cbrt(-8.0_f32), -2.0);
        assert_eq!(Float::powf(2.0_f64, 10.0), 1024.0);
        assert_eq!(Float::powf(4.0_f32, 0.5), 2.0);
        assert_eq!(Float::ln(1.0_f64), 0.0);
        assert_eq!(Float::exp(0.0_f32), 1.0);
        assert_eq!(Float::exp_m1(0.0_f64), 0.0);
        assert_eq!(Float::ln_1p(0.0_f32), 0.0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32), 2.5);
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        // Given rounding boundaries and special values, conversion retains the cast bits.
        let half_subnormal = f64::from(f32::from_bits(1)) / 2.0;
        let overflow = f64::from(f32::MAX) + f64::from(f32::from_bits(0x7300_0000));
        for (value, expected) in [
            (0.0, 0),
            (half_subnormal, 0),
            (f64::from_bits(half_subnormal.to_bits() + 1), 1),
            (3.0 * half_subnormal, 2),
            (f64::from(f32::MIN_POSITIVE) - half_subnormal, 0x0080_0000),
            (1.0 + f64::from(f32::EPSILON) / 2.0, 0x3f80_0000),
            (1.0 + 1.5 * f64::from(f32::EPSILON), 0x3f80_0002),
            (f64::from(f32::MAX), f32::MAX.to_bits()),
            (f64::from_bits(overflow.to_bits() - 1), f32::MAX.to_bits()),
            (overflow, f32::INFINITY.to_bits()),
            (f64::MAX, f32::INFINITY.to_bits()),
            (f64::INFINITY, f32::INFINITY.to_bits()),
            (f64::from_bits(0x7ff0_0000_0000_0001), 0x7fc0_0000),
            (f64::from_bits(0x7ff8_2468_a000_0000), 0x7fc1_2345),
        ] {
            assert_eq!(<f32 as Float>::from_f64(value).to_bits(), expected);
            assert_eq!(
                <f32 as Float>::from_f64(-value).to_bits(),
                expected | 0x8000_0000
            );
        }
        assert_eq!(<f64 as Float>::from_f64(0.1), 0.1_f64);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(<f64 as Float>::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert!(Float::is_finite(1.0_f64));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(
            (<f64 as Float>::TWO * <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(
            (<f32 as Float>::ONE - <f32 as Float>::ZERO).to_bits(),
            1.0_f32.to_bits()
        );
        assert_eq!(<f32 as Float>::MAX.to_bits(), f32::MAX.to_bits());
        assert_eq!(<f64 as Float>::EPSILON.to_bits(), f64::EPSILON.to_bits());
        assert_eq!(
            <f64 as Float>::MIN_POSITIVE.to_bits(),
            f64::MIN_POSITIVE.to_bits()
        );
    }
}
