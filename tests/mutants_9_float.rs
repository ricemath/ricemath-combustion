//! Boundary checks of `<f32 as Float>::from_f64`, for mutation coverage.
//!
//! The four mutants that the tests did not catch are equivalent (see `docs/mutants/9-float.md`).
//! These tests pin the inputs at the places of those mutants: the binary64 exponent 897 (the
//! smallest binary32 normal exponent), NaN payloads with every bit set, and negative values at
//! the overflow edge. The expected bits come from the `as` cast of the standard library, which
//! rounds to nearest, ties to even.
use ricemath_combustion::float::Float;

fn convert(v: f64) -> u32 {
    <f32 as Float>::from_f64(v).to_bits()
}

/// Given values with the binary64 exponent 896, 897 and 898, when they are converted, then the
/// bits are those of the narrowing cast.
#[test]
fn exponent_at_the_normal_boundary_matches_the_cast() {
    let min_normal = f64::from(f32::MIN_POSITIVE);
    for scale in [0.5_f64, 1.0, 2.0] {
        let base = min_normal * scale;
        for step in [0_u64, 1, 0x1000_0000, 0x2000_0000, 0x3000_0000, 0x000f_ffff_ffff_ffff] {
            let v = f64::from_bits(base.to_bits() + step);
            #[expect(clippy::cast_possible_truncation, reason = "the cast is the reference")]
            let cast = v as f32;
            assert_eq!(convert(v), cast.to_bits(), "value {v:e}");
            assert_eq!(convert(-v), (-cast).to_bits(), "value {:e}", -v);
        }
    }
    assert_eq!(convert(min_normal), 0x0080_0000);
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
/// result is the negative maximum or the negative infinity, as the cast gives.
#[test]
fn negative_values_at_the_overflow_edge_keep_the_sign() {
    let top = f64::from(f32::MAX);
    for v in [top, f64::from_bits(top.to_bits() + 0x0fff_ffff), f64::from_bits(top.to_bits() + 0x1000_0000)] {
        #[expect(clippy::cast_possible_truncation, reason = "the cast is the reference")]
        let cast = (-v) as f32;
        assert_eq!(convert(-v), cast.to_bits(), "value {:e}", -v);
    }
    assert_eq!(convert(-top), 0xff7f_ffff);
    assert_eq!(convert(f64::from_bits(0xc7ef_ffff_f000_0000)), 0xff80_0000);
}
