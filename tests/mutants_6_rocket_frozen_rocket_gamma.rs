//! Boundary tests for the Mach inversion in the gamma module.
use ricemath_combustion::rocket_gamma::{area_ratio_from_mach, mach_from_area_ratio};

#[test]
fn mach_from_area_ratio_inverts_on_both_branches() {
    for gamma in [1.1_f64, 1.4, 1.67] {
        for mach in [0.05_f64, 0.5, 2.0, 5.0, 40.0] {
            let ar = area_ratio_from_mach(gamma, mach).unwrap();
            let back = mach_from_area_ratio(gamma, ar, mach > 1.0).unwrap();
            assert!((back - mach).abs() <= 1e-9 * mach, "{gamma} {mach} {back}");
        }
    }
}

#[test]
fn mach_from_area_ratio_unit_ratio_is_sonic() {
    assert_eq!(mach_from_area_ratio(1.4_f64, 1.0, true).unwrap(), 1.0);
    assert_eq!(mach_from_area_ratio(1.4_f64, 1.0, false).unwrap(), 1.0);
}
