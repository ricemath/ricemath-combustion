//! Fixture replays and conservation properties of the flame functions.

mod common;

use common::Case;
use ricemath_combustion::flame::{
    explosion_pressure_ratio, flame_temperature_hp, flame_temperature_uv, mixture_u_r,
};
use ricemath_combustion::{Error, Float, Nasa7, mixture_h_r};

/// Evaluate one fixture row, preserving its output index.
fn row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    if c.function == "explosion_pressure_ratio" {
        return Ok(vec![(
            "value".to_string(),
            explosion_pressure_ratio(
                &c.list::<T>("reactants"),
                c.num("t_reactants"),
                &c.list("products"),
                c.num("t_products"),
            )?,
        )]);
    }
    let sp: Vec<Nasa7<T>> = c.thermo();
    let (key, value) = match c.function.as_str() {
        "mixture_u_r" => ("value", mixture_u_r(&sp, &c.list("n"), c.num("t"))?),
        "flame_temperature_hp" => (
            "t",
            flame_temperature_hp(
                &sp,
                &c.list("reactants"),
                c.num("t_reactants"),
                &c.list("products"),
            )?,
        ),
        _ => (
            "t",
            flame_temperature_uv(
                &sp,
                &c.list("reactants"),
                c.num("t_reactants"),
                &c.list("products"),
            )?,
        ),
    };
    Ok(vec![(key.to_string(), value)])
}

/// Counts (rows, error rows, route X rows) for both types.
const COUNTS: [(&str, usize, usize, usize); 4] = [
    ("mixture_u_r", 9, 1, 0),
    ("flame_temperature_hp", 10, 2, 0),
    ("flame_temperature_uv", 9, 1, 0),
    ("explosion_pressure_ratio", 9, 1, 0),
];

#[test]
fn replay_f64() {
    for (name, rows, errors, x) in COUNTS {
        let r = common::replay::<f64, _>(name, row);
        assert_eq!((r.rows, r.error_rows, r.x_rows), (rows, errors, x));
    }
}

#[test]
fn replay_f32() {
    for (name, rows, errors, x) in COUNTS {
        let r = common::replay::<f32, _>(name, row);
        assert_eq!((r.rows, r.error_rows, r.x_rows), (rows, errors, x));
    }
}

/// Synthetic species for the balanced reaction 2 X2 + Y2 -> 2 X2Y.
fn species() -> Vec<Nasa7<f64>> {
    ["X2", "Y2", "X2Y"]
        .iter()
        .map(|name| common::nasa7(common::raw(name)))
        .collect()
}

#[test]
fn energy_conservation_and_hotter_flames() {
    let sp = species();
    for (reactants, products) in [
        ([2.0, 1.0, 0.0], [0.0, 0.0, 2.0]),
        ([2.0, 2.0, 0.0], [0.0, 1.0, 2.0]),
        ([2.0, 0.5, 0.0], [1.0, 0.0, 1.0]),
    ] {
        let mut previous = (0.0, 0.0);
        for t in [350.0, 600.0] {
            let hp = flame_temperature_hp(&sp, &reactants, t, &products).unwrap();
            let uv = flame_temperature_uv(&sp, &reactants, t, &products).unwrap();
            let h = mixture_h_r(&sp, &reactants, t).unwrap();
            let u = mixture_u_r(&sp, &reactants, t).unwrap();
            assert!((mixture_h_r(&sp, &products, hp).unwrap() - h).abs() <= 1e-9 * h.abs());
            assert!((mixture_u_r(&sp, &products, uv).unwrap() - u).abs() <= 1e-9 * u.abs());
            assert!(uv > hp);
            assert!(hp > previous.0 && uv > previous.1);
            previous = (hp, uv);
        }
    }
}

#[test]
fn internal_energy_operation_order() {
    let sp = species();
    let n = [0.3, 0.1, 1.7];
    for t in [350.0, 1800.0, 4200.0] {
        let total = n.iter().fold(0.0, |sum, &v| sum + v);
        let expected = mixture_h_r(&sp, &n, t).unwrap() - total * t;
        assert_eq!(
            mixture_u_r(&sp, &n, t).unwrap().to_bits(),
            expected.to_bits()
        );
    }
}

#[test]
fn validation_order_and_search_boundaries() {
    let sp = species();
    for solve in [flame_temperature_hp, flame_temperature_uv] {
        assert!(matches!(
            solve(&sp, &[], f64::NAN, &[]),
            Err(Error::InvalidInput {
                name: "reactants",
                ..
            })
        ));
        assert!(matches!(
            solve(&sp, &[2.0, 1.0, 0.0], 100.0, &[]),
            Err(Error::OutOfRange {
                name: "t_reactants"
            })
        ));
        assert!(matches!(
            solve(&sp, &[2.0, 1.0, 0.0], 300.0, &[]),
            Err(Error::InvalidInput {
                name: "products",
                ..
            })
        ));
        assert!(matches!(
            solve(&sp, &[0.0, 0.0, 2.0], 300.0, &[2.0, 1.0, 0.0]),
            Err(Error::NoSolution { .. })
        ));
        for t in [200.0_f64, 6000.0] {
            let back = solve(&sp, &[2.0, 1.0, 0.0], t, &[2.0, 1.0, 0.0]).unwrap();
            assert_eq!(back.to_bits(), t.to_bits());
        }
    }
    assert!(matches!(
        explosion_pressure_ratio(&[], 0.0, &[], 0.0),
        Err(Error::InvalidInput {
            name: "reactants",
            ..
        })
    ));
    assert!(matches!(
        explosion_pressure_ratio(&[1.0], 300.0, &[-1.0], 0.0),
        Err(Error::InvalidInput {
            name: "products",
            ..
        })
    ));
    assert!(matches!(
        explosion_pressure_ratio(&[1.0], 300.0, &[1.0], f64::NAN),
        Err(Error::InvalidInput {
            name: "t_products",
            ..
        })
    ));
}
