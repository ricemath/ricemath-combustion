//! Generated heat-loss/preheat references and round-trip properties for both float types.

use ricemath_combustion::flame::{
    flame_temperature_hp, flame_temperature_hp_loss, preheat_temperature_hp,
};
use ricemath_combustion::{Error, Float, Nasa7};

fn numbers<T: Float>(text: &str) -> Vec<T> {
    text.split(',')
        .map(|v| T::from_f64(v.parse::<f64>().unwrap()))
        .collect()
}

fn species<T: Float>(names: &str) -> Vec<Nasa7<T>> {
    names
        .split(',')
        .map(|name| {
            let line = include_str!("fixtures/species.tsv")
                .lines()
                .find(|line| line.starts_with(&format!("{name}\t")))
                .unwrap();
            let fields: Vec<_> = line.split('\t').collect();
            let range = numbers::<T>(fields[4]);
            let mut coefficients = fields[5]
                .split('|')
                .map(|s| <[T; 7]>::try_from(numbers::<T>(s)).unwrap());
            Nasa7::new(
                range[0],
                range[1],
                range[2],
                coefficients.next().unwrap(),
                coefficients.next().unwrap(),
            )
            .unwrap()
        })
        .collect()
}

fn replay<T: Float>(text: &str, tolerance: f64) {
    let mut counts = (0, 0, 0);
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let columns: Vec<_> = line.split('\t').collect();
        let fields: Vec<_> = columns[3]
            .split(';')
            .map(|s| s.split_once('=').unwrap())
            .collect();
        let input = |key| fields.iter().find(|(k, _)| *k == key).unwrap().1;
        let num = |key| T::from_f64(input(key).parse::<f64>().unwrap());
        let sp = species::<T>(input("species"));
        let r = numbers::<T>(input("reactants"));
        let p = numbers::<T>(input("products"));
        let inverse = columns[0] == "preheat_temperature_hp";
        let actual = if inverse {
            preheat_temperature_hp(&sp, &r, &p, num("t_flame"))
        } else {
            flame_temperature_hp_loss(&sp, &r, num("t_reactants"), &p, num("heat_loss_r"))
        };
        counts.0 += 1;
        if columns[5] != "-" {
            let error = match actual.unwrap_err() {
                Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                Error::OutOfRange { name } => format!("OutOfRange:{name}"),
                Error::NoSolution { .. } => "NoSolution".to_owned(),
                other => format!("{other:?}"),
            };
            assert_eq!(error, columns[5], "{line}");
            counts.1 += 1;
            continue;
        }
        let y = actual.unwrap();
        let oracle = columns[6].parse::<f64>().unwrap();
        let bound = columns[10].parse::<f64>().unwrap()
            * T::EPSILON.to_f64()
            * columns[9].parse::<f64>().unwrap();
        assert!(
            (y.to_f64() - oracle).abs() <= bound,
            "{line}: {y:?}, bound {bound}"
        );
        let x = columns[11].parse::<f64>().unwrap();
        assert!((x - oracle).abs() <= 1e-6 * oracle.abs());
        counts.2 += 1;
        if inverse {
            let back = flame_temperature_hp(&sp, &r, y, &p).unwrap();
            let target = num("t_flame").to_f64();
            assert!((back.to_f64() - target).abs() <= tolerance * target);
        } else {
            let t = num("t_reactants");
            let adiabatic = flame_temperature_hp(&sp, &r, t, &p).unwrap();
            let zero = flame_temperature_hp_loss(&sp, &r, t, &p, T::ZERO).unwrap();
            assert_eq!(zero.to_f64().to_bits(), adiabatic.to_f64().to_bits());
            let more =
                flame_temperature_hp_loss(&sp, &r, t, &p, num("heat_loss_r") * T::from_f64(1.1))
                    .unwrap();
            assert!(more < y && y < zero);
        }
    }
    assert_eq!(counts, (15, 3, 12));
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/flameloss.tsv"), 1e-9);
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/flameloss_f32.tsv"), 1e-3);
}

#[test]
fn validation_and_boundaries() {
    let sp = species::<f64>("X2,Y2,X2Y");
    let r = [2.0, 1.0, 0.0];
    let p = [0.0, 0.0, 2.0];
    let invalid = |result, expected| {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
    };
    invalid(
        flame_temperature_hp_loss(&sp, &[], f64::NAN, &[], f64::NAN),
        "reactants",
    );
    invalid(
        flame_temperature_hp_loss(&sp, &r, f64::NAN, &[], f64::NAN),
        "t_reactants",
    );
    invalid(
        flame_temperature_hp_loss(&sp, &r, 300.0, &[], f64::NAN),
        "products",
    );
    invalid(preheat_temperature_hp(&sp, &[], &[], f64::NAN), "reactants");
    invalid(preheat_temperature_hp(&sp, &r, &[], f64::NAN), "products");
    invalid(preheat_temperature_hp(&sp, &r, &p, f64::NAN), "t_flame");
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        invalid(
            flame_temperature_hp_loss(&sp, &r, 300.0, &p, bad),
            "heat_loss_r",
        );
    }
    assert!(matches!(
        flame_temperature_hp_loss(&sp, &r, 300.0, &p, 1e9),
        Err(Error::NoSolution { .. })
    ));
    for t in [200.0, 6000.0] {
        assert_eq!(
            preheat_temperature_hp(&sp, &r, &r, t).unwrap().to_bits(),
            t.to_bits()
        );
    }
    let heated = flame_temperature_hp_loss(&sp, &r, 300.0, &p, -100.0).unwrap();
    assert!(heated > flame_temperature_hp(&sp, &r, 300.0, &p).unwrap());
}
