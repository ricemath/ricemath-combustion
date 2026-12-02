//! One-gamma Chapman-Jouguet references (both float types) and properties of route P.

use ricemath_combustion::flame::cj_detonation;
use ricemath_combustion::{Error, Float};

fn replay<T: Float>(text: &str) {
    let eps = T::EPSILON.to_f64();
    let (mut values, mut errors) = (0, 0);
    let mut state: Vec<f64> = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        let f: Vec<f64> = c[3]
            .split(';')
            .map(|s| s.split_once('=').unwrap().1.parse().unwrap())
            .collect();
        let result = cj_detonation(T::from_f64(f[0]), T::from_f64(f[1]));
        if c[5] != "-" {
            let name = match result.unwrap_err() {
                Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                other => format!("{other:?}"),
            };
            assert_eq!(name, c[5], "{line}");
            errors += 1;
            continue;
        }
        let y = result.unwrap();
        let i = ["m", "p", "rho", "t"]
            .iter()
            .position(|n| *n == c[4])
            .unwrap();
        let o: f64 = c[6].parse().unwrap();
        let bound = c[10].parse::<f64>().unwrap() * eps * c[9].parse::<f64>().unwrap();
        let yi = y.get(i).unwrap().to_f64();
        assert!((yi - o).abs() <= bound, "{line}: {yi:?}");
        if c[11] != "-" {
            let x: f64 = c[11].parse().unwrap();
            assert!((x - o).abs() <= 1e-8 * o.abs());
        }
        values += 1;
        state.push(yi);
        if i == 3 {
            // route P: the temperature ratio is the pressure ratio over the density ratio
            let t = state[state.len() - 1];
            let ratio = state[state.len() - 3] / state[state.len() - 2];
            assert!((t - ratio).abs() <= 8.0 * eps * t, "{line}");
            if f[1] > 0.0 {
                assert!(
                    state[state.len() - 3] > 1.0 && state[state.len() - 2] > 1.0,
                    "{line}"
                );
            } else {
                assert!(
                    state[state.len() - 4..]
                        .iter()
                        .all(|v| v.to_bits() == 1.0_f64.to_bits()),
                    "{line}"
                );
            }
            state.clear();
        }
    }
    assert_eq!((values, errors), (72, 4));
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/cjdetonation.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/cjdetonation_f32.tsv"));
}

#[test]
fn zero_heat_and_monotone_in_heat() {
    for gamma in [1.1_f64, 1.2, 1.4] {
        assert!(
            cj_detonation(gamma, 0.0)
                .unwrap()
                .iter()
                .all(|v| v.to_bits() == 1.0_f64.to_bits())
        );
        let mut last = [1.0_f64; 2];
        for q in [1e-8, 1.0, 10.0, 30.0, 100.0] {
            let v = cj_detonation(gamma, q).unwrap();
            assert!(v[0] > last[0] && v[1] > last[1]);
            assert!(v[1] > 1.0 && v[2] > 1.0);
            last = [v[0], v[1]];
        }
    }
}

#[test]
fn input_checks_in_order() {
    let name = |r: Result<[f64; 4], Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "none",
    };
    assert_eq!(name(cj_detonation(f64::NAN, f64::NAN)), "gamma");
    assert_eq!(name(cj_detonation(1.0, 1.0)), "gamma");
    assert_eq!(name(cj_detonation(f64::INFINITY, 1.0)), "gamma");
    assert_eq!(name(cj_detonation(1.4, -1e-300)), "q_rt");
    assert_eq!(name(cj_detonation(1.4, f64::NAN)), "q_rt");
    assert!(matches!(
        cj_detonation(1.4, f64::MAX),
        Err(Error::NoSolution { .. })
    ));
}
