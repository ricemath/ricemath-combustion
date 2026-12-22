//! Tests of the combined Newton equilibrium: replay of `tests/data/equilibrium_newton.tsv`
//! (mpmath route O), agreement with the present solvers, and the input checks.
mod data_common;

use data_common::{Row, rows, system_data};
use ricemath_combustion::equilibrium_newton::{
    equilibrium_newton_hp, equilibrium_newton_sp, equilibrium_newton_tp,
    equilibrium_newton_work_len,
};
use ricemath_combustion::{Error, Nasa7, Options, System, equilibrium_hp, equilibrium_tp};

const DATA: &str = include_str!("data/equilibrium_newton.tsv");

fn solve(row: &Row) -> (f64, Vec<f64>) {
    let (thermo, formula, _) = system_data(row);
    let b = row.list("b");
    let system = System::new(&thermo, &formula, &b).unwrap();
    let mut n = vec![0.0; thermo.len()];
    let mut work = vec![0.0; equilibrium_newton_work_len(system.elements(), system.species())];
    let (o, p) = (&Options::default(), row.num("p_ratio"));
    let r = match row.function.as_str() {
        "equilibrium_newton_tp" => {
            equilibrium_newton_tp(&system, row.num("t"), p, o, &mut n, &mut work)
        }
        "equilibrium_newton_hp" => equilibrium_newton_hp(
            &system,
            row.num("h_r"),
            p,
            row.num("t_start"),
            o,
            &mut n,
            &mut work,
        ),
        _ => equilibrium_newton_sp(
            &system,
            row.num("s_r"),
            p,
            row.num("t_start"),
            o,
            &mut n,
            &mut work,
        ),
    }
    .unwrap();
    n.push(r.n_total);
    (r.t, n)
}

#[test]
fn replay_reference_rows() {
    let all = rows(DATA);
    assert!(all.len() > 200);
    let mut cache: Option<(String, f64, Vec<f64>)> = None;
    for row in &all {
        let key = format!(
            "{}{:?}",
            row.function,
            row.inputs
                .iter()
                .collect::<std::collections::BTreeMap<_, _>>()
        );
        if cache.as_ref().is_none_or(|c| c.0 != key) {
            let (t, n) = solve(row);
            cache = Some((key, t, n));
        }
        let (_, t, n) = cache.as_ref().unwrap();
        let names = row.names("species");
        let got = match row.index.as_str() {
            "t" => *t,
            "n_total" => n[names.len()],
            idx => n[names.iter().position(|s| format!("n:{s}") == idx).unwrap()],
        };
        assert!(
            (got - row.o).abs() <= row.bound,
            "{} {}: {got} vs {}",
            row.function,
            row.index,
            row.o
        );
    }
}

#[test]
fn present_solvers_keep_their_results_and_agree() {
    let all = rows(DATA);
    let row = all
        .iter()
        .find(|r| r.function == "equilibrium_newton_hp")
        .unwrap();
    let (thermo, formula, _) = system_data(row);
    let b = row.list("b");
    let system = System::new(&thermo, &formula, &b).unwrap();
    let mut n = vec![0.0; thermo.len()];
    let mut work = vec![0.0; equilibrium_newton_work_len(system.elements(), system.species())];
    let opt = Options::default();
    let old = equilibrium_hp(
        &system,
        row.num("h_r"),
        row.num("p_ratio"),
        &opt,
        &mut n,
        &mut work,
    )
    .unwrap();
    let (t, _) = solve(row);
    assert!((old.t - t).abs() <= 1e-6 * t);
    let mut m = vec![0.0; thermo.len()];
    let tp = equilibrium_tp(&system, 2500.0, 1.0, &opt, &mut m, &mut work).unwrap();
    let mut k = vec![0.0; thermo.len()];
    let nw = equilibrium_newton_tp(&system, 2500.0, 1.0, &opt, &mut k, &mut work).unwrap();
    assert!((tp.n_total - nw.n_total).abs() <= 1e-9 * tp.n_total);
}

fn one() -> (Vec<Nasa7<f64>>, [f64; 1]) {
    let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    (
        vec![Nasa7::new(200.0, 1000.0, 6000.0, c, c).unwrap()],
        [2.0],
    )
}

#[test]
fn invalid_inputs_are_named() {
    let (sp, b) = one();
    let system = System::new(&sp, &[2.0], &b).unwrap();
    let o = Options::default();
    let (mut n, mut w) = ([1.0], [0.0; 12]);
    let name = |e: Error| match e {
        Error::InvalidInput { name, .. } | Error::OutOfRange { name, .. } => name,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        name(equilibrium_newton_tp(&system, 7000.0, 1.0, &o, &mut n, &mut w).unwrap_err()),
        "t"
    );
    assert_eq!(
        name(equilibrium_newton_tp(&system, 1500.0, 0.0, &o, &mut n, &mut w).unwrap_err()),
        "p_ratio"
    );
    assert_eq!(
        name(
            equilibrium_newton_hp(&system, f64::NAN, 1.0, 1500.0, &o, &mut n, &mut w).unwrap_err()
        ),
        "h_r"
    );
    assert_eq!(
        name(
            equilibrium_newton_sp(&system, f64::NAN, 1.0, 1500.0, &o, &mut n, &mut w).unwrap_err()
        ),
        "s_r"
    );
    assert_eq!(
        name(equilibrium_newton_hp(&system, 1.0, 1.0, 10.0, &o, &mut n, &mut w).unwrap_err()),
        "t_start"
    );
    assert_eq!(
        name(equilibrium_newton_tp(&system, 1500.0, 1.0, &o, &mut [], &mut w).unwrap_err()),
        "n"
    );
    assert_eq!(
        name(equilibrium_newton_tp(&system, 1500.0, 1.0, &o, &mut n, &mut w[..5]).unwrap_err()),
        "work"
    );
    let mut bad = Options::default();
    bad.tol = -1.0;
    assert!(equilibrium_newton_tp(&system, 1500.0, 1.0, &bad, &mut n, &mut w).is_err());
}
