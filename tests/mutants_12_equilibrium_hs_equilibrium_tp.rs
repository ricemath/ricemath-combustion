//! Boundary checks near the 22 mutants that the tests did not catch in `float.rs`, `solver.rs`,
//! `reaction.rs` and `rocket_frozen.rs`. All 22 are equivalent (see
//! `docs/mutants/12-equilibrium-hs-equilibrium-tp.md`); these tests pin the real behaviour at
//! the places of the mutants, with values that follow from exact arithmetic.
use ricemath_combustion::Float;

fn convert(v: f64) -> u32 {
    <f32 as Float>::from_f64(v).to_bits()
}

#[test]
fn f32_conversion_at_the_smallest_normal_exponent_is_exact() {
    // 2^-126 is the smallest binary32 normal: biased binary64 exponent 897, fraction 0.
    assert_eq!(convert(f64::from_bits(897_u64 << 52)), 0x0080_0000);
    // One binary64 exponent below is the largest-subnormal side: 2^-127 is 0x0040_0000.
    assert_eq!(convert(f64::from_bits(896_u64 << 52)), 0x0040_0000);
    assert_eq!(convert(-f64::from_bits(897_u64 << 52)), 0x8080_0000);
}

#[test]
fn f32_conversion_keeps_nan_and_infinity_encodings() {
    assert_eq!(convert(f64::INFINITY), 0x7f80_0000);
    assert_eq!(convert(f64::NEG_INFINITY), 0xff80_0000);
    // Signalling NaN with the lowest payload bit set becomes a quiet NaN with payload 0.
    assert_eq!(convert(f64::from_bits(0x7ff0_0000_0000_0001)), 0x7fc0_0000);
}

#[test]
fn f32_conversion_ties_go_to_even() {
    // 1 + 2^-24 is the midpoint between 1.0 and the next binary32 value: rounds to 1.0.
    assert_eq!(convert(1.0 + 2.0_f64.powi(-24)), 0x3f80_0000);
    // 1 + 3 * 2^-24 is the midpoint above 1 + 2^-23 (odd): rounds up to 1 + 2^-22.
    assert_eq!(convert(1.0 + 3.0 * 2.0_f64.powi(-24)), 0x3f80_0002);
}
