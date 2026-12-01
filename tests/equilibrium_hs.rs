//! Tests of the fixed-enthalpy and fixed-entropy equilibrium: fixture replay and route P.

mod common;

use common::Case;
use ricemath_combustion::equilibrium_hs::{equilibrium_hp, equilibrium_sp};
use ricemath_combustion::equilibrium_tp::{equilibrium_tp, equilibrium_work_len};
use ricemath_combustion::{
    Error, Float, Options, System, mixture_h_r, mixture_s_r, temperature_from_enthalpy,
};

fn row<T: Float>(c: &Case, entropy: bool) -> Result<Vec<(String, T)>, Error> {
    let thermo = c.thermo();
    let mut formula = c.formula();
    if c.variant == "short_formula" {
        formula.pop();
    }
    let b = c.list("b");
    let system = System::new(&thermo, &formula, &b)?;
    let names = c.names("species");
    let mut n = vec![T::ZERO; names.len()];
    if c.variant == "short_n" {
        n.pop();
    }
    let len = equilibrium_work_len(system.elements(), system.species())
        - usize::from(c.variant == "short_work");
    let mut work = vec![T::ZERO; len];
    let options = Options::default();
    let p = c.num("p_ratio");
    let r = if entropy {
        equilibrium_sp(&system, c.num("s_r"), p, &options, &mut n, &mut work)?
    } else {
        equilibrium_hp(&system, c.num("h_r"), p, &options, &mut n, &mut work)?
    };
    let mut out = vec![("t".to_string(), r.t)];
    out.extend(
        names
            .iter()
            .zip(&n)
            .map(|(name, &nj)| (format!("n:{name}"), nj)),
    );
    out.push(("n_total".to_string(), r.n_total));
    let _ = c.index;
    Ok(out)
}

fn replay<T: Float>() {
    let r = common::replay::<T, _>("equilibrium_hp", |c| row::<T>(c, false));
    assert_eq!((r.rows, r.error_rows, r.x_rows), (44, 2, 0));
    let r = common::replay::<T, _>("equilibrium_sp", |c| row::<T>(c, true));
    assert_eq!((r.rows, r.error_rows, r.x_rows), (20, 2, 0));
}
#[test]
fn replay_f64() {
    replay::<f64>();
}
#[test]
fn replay_f32() {
    replay::<f32>();
}

#[test]
fn xyz_air_sp_f32() {
    let mut checked = 0;
    common::replay::<f32, _>("equilibrium_sp", |c| {
        let result = row::<f32>(c, true);
        if c.label == "xyz_air" {
            assert!(result.is_ok(), "{result:?}");
            checked += 1;
        }
        result
    });
    assert_eq!(checked, 10);
}

#[test]
fn cold_frozen_products_hp_f32() {
    let th: Vec<_> = SPECIES
        .iter()
        .map(|s| common::nasa7::<f32>(common::raw(s)))
        .collect();
    let f: Vec<_> = formula()
        .into_iter()
        .map(<f32 as Float>::from_f64)
        .collect();
    let system = System::new(&th, &f, &[2.0, 1.0]).unwrap();
    let h = mixture_h_r(&th, &[0.0, 0.0, 1.0, 0.0, 0.0, 0.0], 200.0).unwrap();
    let mut n = [0.0; 6];
    let mut work = vec![0.0; equilibrium_work_len(2, 6)];
    match equilibrium_hp(&system, h, 1.0, &Options::default(), &mut n, &mut work) {
        Ok(r) => assert!((200.0..=6000.0).contains(&r.t)),
        Err(Error::NoSolution { .. }) => (),
        other => panic!("{other:?}"),
    }
}

const SPECIES: [&str; 6] = ["X2", "Y2", "X2Y", "XY", "X", "Y"];

fn formula() -> Vec<f64> {
    let mut out = Vec::new();
    for element in ["X", "Y"] {
        for name in SPECIES {
            out.push(
                common::raw(name)
                    .formula
                    .iter()
                    .find(|(e, _)| e == element)
                    .map_or(0.0, |(_, k)| *k),
            );
        }
    }
    out
}

fn rel(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * a.abs().max(b.abs()), "{a} vs {b}");
}

/// Route P: target reached, flame temperature below the full-product value, round trip.
#[test]
fn route_p() {
    let th: Vec<_> = SPECIES
        .iter()
        .map(|n| common::nasa7(common::raw(n)))
        .collect();
    let f = formula();
    let system = System::new(&th, &f, &[2.0, 1.0]).unwrap();
    let mut work = vec![0.0; equilibrium_work_len(2, 6)];
    let options = Options::default();
    let mut n = [0.0; 6];
    let reactants = [2.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    let h_r = mixture_h_r(&th, &reactants, 298.15).unwrap();
    let r = equilibrium_hp(&system, h_r, 1.0, &options, &mut n, &mut work).unwrap();
    let scale = mixture_h_r(&th, &[0.0, 0.0, 2.0, 0.0, 0.0, 0.0], 3000.0)
        .unwrap()
        .abs();
    assert!((mixture_h_r(&th, &n, r.t).unwrap() - h_r).abs() <= 1e-9 * scale);
    let full = [0.0, 0.0, 2.0, 0.0, 0.0, 0.0];
    let t_full = temperature_from_enthalpy(&th, &full, h_r).unwrap();
    assert!(r.t < t_full, "{} vs {t_full}", r.t);

    let mut m = [0.0; 6];
    equilibrium_tp(&system, 3000.0, 1.0, &options, &mut m, &mut work).unwrap();
    let s_r = mixture_s_r(&th, &m, 3000.0, 1.0).unwrap();
    let mut k = [0.0; 6];
    let sp = equilibrium_sp(&system, s_r, 1.0, &options, &mut k, &mut work).unwrap();
    rel(sp.t, 3000.0, 1e-8);
    rel(mixture_s_r(&th, &k, sp.t, 1.0).unwrap(), s_r, 1e-9);
}
