//! Boundary regression tests for fixed-enthalpy and fixed-entropy equilibrium.

use ricemath_combustion::{Error, Nasa7, Options, System, equilibrium_hp, equilibrium_sp};

struct RetrySpecies {
    inner: Nasa7<f64>,
    calls: core::cell::Cell<u32>,
    fail: bool,
}

impl ricemath_combustion::Thermo<f64> for RetrySpecies {
    fn t_range(&self) -> (f64, f64) {
        self.inner.t_range()
    }
    fn cp_r(&self, t: f64) -> Result<f64, Error> {
        self.inner.cp_r(t)
    }
    fn h_rt(&self, t: f64) -> Result<f64, Error> {
        self.inner.h_rt(t)
    }
    fn s_r(&self, t: f64) -> Result<f64, Error> {
        self.inner.s_r(t)
    }
    fn g_rt(&self, t: f64) -> Result<f64, Error> {
        let call = self.calls.get() + 1;
        self.calls.set(call);
        if self.fail && (call == 2 || call == 3) {
            Err(Error::NoConvergence { iterations: 1 })
        } else {
            self.inner.g_rt(t)
        }
    }
}

#[test]
fn relaxed_retry_keeps_caller_tolerance() {
    let mut outcomes = Vec::new();
    for fail in [false, true] {
        let species = [0.0, 1.0].map(|offset| {
            let c = [1.0, 0.0, 0.0, 0.0, 0.0, offset, offset / 5.0];
            RetrySpecies {
                inner: Nasa7::new(1.0, 5.0, 9.0, c, c).unwrap(),
                calls: core::cell::Cell::new(0),
                fail: fail && offset == 0.0,
            }
        });
        let system = System::new(&species, &[1.0, 1.0], &[1.0]).unwrap();
        let mut options = Options::default();
        options.tol = 0.5;
        let mut n = [0.5, 0.5];
        let mut work = [0.0; 10];
        let result = equilibrium_hp(&system, 7.0, 1.0, &options, &mut n, &mut work).unwrap();
        outcomes.push((result, n));
    }
    let (clean, retried) = (outcomes.first().unwrap(), outcomes.last().unwrap());
    assert!((retried.0.t - clean.0.t).abs() < 1e-12);
    for (a, b) in retried.1.iter().zip(clean.1) {
        assert!((a - b).abs() < 1e-12);
    }
    assert_eq!(retried.0.iterations, clean.0.iterations + 2);
}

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
            let result = equilibrium_hp(&system, target, 1.0, &options, &mut n, &mut work).unwrap();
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
        assert!(matches!(
            result,
            Err(Error::InvalidInput { name: "work", .. })
        ));
    }
}
