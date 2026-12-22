//! Tests of the equilibrium derivatives: replay of `tests/data/equilibrium_derivatives.tsv`
//! (numerical differentiation of the mpmath equilibrium), frozen agreement, input checks.
mod data_common;

use data_common::{rows, system_data};
use ricemath_combustion::equilibrium_derivatives::{
    equilibrium_derivatives, equilibrium_derivatives_work_len, equilibrium_sound_speed,
};
use ricemath_combustion::{Error, Nasa7, Options, System, frozen_gamma};

#[test]
fn replay_reference_rows() {
    let all = rows(include_str!("data/equilibrium_derivatives.tsv"));
    assert!(all.len() >= 54);
    for row in &all {
        let (thermo, formula, masses) = system_data(row);
        let b = row.list("b");
        let system = System::new(&thermo, &formula, &b).unwrap();
        let mut n = vec![0.0; thermo.len()];
        let mut work =
            vec![0.0; equilibrium_derivatives_work_len(system.elements(), system.species())];
        let (t, p, o) = (row.num("t"), row.num("p_ratio"), &Options::default());
        let d = equilibrium_derivatives(&system, t, p, o, &mut n, &mut work).unwrap();
        let got = match row.index.as_str() {
            "cp_r" => d.cp_r,
            "cv_r" => d.cv_r,
            "dlnv_dlnt" => d.dlnv_dlnt,
            "dlnv_dlnp" => d.dlnv_dlnp,
            "gamma_s" => d.gamma_s,
            _ => equilibrium_sound_speed(&system, t, p, &masses, o, &mut n, &mut work).unwrap(),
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
fn nonreacting_mixture_equals_frozen() {
    // Species X2 alone: no reaction is possible, so equilibrium and frozen values agree.
    let all = rows(include_str!("data/equilibrium_derivatives.tsv"));
    let (thermo, _, masses) = system_data(&all[0]);
    let one = [thermo[0]];
    let system = System::new(&one, &[2.0], &[2.0]).unwrap();
    let (mut n, mut work) = ([1.0], vec![0.0; 40]);
    let o = Options::default();
    let d = equilibrium_derivatives(&system, 1500.0, 1.0, &o, &mut n, &mut work).unwrap();
    let g = frozen_gamma(&one, &[1.0], 1500.0).unwrap();
    assert!((d.gamma - g).abs() < 1e-12 && (d.gamma_s - g).abs() < 1e-12);
    let a =
        equilibrium_sound_speed(&system, 1500.0, 1.0, &masses[..1], &o, &mut n, &mut work).unwrap();
    let f = ricemath_combustion::frozen_sound_speed(&one, &[1.0], &masses[..1], 1500.0).unwrap();
    assert!((a - f).abs() < 1e-9 * f);
}

#[test]
fn invalid_inputs_are_named() {
    let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
    let system = System::new(&sp, &[2.0], &[2.0]).unwrap();
    let (o, mut n, mut w) = (Options::default(), [1.0], [0.0; 16]);
    let name = |e: Error| match e {
        Error::InvalidInput { name, .. } | Error::OutOfRange { name, .. } => name,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        name(equilibrium_derivatives(&system, 7000.0, 1.0, &o, &mut n, &mut w).unwrap_err()),
        "t"
    );
    assert_eq!(
        name(equilibrium_derivatives(&system, 1500.0, -1.0, &o, &mut n, &mut w).unwrap_err()),
        "p_ratio"
    );
    assert_eq!(
        name(equilibrium_derivatives(&system, 1500.0, 1.0, &o, &mut n, &mut w[..4]).unwrap_err()),
        "work"
    );
    assert_eq!(
        name(
            equilibrium_sound_speed(&system, 1500.0, 1.0, &[0.0], &o, &mut n, &mut w).unwrap_err()
        ),
        "molar_mass"
    );
    assert_eq!(
        name(equilibrium_sound_speed(&system, 1500.0, 1.0, &[], &o, &mut n, &mut w).unwrap_err()),
        "molar_mass"
    );
}
