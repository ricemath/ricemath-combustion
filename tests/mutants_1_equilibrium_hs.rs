//! Boundary regression tests for fixed-enthalpy and fixed-entropy equilibrium.

use ricemath_combustion::{Error, Nasa7, Options, System, equilibrium_hp, equilibrium_sp};

#[test]
fn exact_enthalpy_with_extra_workspace_and_tolerance_floor() {
    // One mole with cp/R = 1 and zero enthalpy offset has H/R = T exactly.
    let c = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let species = [Nasa7::new(1.0_f64, 5.0, 9.0, c, c).unwrap()];
    let system = System::new(&species, &[1.0], &[1.0]).unwrap();
    for tol in [f64::EPSILON, 64.0 * f64::EPSILON, 0.1] {
        let mut options = Options::default();
        options.tol = tol;
        for target in [1.0_f64, 2.0, 5.0, 8.0, 9.0] {
            let mut n = [1.0];
            let mut work = [0.0; 9];
            let result = equilibrium_hp(&system, target, 1.0, &options, &mut n, &mut work)
                .unwrap();
            assert_eq!(result.t.to_bits(), target.to_bits());
            assert_eq!(result.n_total.to_bits(), 1.0_f64.to_bits());
            assert_eq!(n.map(f64::to_bits), [1.0_f64.to_bits()]);
            assert!(result.iterations >= 4);
        }
    }
}

#[test]
fn workspace_validation_precedes_species_evaluation() {
    let c = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let species = [Nasa7::new(1.0_f64, 5.0, 9.0, c, c).unwrap()];
    let system = System::new(&species, &[1.0], &[1.0]).unwrap();
    let mut n = [1.0];
    let mut work = [0.0; 7];
    for entropy in [false, true] {
        let result = if entropy {
            equilibrium_sp(&system, 0.0, 1.0, &Options::default(), &mut n, &mut work)
        } else {
            equilibrium_hp(&system, 5.0, 1.0, &Options::default(), &mut n, &mut work)
        };
        assert!(matches!(result, Err(Error::InvalidInput { name: "work", .. })));
    }
}
