//! Closed-end reflected-shock references and conservation checks.
use ricemath_combustion::reflected_shock::reflected_shock;
use ricemath_combustion::{Error, Float};

fn properties<T: Float>() {
    let eps = T::EPSILON.to_f64();
    for gamma in [1.0001, 1.05, 1.2, 1.4, 5.0 / 3.0, 10.0] {
        let g = T::from_f64(gamma);
        assert_eq!(reflected_shock(g, T::ONE).unwrap(), [T::ONE; 4]);
        let weak = reflected_shock(g, T::ONE + T::EPSILON).unwrap();
        for value in weak {
            assert!((value.to_f64() - 1.0).abs() <= 32.0 * eps);
        }
        for mach in [1.001, 1.1, 2.0, 5.0, 20.0, 1000.0] {
            let m = T::from_f64(mach);
            let [mr, p, rho, t] = reflected_shock(g, m).unwrap().map(Float::to_f64);
            let gamma = g.to_f64();
            let mach = m.to_f64();
            let incident = ricemath_combustion::rocket_gamma::normal_shock(g, m)
                .unwrap()
                .map(Float::to_f64);
            // Units a1 = 1: incident gas velocity, then normalize by a2.
            let v = mach * (1.0 - 1.0 / incident[2]) / incident[3].sqrt();
            let s = mr - v;
            assert!(mr > 1.0 && s > 0.0 && p > 1.0 && rho > 1.0 && t > 1.0);
            assert!((rho * s - mr).abs() <= 128.0 * eps * rho * mr);
            assert!(
                (p / gamma + rho * s * s - (1.0 / gamma + mr * mr)).abs()
                    <= 128.0 * eps * rho * mr * mr
            );
            let energy = 1.0 / (gamma - 1.0) + mr * mr / 2.0;
            assert!((t / (gamma - 1.0) + s * s / 2.0 - energy).abs() <= 128.0 * eps * energy);
            assert!((t - p / rho).abs() <= 8.0 * eps * t);
        }
    }
}

fn invalid<T: Float>() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, 0.0, 1.0] {
        assert!(matches!(
            reflected_shock(T::from_f64(bad), T::NAN),
            Err(Error::InvalidInput { name: "gamma", .. })
        ));
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, 0.0, 0.99] {
        assert!(matches!(
            reflected_shock(T::from_f64(1.4), T::from_f64(bad)),
            Err(Error::InvalidInput { name: "mach", .. })
        ));
    }
    for g in [T::ONE + T::EPSILON, T::MAX] {
        let result = reflected_shock(g, T::MAX).unwrap();
        assert!(result.iter().all(|v| v.is_finite() && *v >= T::ONE));
    }
}

#[test]
fn conservation_and_limits_f64() {
    properties::<f64>();
    invalid::<f64>();
}

#[test]
fn conservation_and_limits_f32() {
    properties::<f32>();
    invalid::<f32>();
}

fn replay<T: Float>(text: &str) {
    let mut rows = 0;
    let mut independent = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 7);
        let g = T::from_f64(c[1].parse().unwrap());
        let m = T::from_f64(c[2].parse().unwrap());
        let actual = reflected_shock(g, m).unwrap();
        let columns = c[3]
            .split(',')
            .zip(c[4].split(','))
            .zip(c[5].split(','))
            .zip(c[6].split(','));
        for (y, (((o, scale), s), x)) in actual.iter().zip(columns) {
            let oracle = o.parse::<f64>().unwrap();
            let bound = 32.0 * T::EPSILON.to_f64() * scale.parse::<f64>().unwrap();
            assert!(
                (y.to_f64() - oracle).abs() <= bound,
                "{line}: {y:?}, bound {bound}"
            );
            assert!((s.parse::<f64>().unwrap() - oracle).abs() <= f64::EPSILON * oracle);
            if x != "-" {
                assert!((x.parse::<f64>().unwrap() - oracle).abs() <= 1e-9 * oracle);
                independent += 1;
            }
        }
        rows += 1;
    }
    assert_eq!(rows, 48);
    assert!(independent >= 180);
}

#[test]
fn independent_references_f64() {
    replay::<f64>(include_str!("data/reflected_shock.tsv"));
}

#[test]
fn independent_references_f32() {
    replay::<f32>(include_str!("data/reflected_shock_f32.tsv"));
}
