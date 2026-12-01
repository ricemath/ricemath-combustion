//! Tests of the NASA 7-term species form (seed): the replay of every fixture row with the
//! routes O and P, and properties of the polynomials.

mod common;

use common::Case;
use ricemath_combustion::{Error, Float, Nasa7, Thermo};

/// One row of `nasa7_cp_r`, `nasa7_h_rt`, `nasa7_s_r` or `nasa7_g_rt`.
fn row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let sp: Nasa7<T> = common::nasa7(common::raw(c.text("species")));
    let t = c.num::<T>("t");
    let v = match c.function.as_str() {
        "nasa7_cp_r" => sp.cp_r(t)?,
        "nasa7_h_rt" => sp.h_rt(t)?,
        "nasa7_s_r" => sp.s_r(t)?,
        _ => sp.g_rt(t)?,
    };
    Ok(vec![("value".to_string(), v)])
}

/// One error row of `nasa7_new`: the data of the species with the change of the variant.
fn new_row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let r = common::raw(c.text("species"));
    let mut t: Vec<T> = r.t.iter().map(|&v| T::from_f64(v)).collect();
    let mut low = [T::ZERO; 7];
    let mut high = [T::ZERO; 7];
    for (x, &y) in low.iter_mut().zip(&r.coef[0]) {
        *x = T::from_f64(y);
    }
    for (x, &y) in high.iter_mut().zip(&r.coef[1]) {
        *x = T::from_f64(y);
    }
    let inf = T::MAX + T::MAX;
    match c.variant.as_str() {
        "t_low_zero" => t[0] = T::ZERO,
        "t_mid_not_above_t_low" => t[1] = t[0],
        "t_high_not_above_t_mid" => t[2] = t[1],
        "t_high_infinite" => t[2] = inf,
        "low_nan" => low[3] = T::NAN,
        "high_infinite" => high[0] = inf,
        other => panic!("unknown variant {other}"),
    }
    Nasa7::new(t[0], t[1], t[2], low, high).map(|_| Vec::new())
}

/// The functions and their counts (rows, error rows) in the f64 and the f32 file.
const COUNTS: [(&str, usize, usize); 4] = [
    ("nasa7_cp_r", 76, 4),
    ("nasa7_h_rt", 76, 4),
    ("nasa7_s_r", 76, 4),
    ("nasa7_g_rt", 76, 4),
];

#[test]
fn replay_f64() {
    for (f, rows, errors) in COUNTS {
        let r = common::replay::<f64, _>(f, row);
        assert_eq!((r.rows, r.error_rows), (rows, errors), "{f}");
    }
    let r = common::replay::<f64, _>("nasa7_new", new_row);
    assert_eq!((r.rows, r.error_rows), (6, 6));
}

#[test]
fn replay_f32() {
    for (f, rows, errors) in COUNTS {
        let r = common::replay::<f32, _>(f, row);
        assert_eq!((r.rows, r.error_rows), (rows, errors), "{f}");
    }
    let r = common::replay::<f32, _>("nasa7_new", new_row);
    assert_eq!((r.rows, r.error_rows), (6, 6));
}

/// Route P: h is the integral of cp (a central difference of h agrees with cp), s rises with
/// t at the rate cp/t, and the two intervals meet at `t_mid` (the data are continuous there to
/// the rounding of the coefficients).
#[test]
fn derivatives_and_continuity() {
    for name in ["X2", "Y2", "X2Y", "XY", "X", "Y", "Z2", "ZY"] {
        let sp: Nasa7<f64> = common::nasa7(common::raw(name));
        for t in [400.0, 1500.0, 4500.0] {
            let d = 1e-3;
            let dh =
                ((t + d) * sp.h_rt(t + d).unwrap() - (t - d) * sp.h_rt(t - d).unwrap()) / (2.0 * d);
            let ds = (sp.s_r(t + d).unwrap() - sp.s_r(t - d).unwrap()) / (2.0 * d);
            let cp = sp.cp_r(t).unwrap();
            assert!((dh - cp).abs() < 1e-6 * cp, "{name} {t}: {dh} {cp}");
            assert!((ds * t - cp).abs() < 1e-6 * cp, "{name} {t}: {ds} {cp}");
        }
        let below = sp.cp_r(1000.0).unwrap();
        let above = sp.cp_r(1000.0 + 1e-9).unwrap();
        assert!((below - above).abs() < 1e-9, "{name}");
        let (g, h, s) = (
            sp.g_rt(2500.0).unwrap(),
            sp.h_rt(2500.0).unwrap(),
            sp.s_r(2500.0).unwrap(),
        );
        assert!((g - (h - s)).abs() < 1e-12 * (h.abs() + s.abs()), "{name}");
    }
}

/// Route P: f32 agrees with f64 to the f32 rounding of the inputs.
#[test]
fn f32_agrees_with_f64() {
    let s64: Nasa7<f64> = common::nasa7(common::raw("X2Y"));
    let s32: Nasa7<f32> = common::nasa7(common::raw("X2Y"));
    for t in [300.0_f32, 1200.0, 5000.0] {
        let a = f64::from(s32.g_rt(t).unwrap());
        let b = s64.g_rt(f64::from(t)).unwrap();
        assert!((a - b).abs() < 1e-5 * b.abs(), "{t}: {a} {b}");
    }
}
