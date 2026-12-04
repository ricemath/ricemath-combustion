//! Mutation coverage for the work-length check of `rocket_shifting`.
mod common;

use common::Case;
use ricemath_combustion::equilibrium_tp::equilibrium_work_len;
use ricemath_combustion::rocket_shifting::rocket_shifting;
use ricemath_combustion::{Error, Float, Options, System};

/// Runs a fixture row with a work slice longer than the minimum.
fn row_long_work<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let thermo = c.thermo::<T>();
    let formula = c.formula();
    let b = c.list("b");
    let system = System::new(&thermo, &formula, &b)?;
    let mut n = vec![T::ZERO; system.species()];
    let need = equilibrium_work_len(system.elements(), system.species());
    let mut work = vec![T::ZERO; need + 7];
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

/// Given a work slice longer than `equilibrium_work_len`, when the rocket runs, then it is accepted
/// and the fixture results are unchanged.
#[test]
fn longer_work_slice_is_accepted() {
    let r = common::replay::<f64, _>("rocket_shifting", row_long_work);
    assert_eq!((r.rows, r.error_rows, r.x_rows), (29, 2, 0));
}
