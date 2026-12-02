//! Reaction entropy, heat capacity, and concentration equilibrium validation.
use ricemath_combustion::reaction::{
    reaction_cp_r, reaction_h_r, reaction_ln_kc, reaction_ln_kp, reaction_s_r,
};
use ricemath_combustion::{Error, Float, Nasa7};

fn number<T: Float>(s: &str) -> T {
    T::from_f64(s.parse::<f64>().unwrap())
}
fn list<T: Float>(s: &str) -> Vec<T> {
    s.split(",").map(number).collect()
}
fn species<T: Float>(names: &str) -> Vec<Nasa7<T>> {
    names
        .split(",")
        .map(|name| {
            let fields: Vec<_> = include_str!("fixtures/species.tsv")
                .lines()
                .find(|l| l.starts_with(&format!("{name}\t")))
                .unwrap()
                .split("\t")
                .collect();
            let t = list::<T>(fields[4]);
            let (low, high) = fields[5].split_once("|").unwrap();
            Nasa7::new(
                t[0],
                t[1],
                t[2],
                list::<T>(low).try_into().unwrap(),
                list::<T>(high).try_into().unwrap(),
            )
            .unwrap()
        })
        .collect()
}
fn replay<T: Float>(text: &str) {
    let mut counts = [0; 3];
    for line in text.lines().filter(|l| !l.starts_with("#")).skip(1) {
        let f: Vec<_> = line.split("\t").collect();
        assert_eq!(f.len(), 12);
        let inputs: Vec<_> = f[3]
            .split(";")
            .map(|s| s.split_once("=").unwrap())
            .collect();
        let get = |name| inputs.iter().find(|(k, _)| *k == name).unwrap().1;
        let sp = species::<T>(get("species"));
        let nu = list::<T>(get("nu"));
        let t = number::<T>(get("t"));
        let result = match f[0] {
            "reaction_s_r" => reaction_s_r(&sp, &nu, t),
            "reaction_cp_r" => reaction_cp_r(&sp, &nu, t),
            "reaction_ln_kc" => reaction_ln_kc(&sp, &nu, t, number(get("p_ref"))),
            other => panic!("unknown function {other}"),
        };
        if f[5] != "-" {
            let error = match result.unwrap_err() {
                Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                Error::OutOfRange { name } => format!("OutOfRange:{name}"),
                other => panic!("unexpected error {other:?}"),
            };
            assert_eq!(error, f[5], "{line}");
            counts[1] += 1;
        } else {
            let actual = result.unwrap().to_f64();
            let oracle = f[6].parse::<f64>().unwrap();
            let bound =
                f[10].parse::<f64>().unwrap() * T::EPSILON.to_f64() * f[9].parse::<f64>().unwrap();
            assert!(
                (actual - oracle).abs() <= bound,
                "{line}: {actual}, bound {bound}"
            );
            if f[11] != "-" {
                let x = f[11].parse::<f64>().unwrap();
                assert!((actual - x).abs() <= bound, "route X: {line}");
                counts[2] += 1;
            }
            counts[0] += 1;
        }
    }
    assert_eq!(
        counts,
        [32, 7, if T::MANTISSA_DIGITS == 53 { 32 } else { 0 }]
    );
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/rxthermo.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/rxthermo_f32.tsv"));
}
#[test]
fn thermodynamic_identities() {
    for (names, nu) in [
        ("X2,Y2,X2Y", vec![-1.0, -0.5, 1.0]),
        ("X2,X", vec![-1.0, 2.0]),
        ("X2,X2Y,XY", vec![0.5, -1.0, 1.0]),
        ("Y2,Z2,ZY", vec![-0.5, -0.5, 1.0]),
    ] {
        let sp = species::<f64>(names);
        for t in [1000.0, 2500.0] {
            let h = reaction_h_r(&sp, &nu, t).unwrap() / t;
            let s = reaction_s_r(&sp, &nu, t).unwrap();
            let kp = reaction_ln_kp(&sp, &nu, t).unwrap();
            assert!((kp + h - s).abs() <= 1e-10 * (h.abs() + s.abs() + 1.0));
            if names == "Y2,Z2,ZY" {
                for p in [1e5, 101325.0] {
                    assert_eq!(
                        reaction_ln_kc(&sp, &nu, t, p).unwrap().to_bits(),
                        kp.to_bits()
                    );
                }
            }
        }
        let cp = reaction_cp_r(&sp, &nu, 1500.0).unwrap();
        let slope = (reaction_h_r(&sp, &nu, 1500.01).unwrap()
            - reaction_h_r(&sp, &nu, 1499.99).unwrap())
            / 0.02;
        assert!((slope - cp).abs() <= 1e-6 * (cp.abs() + 1.0));
    }
}
#[test]
fn validation_order_and_zero_coefficients() {
    let sp = species::<f64>("X2");
    for nu in [vec![], vec![f64::NAN], vec![f64::INFINITY]] {
        for r in [
            reaction_s_r(&sp, &nu, 0.0),
            reaction_cp_r(&sp, &nu, 0.0),
            reaction_ln_kc(&sp, &nu, 0.0, 0.0),
        ] {
            assert!(matches!(r, Err(Error::InvalidInput { name: "nu", .. })));
        }
    }
    for p in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            reaction_ln_kc(&sp, &[0.0], 0.0, p),
            Err(Error::InvalidInput { name: "p_ref", .. })
        ));
    }
    for t in [0.0, -1.0, f64::NAN, f64::INFINITY, 7000.0] {
        for r in [
            reaction_s_r(&sp, &[0.0], t),
            reaction_cp_r(&sp, &[0.0], t),
            reaction_ln_kc(&sp, &[0.0], t, 1e5),
        ] {
            assert!(matches!(
                r,
                Err(Error::InvalidInput { name: "t", .. } | Error::OutOfRange { name: "t" })
            ));
        }
    }
}
