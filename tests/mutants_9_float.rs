//! Boundary checks of `<f32 as Float>::from_f64`, for mutation coverage.
//!
//! The four mutants that the tests did not catch are equivalent (see `docs/mutants/9-float.md`).
//! These tests pin the inputs at the places of those mutants: the binary64 exponent 897 (the
//! smallest binary32 normal exponent), NaN payloads with every bit set, and negative values at
//! the overflow edge. The expected bits follow from exact binary arithmetic with round to
//! nearest, ties to even.
use ricemath_combustion::Float;

fn convert(v: f64) -> u32 {
    <f32 as Float>::from_f64(v).to_bits()
}

/// Given values with the binary64 exponent 896, 897 and 898 (`2^-127`, `2^-126`, `2^-125`
/// times `1 + step / 2^52`), when they are converted in both signs, then the bits are the
/// rounded binary32 encodings.
#[test]
fn exponent_at_the_normal_boundary_rounds_to_nearest_even() {
    let steps = [
        0_u64,
        1,
        0x1000_0000,
        0x2000_0000,
        0x3000_0000,
        0x000f_ffff_ffff_ffff,
    ];
    // At 2^-127 the binary32 value is a subnormal with 2^22 + step / 2^30 units (half at 2^29);
    // above it the unit is step / 2^29 (half at 2^28).
    let cases: [(f64, [u32; 6]); 3] = [
        (
            0.5,
            [
                0x0040_0000,
                0x0040_0000,
                0x0040_0000,
                0x0040_0000,
                0x0040_0001,
                0x0080_0000,
            ],
        ),
        (
            1.0,
            [
                0x0080_0000,
                0x0080_0000,
                0x0080_0000,
                0x0080_0001,
                0x0080_0002,
                0x0100_0000,
            ],
        ),
        (
            2.0,
            [
                0x0100_0000,
                0x0100_0000,
                0x0100_0000,
                0x0100_0001,
                0x0100_0002,
                0x0180_0000,
            ],
        ),
    ];
    let min_normal = f64::from(f32::MIN_POSITIVE);
    for (scale, expected) in cases {
        let base = min_normal * scale;
        for (step, want) in steps.into_iter().zip(expected) {
            let v = f64::from_bits(base.to_bits() + step);
            assert_eq!(convert(v), want, "value {v:e}");
            assert_eq!(convert(-v), want | 0x8000_0000, "value {:e}", -v);
        }
    }
}

/// Given NaNs with every payload bit set and infinities of both signs, when they are converted,
/// then the result has the sign, all exponent bits and the high payload bits.
#[test]
fn full_payload_nan_and_infinities_keep_their_bits() {
    assert_eq!(convert(f64::from_bits(0x7fff_ffff_ffff_ffff)), 0x7fff_ffff);
    assert_eq!(convert(f64::from_bits(0xffff_ffff_ffff_ffff)), 0xffff_ffff);
    assert_eq!(convert(f64::from_bits(0x7ff7_ffff_ffff_ffff)), 0x7fff_ffff);
    assert_eq!(convert(f64::INFINITY), 0x7f80_0000);
    assert_eq!(convert(f64::NEG_INFINITY), 0xff80_0000);
}

/// Given negative values at the largest binary32 exponent, when they are converted, then the
/// result is the negative maximum below the halfway point and the negative infinity at it
/// (the maximum has an odd significand, so the tie goes up).
#[test]
fn negative_values_at_the_overflow_edge_keep_the_sign() {
    let top = f64::from(f32::MAX);
    assert_eq!(convert(-top), 0xff7f_ffff);
    assert_eq!(
        convert(-f64::from_bits(top.to_bits() + 0x0fff_ffff)),
        0xff7f_ffff
    );
    assert_eq!(
        convert(-f64::from_bits(top.to_bits() + 0x1000_0000)),
        0xff80_0000
    );
}
