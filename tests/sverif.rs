//! SVERIF 2: fresh oracle points and edge checks of statements of docs/sverif/dod.md.
//! The points come from `tests/sverif/generated/fresh_points.tsv`, made by `tools/sverif/fresh_points.py`.

use ricemath_combustion::flame::cj_detonation;
use ricemath_combustion::flame::explosion_pressure_ratio;
use ricemath_combustion::flame::{
    flame_temperature_hp, flame_temperature_hp_loss, flame_temperature_uv, mixture_u_r,
    preheat_temperature_hp,
};
use ricemath_combustion::mixture::{
    mixture_cp_r, mixture_h_r, mixture_s_r, temperature_from_enthalpy, temperature_from_entropy,
};
use ricemath_combustion::reaction::{
    arrhenius_rate, equivalence_ratio, rate_of_progress, reverse_rate_constant,
};
use ricemath_combustion::reaction::{element_totals, stoichiometric_ratio};
use ricemath_combustion::reaction::{
    reaction_cp_r, reaction_h_r, reaction_ln_kc, reaction_ln_kp, reaction_s_r,
};
use ricemath_combustion::rocket_gamma::{
    area_ratio_from_mach, characteristic_velocity, exhaust_velocity, mach_from_area_ratio,
    mach_from_shock_pressure_ratio, normal_shock, pressure_ratio_from_mach, thrust_coefficient,
};
use ricemath_combustion::{
    Error, Float, Nasa7, Nasa9, Thermo, frozen_gamma, frozen_sound_speed, solve_dense,
};
use ricemath_combustion::{Options, System, equilibrium_hp, equilibrium_sp, equilibrium_tp};
use std::{fs, path::Path};

fn points() -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/sverif/generated/fresh_points.tsv"),
    )
    .unwrap()
}
/// The species of the species rows, in the order of the generator (`SPECIES`).
const SPECIES: [&str; 4] = ["X2", "Y2", "X2Y", "XY"];

fn nums(field: &str) -> Vec<f64> {
    field.split(',').map(|s| s.parse().unwrap()).collect()
}

/// The NASA 7-term data of `SPECIES` from `tests/fixtures/species.tsv`, rounded to `T`.
fn species<T: Float>() -> Vec<Nasa7<T>> {
    SPECIES
        .iter()
        .map(|name| {
            let text = fs::read_to_string(
                Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/species.tsv"),
            )
            .unwrap();
            let row = text
                .lines()
                .filter(|l| !l.starts_with('#'))
                .map(|l| l.split('\t').collect::<Vec<_>>())
                .find(|f| f[0] == *name && f[1] == "nasa7")
                .unwrap_or_else(|| panic!("species.tsv: no nasa7 {name}"));
            let t: Vec<T> = nums(row[4]).iter().map(|v| T::from_f64(*v)).collect();
            let c: Vec<[T; 7]> = row[5]
                .split('|')
                .map(|part| {
                    let mut a = [T::ZERO; 7];
                    for (x, y) in a.iter_mut().zip(nums(part)) {
                        *x = T::from_f64(y);
                    }
                    a
                })
                .collect();
            Nasa7::new(t[0], t[1], t[2], c[0], c[1]).expect("valid nasa7 data")
        })
        .collect()
}

/// The functions that take the species of `SPECIES` (`None` for other functions).
fn call_species<T: Float>(function: &str, a: &[T]) -> Option<Result<T, Error>> {
    let sp = species::<T>();
    let (n, r) = (a.get(..4).unwrap_or(&[]), a.get(..4).unwrap_or(&[]));
    let p = a.get(5..9).unwrap_or(&[]);
    Some(match function {
        "frozen_gamma" => frozen_gamma(&sp, n, a[4]),
        "frozen_sound_speed" => frozen_sound_speed(&sp, n, &a[5..9], a[4]),
        "mixture_cp_r" => mixture_cp_r(&sp, n, a[4]),
        "mixture_h_r" => mixture_h_r(&sp, n, a[4]),
        "mixture_u_r" => mixture_u_r(&sp, n, a[4]),
        "mixture_s_r" => mixture_s_r(&sp, n, a[4], a[5]),
        "temperature_from_enthalpy" => temperature_from_enthalpy(&sp, n, a[4]),
        "temperature_from_entropy" => temperature_from_entropy(&sp, n, a[4], a[5]),
        "reaction_h_r" => reaction_h_r(&sp, n, a[4]),
        "reaction_ln_kp" => reaction_ln_kp(&sp, n, a[4]),
        "reaction_s_r" => reaction_s_r(&sp, n, a[4]),
        "reaction_cp_r" => reaction_cp_r(&sp, n, a[4]),
        "reaction_ln_kc" => reaction_ln_kc(&sp, n, a[4], a[5]),
        "flame_temperature_hp" => flame_temperature_hp(&sp, r, a[4], p),
        "flame_temperature_uv" => flame_temperature_uv(&sp, r, a[4], p),
        "flame_temperature_hp_loss" => flame_temperature_hp_loss(&sp, r, a[4], p, a[9]),
        "preheat_temperature_hp" => preheat_temperature_hp(&sp, r, &a[4..8], a[8]),
        _ => return None,
    })
}

