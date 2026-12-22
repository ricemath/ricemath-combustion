//! Given invented X, X+ and e-, when equilibrated, then charge and element balances hold.
#[path = "support/phases.rs"]
mod phases;
use phases::{Constant, fields, name, number};
use ricemath_combustion::{Options, System, equilibrium_ions_tp, equilibrium_ions_work_len};

#[test]
fn independent_references_and_charge_balance() {
    for f in fields(include_str!("data/equilibrium_ions.tsv")) {
        let (p, gi, ge, b) = (number(f[1]), number(f[2]), number(f[3]), number(f[4]));
        let sp = [Constant(0.0), Constant(gi), Constant(ge)];
        let totals = [b];
        let sys = System::new(&sp, &[1.0, 1.0, 0.0], &totals).unwrap();
        let mut w = vec![0.0; equilibrium_ions_work_len(1, 3)];
        let mut n = [0.0; 3];
        equilibrium_ions_tp(
            &sys,
            &[0.0, 1.0, -1.0],
            2,
            1000.0,
            p,
            &Options::default(),
            &mut n,
            &mut w,
        )
        .unwrap();
        assert!(
            (n[0] - number(f[5])).abs() <= number(f[7]) * b,
            "{f:?}: {n:?}"
        );
        assert!(
            (n[1] - number(f[6])).abs() <= number(f[7]) * number(f[6]),
            "{f:?}: {n:?}"
        );
        assert!((n[1] - n[2]).abs() < 1e-7 * (n[1] + n[2]));
        assert!((n[0] + n[1] - b).abs() < 1e-7 * b);
    }
}

#[test]
fn invalid_inputs_are_named() {
    let sp = [Constant(0.0); 3];
    let sys = System::new(&sp, &[1.0, 1.0, 0.0], &[1.0]).unwrap();
    let (mut n, mut w) = ([0.0; 3], [0.0; 100]);
    let o = Options::default();
    let mut bad_tol = o;
    bad_tol.tol = 0.0;
    let mut bad_iter = o;
    bad_iter.max_iter = 0;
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
    assert_eq!(
        name(
            equilibrium_ions_tp(&sys, &[0.0, 1.0, -1.0], 2, 0.0, 1.0, &o, &mut n, &mut w)
                .unwrap_err()
        ),
        "t"
    );
    assert_eq!(
        name(
            equilibrium_ions_tp(&sys, &[0.0, 1.0, -1.0], 2, 7000.0, 1.0, &o, &mut n, &mut w)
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
