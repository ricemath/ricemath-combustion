//! SVERIF 2: fresh oracle points and edge checks of statements of docs/sverif/dod.md.
//! The points come from `tests/sverif/generated/fresh_points.tsv`, made by `tools/sverif/fresh_points.py`.

use ricemath_combustion::flame::cj_detonation;
use ricemath_combustion::rocket_gamma::{
    area_ratio_from_mach, characteristic_velocity, exhaust_velocity,
    mach_from_shock_pressure_ratio, normal_shock,
};
use ricemath_combustion::flame::explosion_pressure_ratio;
use ricemath_combustion::reaction::{
    arrhenius_rate, equivalence_ratio, rate_of_progress, reverse_rate_constant,
};
use ricemath_combustion::{Error, Float};

const POINTS: &str = include_str!("sverif/generated/fresh_points.tsv");

fn nums(field: &str) -> Vec<f64> {
    field.split(',').map(|s| s.parse().unwrap()).collect()
}

fn call<T: Float>(function: &str, x: &[f64]) -> Result<Vec<f64>, Error> {
    let a: Vec<T> = x.iter().map(|v| T::from_f64(*v)).collect();
    let out = |v: &[T]| v.iter().map(|y| y.to_f64()).collect::<Vec<f64>>();
    match function {
        "cj_detonation" => cj_detonation(a[0], a[1]).map(|v| out(&v)),
        "normal_shock" => normal_shock(a[0], a[1]).map(|v| out(&v)),
        "area_ratio_from_mach" => area_ratio_from_mach(a[0], a[1]).map(|v| out(&[v])),
        "characteristic_velocity" => characteristic_velocity(a[0], a[1], a[2]).map(|v| out(&[v])),
        "exhaust_velocity" => exhaust_velocity(a[0], a[1], a[2], a[3]).map(|v| out(&[v])),
        "mach_from_shock_pressure_ratio" => {
            mach_from_shock_pressure_ratio(a[0], a[1]).map(|v| out(&[v]))
        }
        "arrhenius_rate" => arrhenius_rate(a[0], a[1], a[2], a[3]).map(|v| out(&[v])),
        "reverse_rate_constant" => reverse_rate_constant(a[0], a[1]).map(|v| out(&[v])),
        "rate_of_progress" => {
            rate_of_progress(a[0], a[1], &[a[2], a[3]], &[a[4], a[5]]).map(|v| out(&[v]))
        }
        "explosion_pressure_ratio" => {
            explosion_pressure_ratio(&[a[0], a[1]], a[2], &[a[3], a[4]], a[5]).map(|v| out(&[v]))
        }
        "equivalence_ratio" => {
            equivalence_ratio(&[a[0], a[1]], &[a[2], a[3]], &[a[4], a[5]], a[6])
                .map(|v| out(&[v]))
        }
        _ => panic!("unknown function {function}"),
    }
}

/// Compare every row of one type with the oracle; `rel` is the relative bound.
fn replay(typ: &str, rel: f64) -> usize {
    let mut count = 0;
    for line in POINTS.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        if c[1] != typ {
            continue;
        }
        let o = nums(c[3]);
        let got = if typ == "f32" {
            call::<f32>(c[0], &nums(c[2]))
        } else {
            call::<f64>(c[0], &nums(c[2]))
        }
        .unwrap_or_else(|e| panic!("{line}: {e:?}"));
        assert_eq!(got.len(), o.len(), "{line}");
        for (g, w) in got.iter().zip(&o) {
            assert!(
                (g - w).abs() <= rel * w.abs(),
                "{line}: got {g:?} want {w:?}"
            );
        }
        count += 1;
    }
    count
}

#[test]
fn fresh_points_header_names_generator() {
    let first = POINTS.lines().next().unwrap();
    assert!(first.starts_with("# generator: tools/sverif/fresh_points.py "));
    assert!(first.contains(" mpmath "));
}

#[test]
fn fresh_points_f64() {
    assert_eq!(replay("f64", 256.0 * f64::EPSILON), 42);
}

#[test]
fn fresh_points_f32() {
    assert_eq!(replay("f32", 2e-3), 42);
}

#[test]
fn cj_zero_heat_is_exactly_one() {
    let y = cj_detonation(1.3_f64, 0.0).unwrap();
    assert!(y.iter().all(|v| v.to_bits() == 1.0_f64.to_bits()));
}

#[test]
fn normal_shock_sonic_is_exactly_one() {
    let y = normal_shock(1.4_f64, 1.0).unwrap();
    assert!(y.iter().all(|v| v.to_bits() == 1.0_f64.to_bits()));
}

#[test]
fn area_ratio_is_one_at_mach_one() {
    assert_eq!(
        area_ratio_from_mach(1.3_f64, 1.0).unwrap().to_bits(),
        1.0_f64.to_bits()
    );
}

#[test]
fn nonfinite_and_out_of_range_first_argument_is_named() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -1.0, 1.0] {
        match cj_detonation(bad, 1.0) {
            Err(Error::InvalidInput { name, .. }) => assert_eq!(name, "gamma"),
            other => panic!("gamma {bad:?}: {other:?}"),
        }
    }
    for bad in [f64::NAN, f64::INFINITY, -1.0, -0.0 - 1e-300] {
        match cj_detonation(1.3, bad) {
            Err(Error::InvalidInput { name, .. }) => assert_eq!(name, "q_rt"),
            other => panic!("q_rt {bad:?}: {other:?}"),
        }
    }
}

#[test]
fn check_order_reports_first_invalid_argument() {
    match cj_detonation(f64::NAN, f64::NAN) {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, "gamma"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn rocket_gamma_rejects_bad_inputs() {
    assert!(matches!(
        characteristic_velocity(1.2_f64, -1.0, 3000.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        exhaust_velocity(1.2_f64, 300.0, 3000.0, 1.5),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        normal_shock(1.2_f64, 0.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(area_ratio_from_mach(1.2_f64, f64::NAN).is_err());
}
