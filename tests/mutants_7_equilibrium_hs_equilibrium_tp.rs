//! Boundary checks of the binary64 to binary32 conversion, for mutation coverage.
//!
//! The reference is the correctly rounded `f32` parse of the exact decimal expansion of the
//! binary64 value (round to nearest, ties to even).
use ricemath_combustion::Float;

/// Binary64 values with the biased exponent `e` and the fraction `f`.
fn f64_of(e: u64, f: u64) -> f64 {
    f64::from_bits((e << 52) | f)
}

/// The nearest binary32 value: a binary64 value has at most 767 significant decimal digits, so
/// 1100 digits print it exactly.
fn reference(v: f64) -> f32 {
    format!("{v:.1100e}").parse().unwrap()
}

#[test]
fn conversion_matches_the_exact_rounding_at_the_subnormal_and_normal_edges() {
    // Exponents at and next to the two limits of the subnormal path (873 and 897), with no
    // fraction, a half-way fraction, a fraction just above and the largest fraction.
    let fractions = [
        0,
        1,
        1 << 51,
        (1 << 51) + 1,
        (1 << 52) - 1,
        1 << 28,
        3 << 28,
    ];
    for e in [871, 872, 873, 874, 895, 896, 897, 898, 1149, 1150, 1151] {
        for f in fractions {
            for sign in [0_u64, 1 << 63] {
                let v = f64::from_bits(f64_of(e, f).to_bits() | sign);
                let got: f32 = Float::from_f64(v);
                assert_eq!(
                    got.to_bits(),
                    reference(v).to_bits(),
                    "exponent {e} fraction {f}"
                );
            }
        }
    }
}

#[test]
fn conversion_keeps_the_sign_of_nan_and_infinity() {
    for f in [0, 1, 1 << 29, 1 << 51, (1 << 52) - 1] {
        for sign in [0_u64, 1 << 63] {
            let v = f64::from_bits(f64_of(0x7ff, f).to_bits() | sign);
            let got: f32 = Float::from_f64(v);
            assert_eq!(got.is_nan(), v.is_nan());
            assert_eq!(got.is_sign_negative(), v.is_sign_negative());
            if v.is_infinite() {
                assert_eq!(got.to_bits(), reference(v).to_bits());
            }
        }
    }
}
