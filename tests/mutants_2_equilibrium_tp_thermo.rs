//! Observable float flags and rocket input boundaries for mutation coverage.
use ricemath_combustion::{Error, Float, Nasa7, rocket_frozen};

#[test]
fn nan_flags_reject_finite_values_and_infinities() {
    for x in [0.0_f32, -0.0, 1.0, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(!Float::is_nan(x));
    }
    for x in [0.0_f64, -0.0, 1.0, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(!Float::is_nan(x));
    }
    assert!(Float::is_nan(f32::NAN));
    assert!(Float::is_nan(f64::NAN));
}

#[test]
fn unity_chamber_exit_pressure_has_the_input_error() {
    let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
    assert_eq!(
        rocket_frozen(&species, &[1.0], &[0.028], 3000.0, 1.0),
        Err(Error::InvalidInput {
            name: "pc_pe",
            reason: "must be finite and greater than 1"
        })
    );
}
