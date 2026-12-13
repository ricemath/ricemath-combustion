//! Boundary checks near the 22 mutants that the tests did not catch in `equilibrium_hs.rs`,
//! `equilibrium_tp.rs`, `float.rs`, `reaction.rs`, `solver.rs` and `rocket_frozen.rs`. Each one
//! is equivalent (see `docs/mutants/14-equilibrium-hs-equilibrium-tp.md`); these tests pin the
//! real behaviour at the places of the mutants. The reference is the native `as f32` cast.
use ricemath_combustion::Float;

#[expect(
    clippy::cast_possible_truncation,
    reason = "the native cast is the reference"
)]
fn native(v: f64) -> u32 {
    (v as f32).to_bits()
}

fn native(v: f64) -> u32 {
    // The exact decimal expansion parses to the correctly rounded binary32 value.
    format!("{v:.800e}").parse::<f32>().unwrap().to_bits()
}

fn convert(v: f64) -> u32 {
    <f32 as Float>::from_f64(v).to_bits()
}

#[test]
fn f32_conversion_matches_the_native_cast_across_the_exponent_range() {
    // Binary64 exponents from below the subnormal limit to above the overflow limit,
    // with fractions that hit and miss rounding ties, for both signs.
    for exponent in 870_u64..=1155 {
        for fraction in [
            0_u64,
            1,
            0x0000_0000_1fff_ffff,
            0x0000_0000_2000_0000,
            0x0000_0000_2000_0001,
            0x0000_0001_0000_0000,
            0x0008_0000_0000_0000,
            0x000f_ffff_ffff_ffff,
        ] {
            for sign in [0_u64, 1 << 63] {
                let v = f64::from_bits(sign | (exponent << 52) | fraction);
                assert_eq!(convert(v), native(v), "bits {:#x}", v.to_bits());
            }
        }
    }
}

#[test]
fn f32_conversion_keeps_nan_payload_and_sign() {
    for payload in [
        1_u64,
        1 << 28,
        1 << 29,
        0x0007_ffff_ffff_ffff,
        0x000f_ffff_ffff_ffff,
    ] {
        for sign in [0_u32, 1] {
            let v = f64::from_bits((u64::from(sign) << 63) | (0x7ff << 52) | payload);
            let bits = convert(v);
            assert_eq!(bits >> 31, sign);
            assert_eq!((bits >> 23) & 0xff, 0xff);
            assert_ne!(bits & 0x0040_0000, 0, "quiet bit");
            let high = u32::try_from(payload >> 29).unwrap();
            assert_eq!(bits & 0x003f_ffff, high & 0x003f_ffff);
        }
    }
}

#[test]
fn f32_conversion_at_the_subnormal_boundary_is_exact() {
    assert_eq!(convert(f64::from_bits(897_u64 << 52)), 0x0080_0000);
    assert_eq!(convert(f64::from_bits(896_u64 << 52)), 0x0040_0000);
    assert_eq!(convert(-f64::from_bits(897_u64 << 52)), 0x8080_0000);
}
