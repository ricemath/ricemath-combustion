//! Mutation coverage for the rate-constant guards of `reaction`.
use ricemath_combustion::Error;
use ricemath_combustion::reaction::{rate_of_progress, reverse_rate_constant};

/// Tells whether a result is an `InvalidInput` error.
fn is_invalid<T>(r: &Result<T, Error>) -> bool {
    matches!(r, Err(Error::InvalidInput { .. }))
}

/// Given a negative, infinite or zero `kf`, when the reverse rate constant runs, then the first two
/// are rejected and zero gives exactly zero.
#[test]
fn reverse_rate_constant_guards_kf() {
    assert!(is_invalid(&reverse_rate_constant(-1.0_f64, 0.0)));
    assert!(is_invalid(&reverse_rate_constant(-1.0_f32, 0.0)));
    assert!(is_invalid(&reverse_rate_constant(f64::INFINITY, 0.0)));
    assert!(is_invalid(&reverse_rate_constant(f64::NAN, 0.0)));
    assert_eq!(reverse_rate_constant(0.0_f64, 0.0), Ok(0.0));
}

/// Given a negative, infinite or zero `kf` or `kr`, when the rate of progress runs, then negative
/// and infinite values are rejected and zero is accepted.
#[test]
fn rate_of_progress_guards_kf_and_kr() {
    let conc = [3.0_f64, 2.0];
    let nu = [-1.0_f64, 1.0];
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        assert!(is_invalid(&rate_of_progress(bad, 1.0, &conc, &nu)));
        assert!(is_invalid(&rate_of_progress(1.0, bad, &conc, &nu)));
    }
    assert!(is_invalid(&rate_of_progress(
        -1.0_f32,
        1.0,
        &[3.0],
        &[-1.0]
    )));
    assert!(is_invalid(&rate_of_progress(
        1.0_f32,
        -1.0,
        &[3.0],
        &[-1.0]
    )));
    assert_eq!(rate_of_progress(0.0, 0.0, &conc, &nu), Ok(0.0));
    assert_eq!(rate_of_progress(2.0, 1.0, &conc, &nu), Ok(4.0));
}
