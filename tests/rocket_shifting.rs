//! Shifting-equilibrium rocket fixtures and independent expansion properties.
mod common;

use common::Case;
use ricemath_combustion::equilibrium_hs::{equilibrium_hp, equilibrium_sp};
use ricemath_combustion::equilibrium_tp::equilibrium_work_len;
use ricemath_combustion::rocket_frozen::rocket_frozen;
use ricemath_combustion::rocket_shifting::rocket_shifting;
use ricemath_combustion::{Error, Float, Options, System, mixture_h_r, mixture_s_r};

fn row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let thermo = c.thermo::<T>();
    let formula = c.formula();
    let b = c.list("b");
    let system = System::new(&thermo, &formula, &b)?;
    let mut n = vec![T::ZERO; system.species()];
    let mut work = vec![T::ZERO; equilibrium_work_len(system.elements(), system.species())];
    let r = rocket_shifting(
        &system,
        &c.list("molar_mass"),
        c.num("h_r"),
        c.num("pc_ratio"),
        c.num("pc_pe"),
        &Options::default(),
        &mut n,
        &mut work,
    )?;
    Ok([
        ("t_chamber", r.t_chamber),
        ("t_throat", r.t_throat),
        ("pt_pc", r.pt_pc),
        ("t_exit", r.t_exit),
        ("velocity_exit", r.velocity_exit),
        ("area_ratio", r.area_ratio),
        ("cstar", r.cstar),
        ("cf", r.cf),
        ("isp_vacuum", r.isp_vacuum),
    ]
    .into_iter()
    .map(|(k, v)| (k.into(), v))
    .collect())
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("rocket_shifting", row);
    assert_eq!((r.rows, r.error_rows, r.x_rows), (29, 2, 0));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("rocket_shifting", row);
    assert_eq!((r.rows, r.error_rows, r.x_rows), (20, 2, 0));
}

/// Given reactants, shifting expansion shares the HP chamber and retains the SP exit moles.
#[test]
fn chamber_and_isentropic_exit() {
    let raw: Vec<_> = ["X2", "Y2", "X2Y", "XY", "X", "Y"]
        .into_iter()
        .map(common::raw)
        .collect();
    let thermo: Vec<_> = raw.iter().map(|r| common::nasa7::<f64>(r)).collect();
    let mass: Vec<_> = raw.iter().map(|r| r.molar_mass).collect();
    let formula: Vec<_> = ["X", "Y"]
        .into_iter()
        .flat_map(|element| {
            raw.iter().map(move |r| {
                r.formula
                    .iter()
                    .find(|(e, _)| e == element)
                    .map_or(0.0, |(_, k)| *k)
            })
        })
        .collect();
    let b = [2.0, 1.0];
    let system = System::new(&thermo, &formula, &b).unwrap();
    let h_r = mixture_h_r(&thermo, &[2.0, 1.0, 0.0, 0.0, 0.0, 0.0], 298.15).unwrap();
    let options = Options::default();
    let mut n = [0.0; 6];
    let mut work = vec![0.0; equilibrium_work_len(2, 6)];
    let chamber = equilibrium_hp(&system, h_r, 1.0, &options, &mut n, &mut work).unwrap();
    let chamber_n = n;
    let entropy = mixture_s_r(&thermo, &n, chamber.t, 1.0).unwrap();
    // Start the rocket cold, exactly as the independent HP chamber calculation did.
    n.fill(0.0);
    let r = rocket_shifting(&system, &mass, h_r, 1.0, 10.0, &options, &mut n, &mut work).unwrap();
    assert!((r.t_chamber / chamber.t - 1.0).abs() <= 1e-12);
    let frozen = rocket_frozen(&thermo, &chamber_n, &mass, chamber.t, 10.0).unwrap();
    assert!(r.velocity_exit > frozen.velocity_exit);
    assert!((r.cf / (r.velocity_exit / r.cstar) - 1.0).abs() <= 1e-14);
    for (atoms, target) in formula.chunks_exact(6).zip(b) {
        let total: f64 = atoms.iter().zip(n).map(|(a, n)| a * n).sum();
        assert!((total - target).abs() <= 1e-10);
    }
    assert!(n.iter().zip(chamber_n).any(|(a, b)| (a - b).abs() > 1e-6));
    assert!((mixture_s_r(&thermo, &n, r.t_exit, 0.1).unwrap() - entropy).abs() < 1e-9);
    let mut exit_n = chamber_n;
    let exit = equilibrium_sp(&system, entropy, 0.1, &options, &mut exit_n, &mut work).unwrap();
    assert!((r.t_exit / exit.t - 1.0).abs() < 1e-10);
    for (a, b) in n.into_iter().zip(exit_n) {
        assert!((a - b).abs() < 1e-10);
    }
}

