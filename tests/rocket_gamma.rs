//! Fixture replay and route P properties of the constant-gamma rocket relations.

mod common;

use common::Case;
use ricemath_combustion::rocket_gamma::{
    area_ratio_from_mach, characteristic_velocity, exhaust_velocity, mach_from_area_ratio,
    pressure_ratio_from_mach, thrust_coefficient,
};
use ricemath_combustion::{Error, Float};

/// Replays every relation, including its error rows, in one floating-point type.
fn replay<T: Float>(mach_rows: usize) {
    let r = common::replay::<T, _>("characteristic_velocity", |c: &Case| {
        Ok(vec![(
            "value".into(),
            characteristic_velocity(c.num("gamma"), c.num("r_specific"), c.num("t_c"))?,
        )])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (12, 2, 0));
    let r = common::replay::<T, _>("thrust_coefficient", |c: &Case| {
        Ok(vec![(
            "value".into(),
            thrust_coefficient(
                c.num("gamma"),
                c.num("pe_pc"),
                c.num("pa_pc"),
                c.num("area_ratio"),
            )?,
        )])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (47, 2, 0));
    let r = common::replay::<T, _>("exhaust_velocity", |c: &Case| {
        Ok(vec![(
            "value".into(),
            exhaust_velocity(
                c.num("gamma"),
                c.num("r_specific"),
                c.num("t_c"),
                c.num("pe_pc"),
            )?,
        )])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (16, 1, 0));
    let r = common::replay::<T, _>("area_ratio_from_mach", |c: &Case| {
        Ok(vec![(
            "value".into(),
            area_ratio_from_mach(c.num("gamma"), c.num("mach"))?,
        )])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (mach_rows, 1, 0));
    let r = common::replay::<T, _>("pressure_ratio_from_mach", |c: &Case| {
        Ok(vec![(
            "value".into(),
            pressure_ratio_from_mach(c.num("gamma"), c.num("mach"))?,
        )])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (mach_rows, 1, 0));
    let r = common::replay::<T, _>("mach_from_area_ratio", |c: &Case| {
        Ok(vec![(
            "value".into(),
            mach_from_area_ratio(c.num("gamma"), c.num("area_ratio"), c.flag("supersonic"))?,
        )])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (56, 1, 0));
}

#[test]
fn replay_f64() {
    replay::<f64>(41);
}

#[test]
fn replay_f32() {
    replay::<f32>(40);
}

#[test]
fn area_round_trips_and_sonic_limit() {
    for gamma in [1.2, 1.4] {
        for mach in [0.3, 2.0, 5.0] {
            let area = area_ratio_from_mach(gamma, mach).unwrap();
            let actual = mach_from_area_ratio(gamma, area, mach > 1.0).unwrap();
            assert!((actual - mach).abs() <= 1e-12 * mach);
        }
        assert!((area_ratio_from_mach(gamma, 1.0).unwrap() - 1.0).abs() <= 4.0 * f64::EPSILON);
        for supersonic in [false, true] {
            assert_eq!(mach_from_area_ratio(gamma, 1.0, supersonic).unwrap(), 1.0);
        }
    }
}

#[test]
fn matched_pressure_and_near_unity_gamma() {
    for gamma in [1.0001, 1.2, 1.4] {
        let cstar = characteristic_velocity(gamma, 287.0, 3000.0).unwrap();
        assert!(cstar.is_finite());
        for pe_pc in [0.0001, 0.1, 0.999_999, 1.0] {
            let velocity = exhaust_velocity(gamma, 287.0, 3000.0, pe_pc).unwrap();
            let cf = thrust_coefficient(gamma, pe_pc, pe_pc, 10.0).unwrap();
            assert!(velocity.is_finite() && cf.is_finite());
            assert!((cf - velocity / cstar).abs() <= 1e-14);
        }
        for mach in [0.3, 1.0, 2.0, 5.0] {
            let area = area_ratio_from_mach(gamma, mach).unwrap();
            assert!(area.is_finite());
            assert!(pressure_ratio_from_mach(gamma, mach).unwrap().is_finite());
            assert!(
                mach_from_area_ratio(gamma, area, mach > 1.0)
                    .unwrap()
                    .is_finite()
            );
        }
    }
}

#[test]
fn invalid_domains_and_argument_order() {
    let check = |r: Result<f64, Error>, expected| {
        assert!(matches!(r, Err(Error::InvalidInput { name, .. }) if name == expected));
    };
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -1.0] {
        check(characteristic_velocity(bad, bad, bad), "gamma");
        check(characteristic_velocity(1.4, bad, bad), "r_specific");
        check(characteristic_velocity(1.4, 287.0, bad), "t_c");
        check(exhaust_velocity(1.4, 287.0, 3000.0, bad), "pe_pc");
        check(area_ratio_from_mach(1.4, bad), "mach");
        check(pressure_ratio_from_mach(1.4, bad), "mach");
        check(mach_from_area_ratio(1.4, bad, true), "area_ratio");
    }
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        check(thrust_coefficient(1.4, 0.1, bad, 0.5), "pa_pc");
    }
    check(thrust_coefficient(1.0, 2.0, -1.0, 0.5), "gamma");
    check(thrust_coefficient(1.4, 2.0, -1.0, 0.5), "pe_pc");
}
