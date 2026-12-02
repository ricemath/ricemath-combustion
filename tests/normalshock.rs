//! Normal-shock reference replay and physical properties for both float types.
use ricemath_combustion::rocket_gamma::{mach_from_shock_pressure_ratio as inverse, normal_shock};
use ricemath_combustion::{Error, Float};

fn replay<T: Float>(text: &str) {
    let mut counts = (0, 0, 0);
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        let g = T::from_f64(c[1].parse().unwrap());
        let input = T::from_f64(c[2].parse().unwrap());
        let actual = if c[0] == "normal_shock" {
            normal_shock(g, input).map(Vec::from)
        } else {
            inverse(g, input).map(|v| vec![v])
        };
        counts.0 += 1;
        if c[3] != "-" {
            assert!(matches!(actual, Err(Error::InvalidInput { name, .. }) if name == c[3]));
            counts.1 += 1;
            continue;
        }
        let actual = actual.unwrap();
        for (((y, o), scale), x) in actual
            .iter()
            .zip(c[4].split(','))
            .zip(c[5].split(','))
            .zip(c[6].split(','))
        {
            let oracle = o.parse::<f64>().unwrap();
            let bound = 32.0 * T::EPSILON.to_f64() * scale.parse::<f64>().unwrap();
            assert!(
                (y.to_f64() - oracle).abs() <= bound,
                "{line}: {y:?}, bound {bound}"
            );
            if x != "-" {
                assert!((x.parse::<f64>().unwrap() - oracle).abs() <= 1e-9 * oracle.abs());
                counts.2 += 1;
            }
        }
    }
    assert_eq!(
        (counts.0, counts.1),
        (if T::MANTISSA_DIGITS == 24 { 47 } else { 48 }, 12)
    );
    assert!(counts.2 >= 139);
}

fn properties<T: Float>() {
    let eps = T::EPSILON.to_f64();
    for gamma in [1.05, 1.2, 1.4, 5.0 / 3.0] {
        let g = T::from_f64(gamma);
        assert_eq!(normal_shock(g, T::ONE).unwrap(), [T::ONE; 5]);
        assert_eq!(inverse(g, T::ONE).unwrap(), T::ONE);
        let mut previous = T::ONE;
        for mach in [
            1.0 + eps,
            1.0 + 2.0_f64.powi(-20),
            1.01,
            1.1,
            2.0,
            5.0,
            20.0,
            1000.0,
        ] {
            let m = T::from_f64(mach);
            let [downstream, p, rho, temperature, stagnation] = normal_shock(g, m).unwrap();
            assert!(downstream < T::ONE && stagnation <= previous);
            previous = stagnation;
            assert!(
                (temperature.to_f64() - (p / rho).to_f64()).abs()
                    <= 8.0 * eps * temperature.to_f64()
            );
            assert!((inverse(g, p).unwrap().to_f64() - mach).abs() <= 64.0 * eps * mach);
        }
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, 1.0] {
        let g = T::from_f64(bad);
        assert!(matches!(
            normal_shock(g, T::NAN),
            Err(Error::InvalidInput { name: "gamma", .. })
        ));
        assert!(matches!(
            inverse(g, T::NAN),
            Err(Error::InvalidInput { name: "gamma", .. })
        ));
    }
}

#[test]
fn replay_and_properties_f64() {
    replay::<f64>(include_str!("data/normalshock.tsv"));
    properties::<f64>();
}

#[test]
fn replay_and_properties_f32() {
    replay::<f32>(include_str!("data/normalshock_f32.tsv"));
    properties::<f32>();
}
