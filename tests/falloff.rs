//! Pressure-dependent falloff rate constants: Lindemann, Troe and SRI.
//!
//! Reference values: `tests/data/falloff.tsv`, made by `tests/data/gen_falloff.py` with mpmath
//! at 40 digits (formulas written apart from the crate).
use ricemath_combustion::falloff::{
    falloff_rate_lindemann as lind, falloff_rate_sri as sri, falloff_rate_troe as troe,
};
use ricemath_combustion::{Error, Float};

const P: [f64; 3] = [0.6, 100.0, 2000.0];
const S: [f64; 5] = [0.5, 200.0, 1000.0, 1.0, 0.0];

fn number<T: Float>(s: &str) -> T {
    T::from_f64(s.parse::<f64>().unwrap())
}

// Each row is compared with route O (mpmath) and route X (numpy float64).
fn replay<T: Float>(tolerance: f64) {
    let mut rows = 0;
    let text = include_str!("data/falloff.tsv");
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let [k0, kinf, m, t] = [f[1], f[2], f[3], f[4]].map(number::<T>);
        let p: Vec<T> = f[5].split(',').filter(|s| *s != "-").map(number).collect();
        let actual = match f[0] {
            "falloff_rate_lindemann" => lind(k0, kinf, m),
            "falloff_rate_troe" => troe(k0, kinf, m, t, [p[0], p[1], p[2]], p.get(3).copied()),
            "falloff_rate_sri" => sri(k0, kinf, m, t, p.try_into().unwrap()),
            other => panic!("unknown method {other}"),
        };
        let value = actual.unwrap().to_f64();
        for expected in [f[6], f[7]].map(number::<f64>) {
            let error = (value - expected).abs();
            assert!(error <= tolerance * expected.abs(), "{line}: {value}");
        }
        rows += 1;
    }
    assert_eq!(rows, 10);
}

#[test]
fn reference_values() {
    replay::<f64>(1e-13);
    replay::<f32>(5e-5);
}

// Route P: identities and limits.
#[test]
fn identities_and_limits() {
    let k = lind(1.5e3, 2.0e6, 40.0).unwrap();
    let with = |d| sri(1.5e3, 2.0e6, 40.0, 1000.0, [1.0, 0.0, 1e-3, d, 0.0]).unwrap();
    // A broadening base of 1 leaves the Lindemann value; the SRI value is proportional to `d`.
    assert!((with(1.0) - k).abs() <= 8.0 * f64::EPSILON * k);
    assert!((with(2.0) - 2.0 * k).abs() <= 16.0 * f64::EPSILON * k);
    // A center factor below 1 lowers the value.
    assert!(troe(1.5e3, 2.0e6, 40.0, 1000.0, P, None).unwrap() < k);
    assert_eq!(lind(2.0, 3.0, 0.0), Ok(0.0));
    assert_eq!(troe(2.0, 3.0, 0.0, 1000.0, P, None), Ok(0.0));
    assert_eq!(sri(2.0, 3.0, 0.0, 1000.0, S), Ok(0.0));
    // A very high pressure gives the high-pressure limit, without overflow.
    assert!((lind(1e300, 7.0, 1e300).unwrap() - 7.0).abs() < 1e-12);
}

fn name_of(r: Result<f64, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

#[test]
fn non_physical_inputs() {
    let troe_of = |t, p, t2| name_of(troe(1.0, 1.0, 1.0, t, p, t2));
    let sri_of = |t, s| name_of(sri(1.0, 1.0, 1.0, t, s));
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(name_of(lind(bad, 1.0, 1.0)), "k0");
        assert_eq!(name_of(lind(1.0, bad, 1.0)), "kinf");
        assert_eq!(troe_of(bad, P, None), "t");
        assert_eq!(sri_of(bad, S), "t");
        assert_eq!(troe_of(900.0, [0.5, bad, 1.0], None), "t3");
        assert_eq!(troe_of(900.0, [0.5, 1.0, bad], None), "t1");
        assert_eq!(sri_of(900.0, [1.0, 1.0, bad, 1.0, 0.0]), "c");
        assert_eq!(sri_of(900.0, [1.0, 1.0, 1.0, bad, 0.0]), "d");
    }
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(name_of(lind(1.0, 1.0, bad)), "m");
    }
    let nan = f64::NAN;
    assert_eq!(troe_of(900.0, [nan, 1.0, 1.0], None), "a");
    assert_eq!(troe_of(900.0, P, Some(nan)), "t2");
    // A center broadening factor that is not positive has no logarithm.
    assert_eq!(troe_of(900.0, [9.0, 1e4, 1.0], None), "f_cent");
    for (s, name) in [
        ([nan, 1.0, 1.0, 1.0, 0.0], "a"),
        ([1.0, nan, 1.0, 1.0, 0.0], "b"),
        ([1.0, 1.0, 1.0, 1.0, nan], "e"),
        ([-9.0, 0.0, 1.0, 1.0, 0.0], "base"),
        ([1.0, 1.0, 1000.0, 1.0, 1000.0], "result"),
    ] {
        assert_eq!(sri_of(900.0, s), name);
    }
}
