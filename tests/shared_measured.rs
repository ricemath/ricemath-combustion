//! The shared measured-value type of `ricemath-core` goes into the `_u` functions with no conversion.

use num_core::Fraction;
use num_core::measured::Measured;
use ricemath_combustion::reaction::arrhenius_rate_u;
use ricemath_combustion::uncertain::UncertainError;

#[test]
fn shared_measured_goes_into_a_u_function() -> Result<(), num_core::measured::UncertainError> {
    // Given shared Measured values, when they go into a _u function, then it builds and runs.
    let a = Measured::new(1e10_f64, 0.0)?;
    let b = Measured::new(0.5_f64, 0.0)?;
    let e = Measured::new(8000.0_f64, 0.0)?;
    let t = Measured::new(1000.0_f64, 5.0)?;
    let r = arrhenius_rate_u(a, b, e, t);
    assert!(r.is_ok_and(|u| u.std_dev > 0.0));
    Ok(())
}

#[test]
fn from_fraction_gives_an_exact_input() {
    // Given a fraction, when Measured::from_fraction runs, then the input has no uncertainty.
    let m = Fraction::new(1, 2).and_then(Measured::<f64>::from_fraction);
    assert_eq!(m.map(|m| (m.value(), m.std_dev())), Some((0.5, 0.0)));
}

#[test]
fn shared_error_text_is_kept() {
    // Given Measured::new(1.0, -1.0), when `?` makes the library error, then the text is as before.
    let e = Measured::new(1.0_f64, -1.0).map_err(UncertainError::from);
    assert_eq!(
        e.err().map(|e| e.to_string()).as_deref(),
        Some("std_dev is negative, infinite or NaN")
    );
}
