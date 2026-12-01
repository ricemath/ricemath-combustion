//! Tests of the mixture functions (seed): the replay of every fixture row with the routes O
//! and P, and properties of the sums and of the temperature inversions.

mod common;

use common::Case;
use ricemath_combustion::{
    Error, Float, Nasa7, mixture_cp_r, mixture_h_r, mixture_s_r, temperature_from_enthalpy,
    temperature_from_entropy,
};

/// One row of a mixture function: the species, the moles and the other inputs of the row.
fn row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let sp: Vec<Nasa7<T>> = c.thermo();
    let n = c.list::<T>("n");
    let (key, v) = match c.function.as_str() {
        "mixture_cp_r" => ("value", mixture_cp_r(&sp, &n, c.num("t"))?),
        "mixture_h_r" => ("value", mixture_h_r(&sp, &n, c.num("t"))?),
        "mixture_s_r" => ("value", mixture_s_r(&sp, &n, c.num("t"), c.num("p_ratio"))?),
        "temperature_from_enthalpy" => ("t", temperature_from_enthalpy(&sp, &n, c.num("h_r"))?),
        _ => (
            "t",
            temperature_from_entropy(&sp, &n, c.num("s_r"), c.num("p_ratio"))?,
        ),
    };
    Ok(vec![(key.to_string(), v)])
}

/// The functions and their counts (rows, error rows) in the f64 and the f32 file.
const COUNTS: [(&str, usize, usize); 5] = [
    ("mixture_cp_r", 17, 5),
    ("mixture_h_r", 17, 5),
    ("mixture_s_r", 42, 6),
    ("temperature_from_enthalpy", 22, 4),
    ("temperature_from_entropy", 21, 3),
];

#[test]
fn replay_f64() {
    for (f, rows, errors) in COUNTS {
        let r = common::replay::<f64, _>(f, row);
        assert_eq!((r.rows, r.error_rows), (rows, errors), "{f}");
    }
}

#[test]
fn replay_f32() {
    for (f, rows, errors) in COUNTS {
        let r = common::replay::<f32, _>(f, row);
        assert_eq!((r.rows, r.error_rows), (rows, errors), "{f}");
    }
}

/// The species X2, Y2, X2Y of the synthetic table.
fn three() -> Vec<Nasa7<f64>> {
    ["X2", "Y2", "X2Y"]
        .iter()
        .map(|n| common::nasa7(common::raw(n)))
        .collect()
}

/// Route P: the sums scale with the moles, and the enthalpy and entropy inversions return the
/// temperature of the forward calls.
#[test]
fn scaling_and_round_trips() {
    let sp = three();
    let n = [0.3, 0.1, 1.7];
    let n2 = [0.6, 0.2, 3.4];
    for t in [350.0, 1800.0, 4200.0] {
        let h = mixture_h_r(&sp, &n, t).unwrap();
        assert!((mixture_h_r(&sp, &n2, t).unwrap() - 2.0 * h).abs() < 1e-11 * h.abs().max(1.0));
        let back = temperature_from_enthalpy(&sp, &n, h).unwrap();
        assert!((back - t).abs() < 1e-9 * t, "{t}: {back}");
        let s = mixture_s_r(&sp, &n, t, 3.0).unwrap();
        let back = temperature_from_entropy(&sp, &n, s, 3.0).unwrap();
        assert!((back - t).abs() < 1e-9 * t, "{t}: {back}");
        let cp = mixture_cp_r(&sp, &n, t).unwrap();
        assert!(cp > 0.0);
    }
}

/// Route P: the entropy falls by `n ln 10` when the pressure rises tenfold, and a species with
/// zero moles adds nothing.
#[test]
fn pressure_and_zero_moles() {
    let sp = three();
    let n = [0.3, 0.0, 1.7];
    let s1 = mixture_s_r(&sp, &n, 2000.0, 1.0).unwrap();
    let s10 = mixture_s_r(&sp, &n, 2000.0, 10.0).unwrap();
    assert!((s1 - s10 - 2.0 * 10.0_f64.ln()).abs() < 1e-12 * s1.abs());
    let two = [sp[0], sp[2]];
    let s2 = mixture_s_r(&two, &[0.3, 1.7], 2000.0, 1.0).unwrap();
    assert!((s1 - s2).abs() < 1e-13 * s1.abs());
}
