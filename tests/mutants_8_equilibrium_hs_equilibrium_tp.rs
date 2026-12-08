//! Boundary checks of the mass-action product of `reaction::rate_of_progress`, for mutation
//! coverage.
//!
//! A zero stoichiometric coefficient (`+0.0` or `-0.0`) must leave the rate of progress equal to
//! the rate with that species left out, also when its concentration is zero, because `c^0` is
//! exactly one for every finite `c`.
use ricemath_combustion::reaction::rate_of_progress;

/// Given a species with a zero coefficient of either sign, when the rate of progress runs, then
/// the result has the same bits as the rate without that species.
#[test]
fn zero_coefficient_species_does_not_change_the_rate() {
    let base = rate_of_progress(2.0_f64, 1.0, &[3.0, 2.0], &[-1.0, 1.0]).unwrap();
    for zero in [0.0_f64, -0.0] {
        for c in [0.0_f64, 0.5, 7.0] {
            let got = rate_of_progress(2.0_f64, 1.0, &[3.0, c, 2.0], &[-1.0, zero, 1.0]).unwrap();
            assert_eq!(got.to_bits(), base.to_bits(), "nu {zero} conc {c}");
        }
    }
}

/// Given only zero coefficients, when the rate of progress runs, then the result is `kf - kr`
/// exactly, in `f32` and `f64`.
#[test]
fn only_zero_coefficients_give_kf_minus_kr() {
    for c in [0.0_f64, 1.0, 4.0] {
        assert_eq!(
            rate_of_progress(5.0_f64, 3.0, &[c, c], &[0.0, -0.0]),
            Ok(2.0)
        );
    }
    for c in [0.0_f32, 1.0, 4.0] {
        assert_eq!(rate_of_progress(5.0_f32, 3.0, &[c], &[-0.0]), Ok(2.0));
    }
    // A zero kf with a zero coefficient keeps the sign of zero minus zero.
    let got = rate_of_progress(0.0_f64, 0.0, &[0.0], &[0.0]).unwrap();
    assert_eq!(got.to_bits(), 0.0_f64.to_bits());
}
