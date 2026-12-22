//! Given synthetic X(g), Y(g), X(s), when equilibrated, then phase and Gibbs tests hold.
#[path = "support/phases.rs"]
mod phases;
use phases::{Constant, fields, name, number};
use ricemath_combustion::equilibrium_condensed::{
    equilibrium_condensed_tp, equilibrium_condensed_work_len,
};
use ricemath_combustion::{Float, Options, System};

#[test]
fn independent_references_and_gibbs_decrease() {
    for f in fields(include_str!("data/equilibrium_condensed.tsv")) {
        let (p, gc, bx, by) = (number(f[1]), number(f[2]), number(f[3]), number(f[4]));
        check_reference::<f64>(&f, p, gc, bx, by);
        check_reference::<f32>(&f, p, gc, bx, by);
    }
}

fn check_reference<T: Float>(f: &[&str], p: f64, gc: f64, bx: f64, by: f64) {
    let cv = T::from_f64;
    let sp = [Constant(cv(0.0)), Constant(cv(0.0)), Constant(cv(gc))];
    let b = [cv(bx), cv(by)];
    let formula = [cv(1.0), cv(0.0), cv(1.0), cv(0.0), cv(1.0), cv(0.0)];
    let sys = System::new(&sp, &formula, &b).unwrap();
    let mut w = vec![cv(0.0); equilibrium_condensed_work_len(2, 3)];
    // Both cold and deliberately excessive solid warm starts must select the same phases.
    for mut n in [[cv(0.0); 3], [cv(bx), cv(by), cv(10.0 * bx)]] {
        let r = equilibrium_condensed_tp(
            &sys,
            2,
            cv(1000.0),
            cv(p),
            &Options::default(),
            &mut n,
            &mut w,
        )
        .unwrap_or_else(|e| panic!("{f:?}, n={n:?}: {e:?}"));
        let n = n.map(Float::to_f64);
        let bound = number(f[if T::MANTISSA_DIGITS == 24 { 8 } else { 7 }]);
        let expected = [number(f[5]), by, number(f[6])];
        for (&v, &o) in n.iter().zip(&expected) {
            assert!((v - o).abs() <= bound * (bx + by), "{f:?}: {n:?}");
        }
        assert!((n[0] + n[2] - bx).abs() < bound * (bx + by));
        assert!((r.n_total.to_f64() - n[0] - n[1]).abs() < bound * (bx + by));
        let gas_g = |x: f64, y: f64| x * (p * x / (x + y)).ln() + y * (p * y / (x + y)).ln();
        assert!(gas_g(n[0], n[1]) + gc * n[2] <= gas_g(bx, by) + bound * (bx + by));
    }
}

#[test]
fn invalid_inputs_are_named() {
    let sp = [Constant(0.0); 2];
    let sys = System::new(&sp, &[1.0, 1.0], &[1.0]).unwrap();
    let (mut n, mut w) = ([0.0; 2], [0.0; 64]);
    let o = Options::default();
    let mut bad_tol = o;
    bad_tol.tol = 0.0;
    let mut bad_iter = o;
    bad_iter.max_iter = 0;
    assert_eq!(
        name(equilibrium_condensed_tp(&sys, 0, 1000.0, 1.0, &o, &mut n, &mut w).unwrap_err()),
        "gas_species"
    );
    assert_eq!(
        name(equilibrium_condensed_tp(&sys, 3, 1000.0, 1.0, &o, &mut n, &mut w).unwrap_err()),
        "gas_species"
    );
    assert_eq!(
        name(equilibrium_condensed_tp(&sys, 1, f64::NAN, 1.0, &o, &mut n, &mut w).unwrap_err()),
        "t"
    );
    assert_eq!(
        name(equilibrium_condensed_tp(&sys, 1, 7000.0, 1.0, &o, &mut n, &mut w).unwrap_err()),
        "t"
    );
    assert_eq!(
        name(equilibrium_condensed_tp(&sys, 1, 1000.0, 0.0, &o, &mut n, &mut w).unwrap_err()),
        "p_ratio"
    );
    assert_eq!(
        name(equilibrium_condensed_tp(&sys, 1, 1000.0, 1.0, &bad_tol, &mut n, &mut w).unwrap_err()),
        "tol"
    );
    assert_eq!(
        name(
            equilibrium_condensed_tp(&sys, 1, 1000.0, 1.0, &bad_iter, &mut n, &mut w).unwrap_err()
        ),
        "max_iter"
    );
    assert_eq!(
        name(equilibrium_condensed_tp(&sys, 1, 1000.0, 1.0, &o, &mut [], &mut w).unwrap_err()),
        "n"
    );
    assert_eq!(
        name(equilibrium_condensed_tp(&sys, 1, 1000.0, 1.0, &o, &mut n, &mut []).unwrap_err()),
        "work"
    );
}

#[test]
fn favorable_phase_can_replace_an_earlier_phase() {
    // Given X,Y,Z gas, XY(s) and XY2(s), when phases compete, then XY2 leaves.
    let sp = [
        Constant(0.0),
        Constant(0.0),
        Constant(0.0),
        Constant(-10.0),
        Constant(-13.0),
    ];
    let formula = [
        1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.0, 1.0, 2.0, 0.0, 0.0, 1.0, 0.0, 0.0,
    ];
    let sys = System::new(&sp, &formula, &[1.0, 1.0, 1.0]).unwrap();
    let mut n = [0.0; 5];
    let mut w = vec![0.0; equilibrium_condensed_work_len(3, 5)];
    equilibrium_condensed_tp(&sys, 3, 1000.0, 1.0, &Options::default(), &mut n, &mut w).unwrap();
    for f in fields(include_str!("data/equilibrium_phase_switch.tsv")) {
        for (&v, expected) in n.iter().zip(f.iter().skip(1).take(5)) {
            assert!((v - number(expected)).abs() < number(f[6]), "{n:?}");
        }
    }
}
