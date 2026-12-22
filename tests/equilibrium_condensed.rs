//! Given synthetic X(g), Y(g), X(s), when equilibrated, then phase and Gibbs tests hold.
#[path = "support/phases.rs"]
mod phases;
use phases::{Constant, fields, name, number};
use ricemath_combustion::{
    Options, System, equilibrium_condensed_tp, equilibrium_condensed_work_len,
};

#[test]
fn independent_references_and_gibbs_decrease() {
    for f in fields(include_str!("data/equilibrium_condensed.tsv")) {
        let (p, gc, bx, by) = (number(f[1]), number(f[2]), number(f[3]), number(f[4]));
        let sp = [Constant(0.0), Constant(0.0), Constant(gc)];
        let b = [bx, by];
        let sys = System::new(&sp, &[1.0, 0.0, 1.0, 0.0, 1.0, 0.0], &b).unwrap();
        let mut w = vec![0.0; equilibrium_condensed_work_len(2, 3)];
        // Both cold and deliberately excessive solid warm starts must select the same phases.
        for mut n in [[0.0; 3], [bx, by, 10.0 * bx]] {
            let r =
                equilibrium_condensed_tp(&sys, 2, 1000.0, p, &Options::default(), &mut n, &mut w)
                    .unwrap_or_else(|e| panic!("{f:?}, n={n:?}: {e:?}"));
            let expected = [number(f[5]), by, number(f[6])];
            for (&v, &o) in n.iter().zip(&expected) {
                assert!((v - o).abs() <= number(f[7]) * (bx + by), "{f:?}: {n:?}");
            }
            assert!((n[0] + n[2] - bx).abs() < 1e-7 * bx);
            assert!((r.n_total - n[0] - n[1]).abs() < 1e-7 * (bx + by));
            let gas_g = |x: f64, y: f64| x * (p * x / (x + y)).ln() + y * (p * y / (x + y)).ln();
            assert!(gas_g(n[0], n[1]) + gc * n[2] <= gas_g(bx, by) + 1e-7 * (bx + by));
        }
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
