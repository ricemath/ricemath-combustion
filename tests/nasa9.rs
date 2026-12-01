//! NASA9 fixture replay and independent polynomial properties.
mod common;

use common::Case;
use ricemath_combustion::nasa9::Nasa9;
use ricemath_combustion::{Error, Float, Thermo};

fn data<T: Float>(r: &common::Raw) -> (Vec<T>, Vec<[T; 9]>) {
    let bounds = r.t.iter().map(|&v| T::from_f64(v)).collect();
    let coefficients = r
        .coef
        .iter()
        .map(|row| {
            let mut a = [T::ZERO; 9];
            for (x, &y) in a.iter_mut().zip(row) {
                *x = T::from_f64(y);
            }
            a
        })
        .collect();
    (bounds, coefficients)
}

fn nasa9<T: Float>(r: &common::Raw) -> Result<Nasa9<T>, Error> {
    let (bounds, coefficients) = data(r);
    Nasa9::new(&bounds, &coefficients)
}

fn row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let sp: Nasa9<T> = nasa9(common::raw(c.text("species")))?;
    let t = c.num::<T>("t");
    let v = match c.function.as_str() {
        "nasa9_cp_r" => sp.cp_r(t)?,
        "nasa9_h_rt" => sp.h_rt(t)?,
        "nasa9_s_r" => sp.s_r(t)?,
        _ => sp.g_rt(t)?,
    };
    Ok(vec![("value".to_string(), v)])
}

fn new_row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let (mut bounds, mut coefficients) = data(common::raw(c.text("species")));
    match c.variant.as_str() {
        "no_interval" => {
            coefficients.clear();
            bounds.truncate(1);
        }
        "four_intervals" => {
            coefficients.resize(4, [T::ZERO; 9]);
            bounds = [1.0, 2.0, 3.0, 4.0, 5.0].map(T::from_f64).to_vec();
        }
        "bounds_not_rising" => bounds[1] = bounds[0],
        "t_low_zero" => bounds[0] = T::ZERO,
        "coefficient_nan" => coefficients[0][0] = T::NAN,
        other => panic!("unknown variant {other}"),
    }
    Nasa9::new(&bounds, &coefficients).map(|_| Vec::new())
}

fn replay<T: Float>() {
    for f in ["nasa9_cp_r", "nasa9_h_rt", "nasa9_s_r", "nasa9_g_rt"] {
        let r = common::replay::<T, _>(f, row);
        assert_eq!((r.rows, r.error_rows, r.x_rows), (21, 4, 0), "{f}");
    }
    let r = common::replay::<T, _>("nasa9_new", new_row);
    assert_eq!((r.rows, r.error_rows, r.x_rows), (5, 5, 0));
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

#[test]
fn derivatives() {
    let raw = common::raw("N9A");
    let sp: Nasa9<f64> = nasa9(raw).unwrap();
    for bounds in raw.t.windows(2) {
        for fraction in [0.25, 0.5, 0.75] {
            let t = bounds[0] + fraction * (bounds[1] - bounds[0]);
            let d = 1e-3;
            let dh =
                ((t + d) * sp.h_rt(t + d).unwrap() - (t - d) * sp.h_rt(t - d).unwrap()) / (2.0 * d);
            let ds = (sp.s_r(t + d).unwrap() - sp.s_r(t - d).unwrap()) / (2.0 * d);
            let cp = sp.cp_r(t).unwrap();
            assert!((dh - cp).abs() <= 1e-6 * cp.abs(), "{t}: {dh} {cp}");
            assert!(
                (ds - cp / t).abs() <= 1e-6 * (cp / t).abs(),
                "{t}: {ds} {cp}"
            );
        }
    }
}

#[test]
fn continuity_and_gibbs_identity() {
    for name in ["N9A", "N9B"] {
        let (bounds, coefficients) = data::<f64>(common::raw(name));
        let sp = Nasa9::new(&bounds, &coefficients).unwrap();
        for i in 1..coefficients.len() {
            let lower = Nasa9::new(&bounds[i - 1..=i], &coefficients[i - 1..i]).unwrap();
            let upper = Nasa9::new(&bounds[i..=i + 1], &coefficients[i..=i]).unwrap();
            let a = lower.cp_r(bounds[i]).unwrap();
            let b = upper.cp_r(bounds[i]).unwrap();
            assert!((a - b).abs() <= 1e-6 * a.abs(), "{name} {}", bounds[i]);
            assert_eq!(sp.cp_r(bounds[i]), Ok(a));
        }
        for interval in bounds.windows(2) {
            for t in [
                interval[0],
                interval[0] + (interval[1] - interval[0]) * 0.5,
                interval[1],
            ] {
                let expected = sp.h_rt(t).unwrap() - sp.s_r(t).unwrap();
                assert!((sp.g_rt(t).unwrap() - expected).abs() <= 1e-12 * expected.abs());
            }
        }
    }
}

#[test]
fn constant_cp_and_interval_choice() {
    let mut a = [0.0_f64; 9];
    a[2] = 2.5;
    let sp = Nasa9::new(&[1.0, 10.0], &[a]).unwrap();
    for t in [1.0, 2.0, 5.0, 10.0] {
        assert_eq!(sp.cp_r(t), Ok(2.5));
    }
    let mut b = a;
    b[2] = 4.0;
    let sp = Nasa9::new(&[1.0, 10.0, 20.0, 30.0], &[a, b, a]).unwrap();
    assert_eq!(sp.t_range(), (1.0, 30.0));
    for (t, expected) in [
        (1.0, 2.5),
        (10.0, 2.5),
        (10.001, 4.0),
        (20.0, 4.0),
        (30.0, 2.5),
    ] {
        assert_eq!(sp.cp_r(t), Ok(expected));
    }
}

#[test]
fn constructor_validation() {
    let a = [0.0_f64; 9];
    let mut bad = a;
    bad[8] = f64::INFINITY;
    for bounds in [
        vec![1.0],
        vec![1.0, f64::NAN],
        vec![1.0, f64::INFINITY],
        vec![-1.0, 2.0],
        vec![2.0, 1.0],
    ] {
        assert!(matches!(
            Nasa9::new(&bounds, &[bad]),
            Err(Error::InvalidInput { name: "t", .. })
        ));
    }
    assert!(matches!(
        Nasa9::new(&[1.0, 2.0], &[bad]),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    let first = Nasa9::new(&[1.0, 2.0], &[a]).unwrap();
    assert_eq!(first, Nasa9::new(&[1.0, 2.0], &[a]).unwrap());
}
