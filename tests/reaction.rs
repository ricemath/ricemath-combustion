//! Reaction fixture replays and independent stoichiometric and thermodynamic properties.

mod common;

use common::Case;
use ricemath_combustion::reaction::{
    element_totals, equivalence_ratio, reaction_h_r, reaction_ln_kp, stoichiometric_ratio,
};
use ricemath_combustion::{Error, Float, Nasa7};

fn row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    if c.function == "element_totals" {
        let elements = c.names("elements");
        let mut b = vec![T::ZERO; elements.len()];
        element_totals(&c.formula(), &c.list("n"), &mut b)?;
        return Ok(elements
            .iter()
            .zip(b)
            .map(|(e, v)| (format!("b:{e}"), v))
            .collect());
    }
    let value = if c.function == "stoichiometric_ratio" || c.function == "equivalence_ratio" {
        let (v, f, o) = (c.list("valence"), c.list("fuel"), c.list("oxidizer"));
        if c.function == "stoichiometric_ratio" {
            stoichiometric_ratio(&v, &f, &o)?
        } else {
            equivalence_ratio(&v, &f, &o, c.num("ratio"))?
        }
    } else {
        let sp: Vec<Nasa7<T>> = c.thermo();
        if c.function == "reaction_h_r" {
            reaction_h_r(&sp, &c.list("nu"), c.num("t"))?
        } else {
            reaction_ln_kp(&sp, &c.list("nu"), c.num("t"))?
        }
    };
    Ok(vec![("value".to_string(), value)])
}

const COUNTS: [(&str, usize, usize); 5] = [
    ("element_totals", 9, 2),
    ("stoichiometric_ratio", 12, 3),
    ("equivalence_ratio", 28, 1),
    ("reaction_h_r", 17, 1),
    ("reaction_ln_kp", 17, 1),
];

#[test]
fn replay_f64() {
    for (f, rows, errors) in COUNTS {
        let r = common::replay::<f64, _>(f, row);
        assert_eq!((r.rows, r.error_rows, r.x_rows), (rows, errors, 0), "{f}");
    }
}

#[test]
fn replay_f32() {
    for (f, rows, errors) in COUNTS {
        let r = common::replay::<f32, _>(f, row);
        assert_eq!((r.rows, r.error_rows, r.x_rows), (rows, errors, 0), "{f}");
    }
}

fn three() -> Vec<Nasa7<f64>> {
    ["X2", "Y2", "X2Y"]
        .iter()
        .map(|n| common::nasa7(common::raw(n)))
        .collect()
}

#[test]
fn reverse_reaction_and_van_t_hoff() {
    let sp = three();
    let nu = [-2.0, -1.0, 2.0];
    let reverse = nu.map(|v| -v);
    for t in [350.0, 1500.0, 4200.0] {
        let forward = reaction_ln_kp(&sp, &nu, t).unwrap();
        let back = reaction_ln_kp(&sp, &reverse, t).unwrap();
        assert!((forward + back).abs() < 1e-14);
    }
    let t = 1500.0;
    let dt = 0.01;
    let slope = (reaction_ln_kp(&sp, &nu, t + dt).unwrap()
        - reaction_ln_kp(&sp, &nu, t - dt).unwrap())
        / (2.0 * dt);
    let expected = reaction_h_r(&sp, &nu, t).unwrap() / (t * t);
    assert!((slope - expected).abs() <= 1e-6 * expected.abs());
}

#[test]
fn stoichiometric_equivalence_and_element_balance() {
    let (v, f, o) = ([1.0, -2.0, 0.0], [2.5, 0.25, 0.0], [0.1, 2.0, 7.52]);
    let ratio = stoichiometric_ratio(&v, &f, &o).unwrap();
    assert!((equivalence_ratio(&v, &f, &o, ratio).unwrap() - 1.0_f64).abs() <= 1e-15);
    let _sp = three();
    let formula: Vec<f64> = ["X", "Y"]
        .iter()
        .flat_map(|e| {
            ["X2", "Y2", "X2Y"].iter().map(move |s| {
                common::raw(s)
                    .formula
                    .iter()
                    .find(|(name, _)| name == e)
                    .map_or(0.0, |(_, n)| *n)
            })
        })
        .collect();
    let (mut reactants, mut products) = ([0.0; 2], [0.0; 2]);
    element_totals(&formula, &[2.0, 1.0, 0.0], &mut reactants).unwrap();
    element_totals(&formula, &[0.0, 0.0, 2.0], &mut products).unwrap();
    assert_eq!(reactants, products);
}

fn invalid_name<T: core::fmt::Debug>(result: Result<T, Error>, expected: &str) {
    assert!(matches!(result.unwrap_err(), Error::InvalidInput { name, .. } if name == expected));
}

#[test]
fn validation_order_and_empty_species() {
    invalid_name(element_totals(&[f64::NAN], &[-1.0], &mut []), "b");
    invalid_name(element_totals(&[f64::NAN], &[-1.0], &mut [0.0]), "n");
    invalid_name(element_totals(&[f64::NAN], &[1.0], &mut [0.0]), "formula");
    let mut b = [1.0; 2];
    element_totals::<f64>(&[], &[], &mut b).unwrap();
    assert_eq!(b, [0.0; 2]);
    invalid_name(stoichiometric_ratio(&[f64::NAN], &[], &[]), "fuel");
    invalid_name(stoichiometric_ratio(&[f64::NAN], &[0.0], &[]), "oxidizer");
    invalid_name(
        stoichiometric_ratio(&[f64::NAN], &[f64::NAN], &[f64::NAN]),
        "valence",
    );
    invalid_name(
        stoichiometric_ratio(&[1.0], &[f64::NAN], &[f64::NAN]),
        "fuel",
    );
    invalid_name(
        stoichiometric_ratio(&[1.0], &[1.0], &[f64::NAN]),
        "oxidizer",
    );
    assert!(matches!(
        equivalence_ratio(&[1.0], &[0.0], &[0.0], f64::NAN),
        Err(Error::NoSolution { .. })
    ));
    for bad in [f64::NAN, f64::INFINITY, 0.0, -1.0] {
        invalid_name(equivalence_ratio(&[1.0], &[1.0], &[-1.0], bad), "ratio");
    }
    let sp = three();
    for result in [
        reaction_h_r(&sp, &[f64::NAN; 3], 0.0),
        reaction_ln_kp(&sp, &[], 0.0),
    ] {
        invalid_name(result, "nu");
    }
    for result in [
        reaction_h_r(&sp, &[0.0; 3], 7000.0),
        reaction_ln_kp(&sp, &[0.0; 3], 7000.0),
    ] {
        assert!(matches!(result, Err(Error::OutOfRange { name: "t" })));
    }
}