fn property_call<T: Float>(function: &str, x: &[f64]) -> Vec<f64> {
    let name = match (function, x[0] > 0.0) {
        ("nasa7_properties", false) => "X2",
        ("nasa7_properties", true) => "XY",
        (_, false) => "N9A",
        (_, true) => "N9B",
    };
    let text = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/species.tsv"),
    )
    .unwrap();
    let row: Vec<_> = text
        .lines()
        .filter(|line| !line.starts_with('#'))
        .find(|line| line.split('\t').next() == Some(name))
        .unwrap()
        .split('\t')
        .collect();
    let bounds: Vec<_> = nums(row[4]).into_iter().map(T::from_f64).collect();
    let coefficients: Vec<_> = row[5]
        .split('|')
        .map(|part| nums(part).into_iter().map(T::from_f64).collect::<Vec<_>>())
        .collect();
    let sp: Box<dyn Thermo<T>> = if function == "nasa7_properties" {
        Box::new(
            Nasa7::new(
                bounds[0],
                bounds[1],
                bounds[2],
                coefficients[0].clone().try_into().unwrap(),
                coefficients[1].clone().try_into().unwrap(),
            )
            .unwrap(),
        )
    } else {
        let rows: Vec<[T; 9]> = coefficients
            .into_iter()
            .map(|row| row.try_into().unwrap())
            .collect();
        Box::new(Nasa9::new(&bounds, &rows).unwrap())
    };
    let t = T::from_f64(x[1]);
    [
        sp.cp_r(t).unwrap(),
        sp.h_rt(t).unwrap(),
        sp.s_r(t).unwrap(),
        sp.g_rt(t).unwrap(),
    ]
    .map(Float::to_f64)
    .to_vec()
}

fn call<T: Float>(function: &str, x: &[f64]) -> Result<Vec<f64>, Error> {
    if function.ends_with("_properties") {
        return Ok(property_call::<T>(function, x));
    }
    let a: Vec<T> = x.iter().map(|v| T::from_f64(*v)).collect();
    let out = |v: &[T]| v.iter().map(|y| y.to_f64()).collect::<Vec<f64>>();
    if let Some(got) = call_species(function, &a) {
        return got.map(|v| out(&[v]));
    }
    match function {
        "equilibrium_tp" | "equilibrium_hp" | "equilibrium_sp" => {
            let sp = species::<T>();
            let atoms = [2.0, 0.0, 2.0, 1.0, 0.0, 2.0, 1.0, 1.0].map(T::from_f64);
            let sys = System::new(&sp, &atoms, &a[..2])?;
            let mut n = [T::ZERO; 4];
            let mut work = [T::ZERO; 20];
            let opts = Options::default();
            let result = match function {
                "equilibrium_tp" => equilibrium_tp(&sys, a[2], a[3], &opts, &mut n, &mut work)?,
                "equilibrium_hp" => equilibrium_hp(&sys, a[2], a[3], &opts, &mut n, &mut work)?,
                _ => equilibrium_sp(&sys, a[2], a[3], &opts, &mut n, &mut work)?,
            };
            let mut values = vec![result.t, result.n_total];
            values.extend(n);
            Ok(out(&values))
        }
        "solve_dense" => {
            let mut matrix = a[..4].to_vec();
            let mut rhs = a[4..].to_vec();
            solve_dense(2, &mut matrix, &mut rhs)?;
            Ok(out(&rhs))
        }
        "element_totals" => {
            let mut totals = [T::ZERO; 2];
            element_totals(&a[..4], &a[4..], &mut totals)?;
            Ok(out(&totals))
        }
        "stoichiometric_ratio" => {
            stoichiometric_ratio(&a[..2], &a[2..4], &a[4..]).map(|v| out(&[v]))
        }
        "pressure_ratio_from_mach" => pressure_ratio_from_mach(a[0], a[1]).map(|v| out(&[v])),
        "thrust_coefficient" => thrust_coefficient(a[0], a[1], a[2], a[3]).map(|v| out(&[v])),
        "mach_from_area_ratio" => {
            mach_from_area_ratio(a[0], a[1], a[2] > T::ZERO).map(|v| out(&[v]))
        }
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
            equivalence_ratio(&[a[0], a[1]], &[a[2], a[3]], &[a[4], a[5]], a[6]).map(|v| out(&[v]))
        }
        _ => panic!("unknown function {function}"),
    }
}

/// Compare every row of one type with the oracle. Column `scale` `-`: the bound is
/// `rel |oracle|`; a number: the route O bound `32 u scale` of `tests/common/mod.rs`.
fn replay(typ: &str, rel: f64) -> usize {
    let u = if typ == "f32" {
        f64::from(f32::EPSILON)
    } else {
        f64::EPSILON
    };
    let mut count = 0;
    let points = points();
    for line in points.lines().filter(|l| !l.starts_with('#')).skip(1) {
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
        let scales = if matches!(c[5], "-" | "equilibrium") {
            vec![]
        } else {
            nums(c[5])
        };
        for (i, (g, w)) in got.iter().zip(&o).enumerate() {
            let bound = match c[5] {
                "-" => rel * w.abs(),
                "equilibrium" => {
                    let (relative, absolute) = if typ == "f32" {
                        (2e-3, 1e-6)
                    } else {
                        (1e-9, 1e-12)
                    };
                    relative * w.abs() + if i == 0 { 0.0 } else { absolute * o[1] }
                }
                _ => 32.0 * u * scales[if scales.len() == 1 { 0 } else { i }],
            };
            assert!(
                (g - w).abs() <= bound,
                "{line}: got {g:?} want {w:?} bound {bound:e}"
            );
        }
        count += 1;
    }
    count
}

#[test]
fn fresh_points_header_names_generator() {
    let points = points();
    let first = points.lines().next().unwrap();
    assert!(first.starts_with("# generator: tools/sverif/fresh_points.py "));
    assert!(first.contains(" mpmath "));
}

#[test]
fn fresh_points_f64() {
    assert_eq!(replay("f64", 256.0 * f64::EPSILON), 136);
}

#[test]
fn fresh_points_f32() {
    assert_eq!(replay("f32", 2e-3), 136);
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

#[path = "sverif/probes.rs"]
mod probes;