/// Given overlapping invalid inputs, checks return the first prescribed error.
#[test]
fn validation_order_and_domains() {
    let thermo = [common::nasa7::<f64>(common::raw("X2"))];
    let system = System::new(&thermo, &[2.0], &[2.0]).unwrap();
    let len = equilibrium_work_len(1, 1);
    let mut work = vec![0.0; len];
    let options = Options::default();
    let mut bad = options;
    bad.tol = 0.0;
    let mut check = |m: &[f64], h, pc, ratio, opts: &Options<f64>, n: &mut [f64], w| {
        let result = rocket_shifting(&system, m, h, pc, ratio, opts, n, &mut work[..w]);
        match result {
            Err(Error::InvalidInput { name, .. }) => name,
            other => panic!("expected invalid input, got {other:?}"),
        }
    };
    for m in [
        &[][..],
        &[0.0],
        &[-1.0],
        &[f64::NAN],
        &[f64::INFINITY],
        &[1.0, 1.0],
    ] {
        assert_eq!(
            check(m, f64::NAN, f64::NAN, f64::NAN, &bad, &mut [], 0),
            "molar_mass"
        );
    }
    assert_eq!(
        check(&[0.028], f64::NAN, f64::NAN, f64::NAN, &bad, &mut [], 0),
        "h_r"
    );
    for pc in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            check(&[0.028], 0.0, pc, f64::NAN, &bad, &mut [], 0),
            "pc_ratio"
        );
    }
    for ratio in [0.0, 1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(check(&[0.028], 0.0, 1.0, ratio, &bad, &mut [], 0), "pc_pe");
    }
    assert_eq!(check(&[0.028], 0.0, 1.0, 10.0, &bad, &mut [], 0), "tol");
    bad = options;
    bad.max_iter = 0;
    assert_eq!(
        check(&[0.028], 0.0, 1.0, 10.0, &bad, &mut [], 0),
        "max_iter"
    );
    assert_eq!(check(&[0.028], 0.0, 1.0, 10.0, &options, &mut [], 0), "n");
    assert_eq!(
        check(&[0.028], 0.0, 1.0, 10.0, &options, &mut [0.0], len - 1),
        "work"
    );
}

/// Given a valid chamber, an exit above the throat is rejected; unreachable enthalpy propagates.
#[test]
fn throat_constraint_and_unsolvable_chamber() {
    let thermo = [common::nasa7::<f64>(common::raw("X2"))];
    let system = System::new(&thermo, &[2.0], &[2.0]).unwrap();
    let mut n = [0.0];
    let mut work = vec![0.0; equilibrium_work_len(1, 1)];
    let options = Options::default();
    let h = mixture_h_r(&thermo, &[1.0], 3000.0).unwrap();
    assert!(matches!(
        rocket_shifting(&system, &[0.028], h, 1.0, 1.01, &options, &mut n, &mut work),
        Err(Error::InvalidInput { name: "pc_pe", .. })
    ));
    assert!(matches!(
        rocket_shifting(
            &system,
            &[0.028],
            -1e20,
            1.0,
            10.0,
            &options,
            &mut n,
            &mut work
        ),
        Err(Error::NoSolution { .. })
    ));
}
