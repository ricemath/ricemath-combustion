//! Observable boundary behavior for the equilibrium and floating-point mutants.
//!
//! Audit of the task's 23 original misses: zero distinguishable cases; 23 equivalent.
//! Locations below use the production line numbers in the packet.
//!
//! | Location | Mutation | Code fact establishing equivalence |
//! |---|---|---|
//! | HS temperature_root 73:21 | `>` to `>=` | Zero `fg` returns before the selected endpoint is used. |
//! | HS temperature_root 86:41 | `>` to `>=` | The preceding zero check already accepts either signed zero `ft`. |
//! | HS temperature_root 86:59 | `>` to `>=` | Zero `fg` has already returned at the loop head. |
//! | HS temperature_root 105:49 | `>` to `>=` | The preceding zero check already accepts either signed zero `ft`. |
//! | HS temperature_root 105:67 | `>` to `>=` | Refinement starts with nonzero `fg` and returns before assigning a zero `ft`. |
//! | HS solve 193:29 | `>` to `>=` | Equal positive tolerances have identical bits in both branches. |
//! | HS solve 201:29 | `>` to `>=` | Equal positive tolerances have identical bits in both branches. |
//! | TP equilibrium_tp 189:25 | `>` to `>=` | Equal nonnegative magnitudes produce the same convergence size. |
//! | TP step_factor 277:23 | `+` to `*` | The first operation gives four for both `2 + 2` and `2 * 2`, before adding one. |
//! | TP step_factor 287:20 | `>` to `>=` | Assigning the same absolute magnitude leaves `big` unchanged. |
//! | TP step_factor 290:22 | `-` to `+` | When predicates differ, the trace cap cannot beat the total-step cap, as shown below. |
//! | TP step_factor 290:28 | `>` to `>=` | Equal steps divide the positive trace numerator by zero, yielding infinity that cannot lower `lam2`. |
//! | TP step_factor 292:21 | `<` to `<=` | Assigning the same nonnegative step cap leaves `lam2` unchanged. |
//! | float from_f64 106:17 | OR to XOR | The exponent mask and shifted fraction occupy disjoint bits. |
//! | float from_f64 118:45 | `<` to `<=` | At exponent 897 both paths give shift 29 and base zero. |
//! | float from_f64 123:40 | OR to XOR | The fraction mask excludes the inserted bit 52. |
//! | float from_f64 130:46 | OR to XOR | The sign uses bit 31 and the magnitude never sets that bit. |
//! | reaction rate_of_progress 470:14 | `<` to `<=` | Either signed zero exponent gives exactly one for every accepted finite nonnegative concentration. |
//! | reaction rate_of_progress 473:14 | `>` to `>=` | Either signed zero exponent gives exactly one for every accepted finite nonnegative concentration. |
//! | solver root 68:29 | `<` to `<=` | Equal endpoints give the same strict interior check and midpoint fallback. |
//! | solver root 92:31 | `>` to `>=` | Equal absolute endpoint magnitudes give identical width tolerances. |
//! | thermo common_range 56:14 | `>` to `>=` | Assigning an equal valid positive lower bound leaves the range unchanged. |
//! | thermo common_range 59:14 | `<` to `<=` | Assigning an equal valid positive upper bound leaves the range unchanged. |
//!
//! For the trace predicate, write `D = dj - dln`. Where the two predicates
//! disagree, `abs(D) <= 2 abs(dln)`. The trace numerator is at least about 9.21,
//! so its candidate cap is at least `9.21 / (2 abs(dln))`, whereas the total
//! cap is at most `2 / (5 abs(dln))`. If the total cap is one, the trace cap
//! exceeds one instead. Thus the changed predicate cannot change the selected
//! step. Division by zero gives infinity, also unable to lower the cap.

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
    let result = equilibrium_tp(
        &system,
        1.0,
        1.0,
        &options,
        &mut n,
        &mut work,
    );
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
