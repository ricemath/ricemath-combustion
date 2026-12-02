//! Normal-shock references and conservation properties for both float types.
use ricemath_combustion::rocket_gamma::{mach_from_shock_pressure_ratio, normal_shock};

#[test]
fn sonic_identity() {
    assert_eq!(normal_shock(1.4_f64, 1.0).unwrap(), [1.0; 5]);
    assert_eq!(mach_from_shock_pressure_ratio(1.4_f64, 1.0).unwrap(), 1.0);
}
