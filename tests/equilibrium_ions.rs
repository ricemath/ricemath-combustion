//! Given invented X, X+ and e-, when equilibrated, then charge and element balances hold.
#[path = "support/phases.rs"]
mod phases;
use phases::{Constant, fields, name, number};
use ricemath_combustion::equilibrium_ions::{equilibrium_ions_tp, equilibrium_ions_work_len};
use ricemath_combustion::{Float, Options, System};

#[test]
fn independent_references_and_charge_balance() {
    for f in fields(include_str!("data/equilibrium_ions.tsv")) {
        let (p, gi, ge, b) = (number(f[1]), number(f[2]), number(f[3]), number(f[4]));
        check_reference::<f64>(&f, p, gi, ge, b);
        check_reference::<f32>(&f, p, gi, ge, b);
    }
}

fn check_reference<T: Float>(f: &[&str], p: f64, gi: f64, ge: f64, b: f64) {
    let cv = T::from_f64;
    let sp = [Constant(cv(0.0)), Constant(cv(gi)), Constant(cv(ge))];
    let totals = [cv(b)];
    let formula = [cv(1.0), cv(1.0), cv(0.0)];
    let sys = System::new(&sp, &formula, &totals).unwrap();
    let mut w = vec![cv(0.0); equilibrium_ions_work_len(1, 3)];
    let mut n = [cv(0.0); 3];
    equilibrium_ions_tp(
        &sys,
        &[cv(0.0), cv(1.0), cv(-1.0)],
        2,
        cv(1000.0),
        cv(p),
        &Options::default(),
        &mut n,
        &mut w,
    )
    .unwrap();
    let n = n.map(Float::to_f64);
    let bound = number(f[if T::MANTISSA_DIGITS == 24 { 8 } else { 7 }]);
    assert!((n[0] - number(f[5])).abs() <= bound * b, "{f:?}: {n:?}");
    assert!(
        (n[1] - number(f[6])).abs() <= bound * number(f[6]),
        "{f:?}: {n:?}"
    );
    assert!((n[1] - n[2]).abs() < bound * (n[1] + n[2]));
    assert!((n[0] + n[1] - b).abs() < bound * b);
}

#[test]
fn invalid_inputs_are_named() {
    let sp = [Constant(0.0); 3];
    let sys = System::new(&sp, &[1.0, 1.0, 0.0], &[1.0]).unwrap();
    let (mut n, mut w) = ([0.0; 3], [0.0; 100]);
    let o = Options::default();
    for q in [
        &[0.0, 1.0][..],
        &[0.0, f64::NAN, -1.0],
        &[0.0, 0.5, -1.0],
        &[0.0, 0.0, -1.0],
    ] {
        assert_eq!(
            name(equilibrium_ions_tp(&sys, q, 2, 1000.0, 1.0, &o, &mut n, &mut w).unwrap_err()),
            "charges"
        );
    }
    for electron in [0, 3] {
        assert_eq!(
            name(
                equilibrium_ions_tp(
                    &sys,
                    &[0.0, 1.0, -1.0],
                    electron,
                    1000.0,
                    1.0,
                    &o,
                    &mut n,
                    &mut w
                )
                .unwrap_err()
            ),
            "electron"
        );
    }
}

#[test]
fn invalid_solver_inputs_are_named() {
    let sp = [Constant(0.0); 3];
    let sys = System::new(&sp, &[1.0, 1.0, 0.0], &[1.0]).unwrap();
    let (mut n, mut w) = ([0.0; 3], [0.0; 100]);
    let o = Options::default();
    let mut bad_tol = o;
    bad_tol.tol = 0.0;
    let mut bad_iter = o;
    bad_iter.max_iter = 0;
    assert_eq!(
        name(
            equilibrium_ions_tp(&sys, &[0.0, 1.0, -1.0], 2, 0.0, 1.0, &o, &mut n, &mut w)
                .unwrap_err()
        ),
        "t"
    );
    assert_eq!(
        name(
            equilibrium_ions_tp(
                &sys,
                &[0.0, 1.0, -1.0],
                2,
                1000.0,
                f64::INFINITY,
                &o,
                &mut n,
                &mut w
            )
            .unwrap_err()
        ),
        "p_ratio"
    );
    assert_eq!(
        name(
            equilibrium_ions_tp(
                &sys,
                &[0.0, 1.0, -1.0],
                2,
                1000.0,
                1.0,
                &bad_tol,
                &mut n,
                &mut w
            )
            .unwrap_err()
        ),
        "tol"
    );
    assert_eq!(
        name(
            equilibrium_ions_tp(
                &sys,
                &[0.0, 1.0, -1.0],
                2,
                1000.0,
                1.0,
                &bad_iter,
                &mut n,
                &mut w
            )
            .unwrap_err()
        ),
        "max_iter"
    );
    assert_eq!(
        name(
            equilibrium_ions_tp(&sys, &[0.0, 1.0, -1.0], 2, 1000.0, 1.0, &o, &mut [], &mut w)
                .unwrap_err()
        ),
        "n"
    );
    assert_eq!(
        name(
            equilibrium_ions_tp(&sys, &[0.0, 1.0, -1.0], 2, 1000.0, 1.0, &o, &mut n, &mut [])
                .unwrap_err()
        ),
        "work"
    );
}
