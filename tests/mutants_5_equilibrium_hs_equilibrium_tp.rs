//! Observable boundary behavior for the equilibrium and floating-point mutants.
//!
//! Equivalent-mutant proofs are in `docs/mutants/5-equilibrium-hs-equilibrium-tp.md`.


use ricemath_combustion::reaction::rate_of_progress;
use ricemath_combustion::{Error, Float, Nasa7, Options, System, equilibrium_tp};

/// Given a 50% total correction, when only two iterations are allowed, then the
/// damped first step cannot count as convergence, even at a tolerance of one half.
#[test]
fn damped_total_correction_requires_another_iteration() {
    let coefficients = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let species = [Nasa7::new(0.5_f64, 1.0, 2.0, coefficients, coefficients).unwrap()];
    let system = System::new(&species, &[1.0], &[1.5]).unwrap();
    let mut n = [1.0];
    let mut work = [0.0; 8];
    let mut options = Options::default();
    options.tol = 0.5;
    options.max_iter = 2;
    let result = equilibrium_tp(&system, 1.0, 1.0, &options, &mut n, &mut work);
    assert_eq!(result, Err(Error::NoConvergence { iterations: 2 }));
}

/// Given exact binary32 conversion boundaries, when narrowed, then ties round
/// to even, the normal/subnormal boundary is continuous, and signs are retained.
#[test]
fn narrowing_preserves_boundary_bits() {
    for (input, expected) in [
        (0.0_f64, 0_u32),
        (-0.0, 0x8000_0000),
        (f64::from(f32::MIN_POSITIVE), 0x0080_0000),
        (f64::from(f32::from_bits(0x007f_ffff)), 0x007f_ffff),
        (f64::from(f32::from_bits(1)) * 0.5, 0),
        (f64::from(f32::from_bits(1)) * 1.5, 2),
        (1.0 + f64::from(f32::EPSILON) * 0.5, 0x3f80_0000),
        (f64::INFINITY, 0x7f80_0000),
        (f64::NEG_INFINITY, 0xff80_0000),
    ] {
        assert_eq!(<f32 as Float>::from_f64(input).to_bits(), expected);
    }
    for input in [f64::NAN, -f64::NAN] {
        assert!(<f32 as Float>::from_f64(input).is_nan());
    }
}

/// Given a zero stoichiometric coefficient and zero concentration, when the
/// rate is evaluated, then that species contributes the multiplicative identity.
#[test]
fn zero_stoichiometry_leaves_both_rates_unchanged() {
    for zero in [0.0_f64, -0.0] {
        assert_eq!(
            rate_of_progress(2.0, 1.0, &[3.0, 2.0, 0.0], &[-1.0, 1.0, zero]),
            Ok(4.0)
        );
    }
}

/// Given exact binary encodings at conversion edges, when narrowed, then NaN
/// payloads, overflow rounding, and both signs preserve the specified bits.
#[test]
fn narrowing_payloads_and_overflow_have_exact_encodings() {
    for (input, expected) in [
        (0x7ff0_0000_2000_0000_u64, 0x7fc0_0001_u32),
        (0x7ff8_0000_0000_0000, 0x7fc0_0000),
        (0x7ff0_0000_0000_0001, 0x7fc0_0000),
        (0x7ff8_0000_2000_0000, 0x7fc0_0001),
        // Exponent 897 enters the normal path with a zero exponent base.
        (0x3810_0000_0000_0000, 0x0080_0000),
        (0x380f_ffff_e000_0000, 0x0080_0000),
        (0x47ef_ffff_e000_0000, 0x7f7f_ffff),
        (0x47ef_ffff_f000_0000, 0x7f80_0000),
        (0x7fef_ffff_ffff_ffff, 0x7f80_0000),
        (0x0010_0000_0000_0000, 0),
    ] {
        for (sign64, sign32) in [(0, 0), (1_u64 << 63, 1_u32 << 31)] {
            assert_eq!(
                <f32 as Float>::from_f64(f64::from_bits(input | sign64)).to_bits(),
                expected | sign32
            );
        }
    }
}
