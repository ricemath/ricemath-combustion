//! Frozen rocket fixture replay and independent flow properties.
mod common;

use common::Case;
use ricemath_combustion::rocket_frozen::{frozen_gamma, frozen_sound_speed, rocket_frozen};
use ricemath_combustion::{Error, Float, GAS_CONSTANT, Nasa7, mixture_h_r};

fn row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let sp = c.thermo::<T>();
    let n = c.list("n");
    if c.function == "frozen_gamma" {
        return Ok(vec![("value".into(), frozen_gamma(&sp, &n, c.num("t"))?)]);
    }
    let mass = c.list("molar_mass");
    if c.function == "frozen_sound_speed" {
        return Ok(vec![(
            "value".into(),
            frozen_sound_speed(&sp, &n, &mass, c.num("t"))?,
        )]);
    }
    let r = rocket_frozen(&sp, &n, &mass, c.num("t_c"), c.num("pc_pe"))?;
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

const COUNTS: [(&str, usize, usize); 3] = [
    ("frozen_gamma", 6, 0),
    ("frozen_sound_speed", 7, 1),
    ("rocket_frozen", 56, 2),
];

#[test]
fn replay_f64() {
    for (name, rows, errors) in COUNTS {
        let r = common::replay::<f64, _>(name, row);
        assert_eq!((r.rows, r.error_rows, r.x_rows), (rows, errors, 0));
    }
}

#[test]
fn replay_f32() {
    for (name, rows, errors) in COUNTS {
        let r = common::replay::<f32, _>(name, row);
        assert_eq!((r.rows, r.error_rows, r.x_rows), (rows, errors, 0));
    }
}

fn mixture() -> (Vec<Nasa7<f64>>, Vec<f64>) {
    let raw: Vec<_> = ["X2", "Y2", "X2Y", "XY", "X", "Y"]
        .into_iter()
        .map(common::raw)
        .collect();
    (
        raw.iter().map(|r| common::nasa7(r)).collect(),
        raw.iter().map(|r| r.molar_mass).collect(),
    )
}

/// Given a frozen mixture, expansion reaches a sonic throat and accelerates at lower pressure.
#[test]
fn sonic_throat_and_expansion() {
    let (sp, mass) = mixture();
    let n = [0.4, 0.2, 1.5, 0.3, 0.2, 0.1];
    let m: f64 = n.iter().zip(&mass).map(|(n, m)| n * m).sum();
    for t in [2400.0, 3500.0] {
        let a = rocket_frozen(&sp, &n, &mass, t, 10.0).unwrap();
        let b = rocket_frozen(&sp, &n, &mass, t, 100.0).unwrap();
        let dh = mixture_h_r(&sp, &n, t).unwrap() - mixture_h_r(&sp, &n, a.t_throat).unwrap();
        let u = (2.0 * GAS_CONSTANT * dh / m).sqrt();
        let sound = frozen_sound_speed(&sp, &n, &mass, a.t_throat).unwrap();
        assert!((u / sound - 1.0).abs() < 1e-5);
        assert!((a.cf / (a.velocity_exit / a.cstar) - 1.0).abs() < 1e-14);
        assert!(b.velocity_exit > a.velocity_exit);
        assert!(b.area_ratio > a.area_ratio);
    }
}

/// Given overlapping invalid inputs, the first failed check determines the error name.
#[test]
fn validation_order_and_domains() {
    let (sp, mass) = mixture();
    let n = [1.0; 6];
    let bad = |name| Error::OutOfRange { name };
    assert!(matches!(
        rocket_frozen(&sp, &[], &[], f64::NAN, f64::NAN),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        rocket_frozen(&sp, &n, &[], f64::NAN, f64::NAN),
        Err(Error::InvalidInput {
            name: "molar_mass",
            ..
        })
    ));
    assert!(matches!(
        rocket_frozen(&sp, &n, &mass, f64::NAN, f64::NAN),
        Err(Error::InvalidInput { name: "t_c", .. })
    ));
    assert_eq!(
        rocket_frozen(&sp, &n, &mass, 100.0, f64::NAN),
        Err(bad("t_c"))
    );
    for ratio in [0.0, 1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            rocket_frozen(&sp, &n, &mass, 3000.0, ratio),
            Err(Error::InvalidInput { name: "pc_pe", .. })
        ));
    }
    assert_eq!(frozen_sound_speed(&sp, &n, &[], 100.0), Err(bad("t")));
    for value in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let mut invalid_mass = mass.clone();
        invalid_mass[0] = value;
        assert!(matches!(
            frozen_sound_speed(&sp, &n, &invalid_mass, 3000.0),
            Err(Error::InvalidInput {
                name: "molar_mass",
                ..
            })
        ));
    }
}
