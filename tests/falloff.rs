//! Pressure-dependent falloff rate constants: Lindemann, Troe and SRI.
//!
//! Reference values: `tests/data/falloff.tsv`, made by `tests/data/gen_falloff.py` with mpmath
//! at 40 digits (formulas written apart from the crate).
use ricemath_combustion::falloff::{falloff_rate_lindemann, falloff_rate_sri, falloff_rate_troe};
use ricemath_combustion::{Error, Float};

fn number<T: Float>(s: &str) -> T {
    T::from_f64(s.parse::<f64>().unwrap())
}

fn replay<T: Float>(tolerance: f64) {
    let mut rows = 0;
    let text = include_str!("data/falloff.tsv");
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let [k0, kinf, m, t] = [f[1], f[2], f[3], f[4]].map(number::<T>);
        let p: Vec<T> = f[5].split(',').filter(|s| *s != "-").map(number).collect();
        let actual = match f[0] {
            "falloff_rate_lindemann" => falloff_rate_lindemann(k0, kinf, m),
            "falloff_rate_troe" => {
                falloff_rate_troe(k0, kinf, m, t, [p[0], p[1], p[2]], p.get(3).copied())
            }
            "falloff_rate_sri" => falloff_rate_sri(k0, kinf, m, t, [p[0], p[1], p[2], p[3], p[4]]),
            other => panic!("unknown method {other}"),
        };
        let value = actual.unwrap().to_f64();
        let expected: f64 = number(f[6]);
        assert!(
            (value - expected).abs() <= tolerance * expected.abs(),
            "{line}: {value}"
        );
        // Route X: numpy float64.
        let other: f64 = number(f[7]);
        assert!(
            (value - other).abs() <= tolerance * other.abs(),
            "{line}: {value}"
        );
        rows += 1;
    }
    assert_eq!(rows, 10);
}

#[test]
fn mpmath_reference_values_f64() {
    replay::<f64>(1e-13);
}

#[test]
fn mpmath_reference_values_f32() {
    replay::<f32>(5e-5);
}

// Route P: identities.
#[test]
fn identities() {
    // A broadening base of 1 (`a = 1`, `b = 0`, `c` small) leaves the Lindemann value.
    let k = falloff_rate_lindemann(1.5e3_f64, 2.0e6, 40.0).unwrap();
    let sri = falloff_rate_sri(1.5e3, 2.0e6, 40.0, 1000.0, [1.0, 0.0, 1e-3, 1.0, 0.0]).unwrap();
    assert!((sri - k).abs() <= 8.0 * f64::EPSILON * k);
    // The SRI value is proportional to `d`.
    let twice = falloff_rate_sri(1.5e3, 2.0e6, 40.0, 1000.0, [1.0, 0.0, 1e-3, 2.0, 0.0]).unwrap();
    assert!((twice - 2.0 * sri).abs() <= 8.0 * f64::EPSILON * twice);
    // A center factor below 1 lowers the value.
    let troe = falloff_rate_troe(1.5e3, 2.0e6, 40.0, 1000.0, [0.6, 100.0, 2000.0], None).unwrap();
    assert!(troe < k);
}

#[test]
fn limits() {
    let p = [0.6, 100.0, 2000.0];
    let s = [0.5, 200.0, 1000.0, 1.0, 0.0];
    assert_eq!(falloff_rate_lindemann(2.0_f64, 3.0, 0.0), Ok(0.0));
    assert_eq!(falloff_rate_troe(2.0, 3.0, 0.0, 1000.0, p, None), Ok(0.0));
    assert_eq!(falloff_rate_sri(2.0, 3.0, 0.0, 1000.0, s), Ok(0.0));
    // A very high pressure gives the high-pressure limit, without overflow.
    let k = falloff_rate_lindemann(1e300_f64, 7.0, 1e300).unwrap();
    assert!((k - 7.0).abs() < 1e-12);
}

fn name_of<T: core::fmt::Debug>(r: Result<T, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

#[test]
fn non_physical_inputs() {
    let p = [0.6, 100.0, 2000.0];
    let s = [0.5, 200.0, 1000.0, 1.0, 0.0];
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(name_of(falloff_rate_lindemann(bad, 1.0, 1.0)), "k0");
        assert_eq!(name_of(falloff_rate_lindemann(1.0, bad, 1.0)), "kinf");
        assert_eq!(name_of(falloff_rate_troe(1.0, 1.0, 1.0, bad, p, None)), "t");
        assert_eq!(name_of(falloff_rate_sri(1.0, 1.0, 1.0, bad, s)), "t");
        assert_eq!(
            name_of(falloff_rate_troe(
                1.0,
                1.0,
                1.0,
                900.0,
                [0.5, bad, 1.0],
                None
            )),
            "t3"
        );
        assert_eq!(
            name_of(falloff_rate_troe(
                1.0,
                1.0,
                1.0,
                900.0,
                [0.5, 1.0, bad],
                None
            )),
            "t1"
        );
        assert_eq!(
            name_of(falloff_rate_sri(
                1.0,
                1.0,
                1.0,
                900.0,
                [1.0, 1.0, bad, 1.0, 0.0]
            )),
            "c"
        );
        assert_eq!(
            name_of(falloff_rate_sri(
                1.0,
                1.0,
                1.0,
                900.0,
                [1.0, 1.0, 1.0, bad, 0.0]
            )),
            "d"
        );
    }
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(name_of(falloff_rate_lindemann(1.0, 1.0, bad)), "m");
    }
}

#[test]
fn non_physical_broadening_parameters() {
    let p = [0.6, 100.0, 2000.0];
    let nan = f64::NAN;
    assert_eq!(
        name_of(falloff_rate_troe(
            1.0,
            1.0,
            1.0,
            900.0,
            [nan, 1.0, 1.0],
            None
        )),
        "a"
    );
    assert_eq!(
        name_of(falloff_rate_troe(1.0, 1.0, 1.0, 900.0, p, Some(nan))),
        "t2"
    );
    for (params, name) in [
        ([nan, 1.0, 1.0, 1.0, 0.0], "a"),
        ([1.0, nan, 1.0, 1.0, 0.0], "b"),
        ([1.0, 1.0, 1.0, 1.0, nan], "e"),
        ([-9.0, 0.0, 1.0, 1.0, 0.0], "base"),
        ([1.0, 1.0, 1000.0, 1.0, 1000.0], "result"),
    ] {
        assert_eq!(
            name_of(falloff_rate_sri(1.0, 1.0, 1.0, 900.0, params)),
            name
        );
    }
    // A center broadening factor that is not positive has no logarithm.
    assert_eq!(
        name_of(falloff_rate_troe(
            1.0,
            1.0,
            1.0,
            900.0,
            [9.0, 1e4, 1.0],
            None
        )),
        "f_cent"
    );
}
