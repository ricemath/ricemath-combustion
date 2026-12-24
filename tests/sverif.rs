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
use ricemath_combustion::reaction::{
    reaction_cp_r, reaction_h_r, reaction_ln_kc, reaction_ln_kp, reaction_s_r,
};
use ricemath_combustion::rocket_gamma::{
    area_ratio_from_mach, characteristic_velocity, exhaust_velocity,
    mach_from_shock_pressure_ratio, normal_shock,
};
use ricemath_combustion::{Error, Float, Nasa7};

const POINTS: &str = include_str!("sverif/generated/fresh_points.tsv");
const SPECIES_TSV: &str = include_str!("fixtures/species.tsv");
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
            let row = SPECIES_TSV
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

fn call<T: Float>(function: &str, x: &[f64]) -> Result<Vec<f64>, Error> {
    let a: Vec<T> = x.iter().map(|v| T::from_f64(*v)).collect();
    let out = |v: &[T]| v.iter().map(|y| y.to_f64()).collect::<Vec<f64>>();
    if let Some(got) = call_species(function, &a) {
        return got.map(|v| out(&[v]));
    }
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
            let bound = match c[5] {
                "-" => rel * w.abs(),
                s => 32.0 * u * s.parse::<f64>().unwrap(),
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
    let first = POINTS.lines().next().unwrap();
    assert!(first.starts_with("# generator: tools/sverif/fresh_points.py "));
    assert!(first.contains(" mpmath "));
}

#[test]
fn fresh_points_f64() {
    assert_eq!(replay("f64", 256.0 * f64::EPSILON), 90);
}

#[test]
fn fresh_points_f32() {
    assert_eq!(replay("f32", 2e-3), 90);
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

// ---- D3.2 to D3.4, D3.8 to D3.10 and D3.16: constructor, workspace and error-variant edges ----
// These use caller-made synthetic coefficients; no species data of a real substance.

fn next_up_f64(x: f64) -> f64 {
    f64::from_bits(x.to_bits() + 1)
}
fn next_down_f64(x: f64) -> f64 {
    f64::from_bits(x.to_bits() - 1)
}
fn next_up_f32(x: f32) -> f32 {
    f32::from_bits(x.to_bits() + 1)
}
fn next_down_f32(x: f32) -> f32 {
    f32::from_bits(x.to_bits() - 1)
}

fn invalid_name<V: core::fmt::Debug>(r: Result<V, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("expected InvalidInput, got {other:?}"),
    }
}

/// D3.2: bounds that coincide, reverse or are not finite, and nonfinite coefficients, name the
/// argument; the outer endpoints work and their exterior neighbours give `OutOfRange`.
macro_rules! nasa7_edges {
    ($name:ident, $t:ty, $up:ident, $down:ident) => {
        #[test]
        fn $name() {
            use ricemath_combustion::Thermo;
            let c: [$t; 7] = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
            let new = |a: $t, b: $t, d: $t| Nasa7::new(a, b, d, c, c);
            assert_eq!(invalid_name(new(200.0, 200.0, 6000.0)), "t_mid");
            assert_eq!(invalid_name(new(200.0, 100.0, 6000.0)), "t_mid");
            assert_eq!(invalid_name(new(200.0, 1000.0, 1000.0)), "t_high");
            assert_eq!(invalid_name(new(200.0, 1000.0, 900.0)), "t_high");
            assert_eq!(invalid_name(new(0.0, 1000.0, 6000.0)), "t_low");
            assert_eq!(invalid_name(new(-1.0, 1000.0, 6000.0)), "t_low");
            assert_eq!(invalid_name(new(<$t>::NAN, 1000.0, 6000.0)), "t_low");
            assert_eq!(invalid_name(new(200.0, <$t>::NAN, 6000.0)), "t_mid");
            assert_eq!(invalid_name(new(200.0, 1000.0, <$t>::INFINITY)), "t_high");
            let mut bad = c;
            bad[3] = <$t>::NAN;
            assert_eq!(
                invalid_name(Nasa7::new(200.0, 1000.0, 6000.0, bad, c)),
                "low"
            );
            bad[3] = <$t>::INFINITY;
            assert_eq!(
                invalid_name(Nasa7::new(200.0, 1000.0, 6000.0, c, bad)),
                "high"
            );
            let sp = new(200.0, 1000.0, 6000.0).unwrap();
            assert!(sp.cp_r(200.0).is_ok() && sp.cp_r(6000.0).is_ok());
            assert!(matches!(
                sp.cp_r($down(200.0)),
                Err(Error::OutOfRange { name: "t" })
            ));
            assert!(matches!(
                sp.cp_r($up(6000.0)),
                Err(Error::OutOfRange { name: "t" })
            ));
        }
    };
}
nasa7_edges!(d3_2_nasa7_bounds_f64, f64, next_up_f64, next_down_f64);
nasa7_edges!(d3_2_nasa7_bounds_f32, f32, next_up_f32, next_down_f32);

/// D3.4: `t = t_mid` takes the low coefficients; the next value above takes the high ones.
macro_rules! nasa7_mid {
    ($name:ident, $t:ty, $up:ident, $down:ident) => {
        #[test]
        fn $name() {
            use ricemath_combustion::Thermo;
            let low: [$t; 7] = [2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
            let high: [$t; 7] = [5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
            let sp = Nasa7::new(200.0, 1000.0, 6000.0, low, high).unwrap();
            assert_eq!(sp.cp_r(1000.0).unwrap(), 2.0);
            assert_eq!(sp.cp_r($down(1000.0)).unwrap(), 2.0);
            assert_eq!(sp.cp_r($up(1000.0)).unwrap(), 5.0);
        }
    };
}
nasa7_mid!(d3_4_nasa7_shared_bound_f64, f64, next_up_f64, next_down_f64);
nasa7_mid!(d3_4_nasa7_shared_bound_f32, f32, next_up_f32, next_down_f32);

/// D3.3: NASA9 shape and bound checks; one, two and three intervals work; a shared bound takes
/// the lower interval.
macro_rules! nasa9_edges {
    ($name:ident, $t:ty, $up:ident) => {
        #[test]
        fn $name() {
            use ricemath_combustion::{Nasa9, Thermo};
            let row = |a3: $t| -> [$t; 9] { [0.0, 0.0, a3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0] };
            let rows = [row(1.0), row(2.0), row(3.0)];
            let b: [$t; 4] = [200.0, 1000.0, 3000.0, 6000.0];
            assert_eq!(invalid_name(Nasa9::new(&b[..1], &[])), "t");
            assert_eq!(
                invalid_name(Nasa9::new(
                    &[200.0, 1000.0, 3000.0, 6000.0, 7000.0],
                    &[row(1.0); 4]
                )),
                "t"
            );
            assert_eq!(invalid_name(Nasa9::new(&b[..3], &rows[..1])), "t");
            assert_eq!(invalid_name(Nasa9::new(&b[..2], &rows[..2])), "t");
            assert_eq!(invalid_name(Nasa9::new(&[200.0, 200.0], &rows[..1])), "t");
            assert_eq!(invalid_name(Nasa9::new(&[0.0, 200.0], &rows[..1])), "t");
            assert_eq!(
                invalid_name(Nasa9::new(&[200.0, <$t>::NAN], &rows[..1])),
                "t"
            );
            assert_eq!(
                invalid_name(Nasa9::new(&[200.0, 1000.0, 900.0], &rows[..2])),
                "t"
            );
            let mut bad = row(1.0);
            bad[8] = <$t>::INFINITY;
            assert_eq!(invalid_name(Nasa9::new(&b[..2], &[bad])), "a");
            for k in 1..=3 {
                let sp = Nasa9::new(&b[..=k], &rows[..k]).unwrap();
                assert_eq!(sp.t_range(), (200.0, b[k]));
                assert_eq!(sp.cp_r(200.0).unwrap(), 1.0);
            }
            let sp = Nasa9::new(&b, &rows).unwrap();
            assert_eq!(sp.cp_r(1000.0).unwrap(), 1.0);
            assert_eq!(sp.cp_r($up(1000.0)).unwrap(), 2.0);
            assert_eq!(sp.cp_r(3000.0).unwrap(), 2.0);
            assert_eq!(sp.cp_r($up(3000.0)).unwrap(), 3.0);
            assert_eq!(sp.cp_r(6000.0).unwrap(), 3.0);
            assert!(matches!(
                sp.cp_r($up(6000.0)),
                Err(Error::OutOfRange { name: "t" })
            ));
        }
    };
}
nasa9_edges!(d3_3_nasa9_shapes_f64, f64, next_up_f64);
nasa9_edges!(d3_3_nasa9_shapes_f32, f32, next_up_f32);

/// D3.8 and D3.9: `Singular` from `solve_dense` and from `equilibrium_tp`, and the workspace length.
macro_rules! singular_and_work {
    ($name:ident, $t:ty) => {
        #[test]
        fn $name() {
            use ricemath_combustion::{
                Options, System, equilibrium_tp, equilibrium_work_len, solve_dense,
            };
            // Two equal rows, a zero matrix, and the check order (shape before pivot).
            let mut a: [$t; 4] = [1.0, 2.0, 2.0, 4.0];
            let mut b: [$t; 2] = [1.0, 2.0];
            assert!(matches!(
                solve_dense(2, &mut a, &mut b),
                Err(Error::Singular)
            ));
            let mut a: [$t; 1] = [0.0];
            let mut b: [$t; 1] = [1.0];
            assert!(matches!(
                solve_dense(1, &mut a, &mut b),
                Err(Error::Singular)
            ));
            let mut a: [$t; 3] = [0.0; 3];
            assert_eq!(invalid_name(solve_dense(1, &mut a, &mut b)), "a");

            // One element A in species A2 and A, plus an element B that is in no species.
            let c: [$t; 7] = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
            let sp = [Nasa7::new(200.0, 1000.0, 6000.0, c, c).unwrap(); 2];
            let formula: [$t; 4] = [2.0, 1.0, 0.0, 0.0];
            let b2: [$t; 2] = [2.0, 1.0];
            let system = System::new(&sp, &formula, &b2).unwrap();
            assert_eq!(equilibrium_work_len(2, 2), 3 * 4 + 4);
            let mut work: [$t; 16] = [0.0; 16];
            let mut n: [$t; 2] = [1.0; 2];
            let opt = Options::<$t>::default();
            assert!(matches!(
                equilibrium_tp(&system, 1500.0, 1.0, &opt, &mut n, &mut work),
                Err(Error::Singular)
            ));

            // Exact length, one short, oversized, and a wrong length of n.
            let formula: [$t; 2] = [2.0, 1.0];
            let b1: [$t; 1] = [2.0];
            let system = System::new(&sp, &formula, &b1).unwrap();
            let len = equilibrium_work_len(1, 2);
            assert_eq!(len, 2 * 3 + 4);
            let mut n: [$t; 2] = [1.0; 2];
            let mut exact = vec![<$t as Float>::ZERO; len];
            assert!(equilibrium_tp(&system, 1500.0, 1.0, &opt, &mut n, &mut exact).is_ok());
            let mut short = vec![<$t as Float>::ZERO; len - 1];
            assert_eq!(
                invalid_name(equilibrium_tp(
                    &system, 1500.0, 1.0, &opt, &mut n, &mut short
                )),
                "work"
            );
            let mut big = vec![<$t as Float>::ZERO; len + 5];
            assert!(equilibrium_tp(&system, 1500.0, 1.0, &opt, &mut n, &mut big).is_ok());
            let mut n3: [$t; 3] = [1.0; 3];
            assert_eq!(
                invalid_name(equilibrium_tp(
                    &system, 1500.0, 1.0, &opt, &mut n3, &mut exact
                )),
                "n"
            );
        }
    };
}
singular_and_work!(d3_8_d3_9_singular_and_work_f64, f64);
singular_and_work!(d3_8_d3_9_singular_and_work_f32, f32);

/// D3.10 and D3.16: `NoConvergence` with a small iteration cap, invalid options rejected first,
/// and one public-call witness for each `Error` variant.
macro_rules! no_convergence_and_variants {
    ($name:ident, $t:ty) => {
        #[test]
        fn $name() {
            use ricemath_combustion::{
                Options, System, Thermo, equilibrium_tp, equilibrium_work_len,
            };
            // A2 <=> 2 A with A2 much lower in g/(R t) than 2 A, started far from equilibrium.
            let low: [$t; 7] = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
            let atom: [$t; 7] = [2.5, 0.0, 0.0, 0.0, 0.0, 3000.0, 5.0];
            let sp = [
                Nasa7::new(200.0, 1000.0, 6000.0, low, low).unwrap(),
                Nasa7::new(200.0, 1000.0, 6000.0, atom, atom).unwrap(),
            ];
            let formula: [$t; 2] = [2.0, 1.0];
            let b: [$t; 1] = [2.0];
            let system = System::new(&sp, &formula, &b).unwrap();
            let mut work = vec![<$t as Float>::ZERO; equilibrium_work_len(1, 2)];
            let mut capped = Options::<$t>::default();
            capped.max_iter = 1;
            let mut n: [$t; 2] = [1e-3, 1.9];
            match equilibrium_tp(&system, 1500.0, 1.0, &capped, &mut n, &mut work) {
                Err(Error::NoConvergence { iterations }) => assert_eq!(iterations, 1),
                other => panic!("expected NoConvergence, got {other:?}"),
            }
            // The same start converges with the default budget.
            let mut n: [$t; 2] = [1e-3, 1.9];
            let ok = equilibrium_tp(&system, 1500.0, 1.0, &Options::default(), &mut n, &mut work);
            assert!(ok.is_ok(), "{ok:?}");
            // Invalid options are rejected before any iteration, before the shape of n.
            let mut zero = Options::<$t>::default();
            zero.max_iter = 0;
            let mut short: [$t; 1] = [1.0];
            assert_eq!(
                invalid_name(equilibrium_tp(
                    &system, 1500.0, 1.0, &zero, &mut short, &mut work
                )),
                "max_iter"
            );

            // D3.16: one witness per variant, with the stated diagnostic fields.
            let sp0 = &sp[0];
            assert_eq!(invalid_name(sp0.cp_r(<$t>::NAN)), "t");
            assert!(matches!(
                sp0.cp_r(100.0),
                Err(Error::OutOfRange { name: "t" })
            ));
            let mut a: [$t; 1] = [0.0];
            let mut rhs: [$t; 1] = [1.0];
            assert!(matches!(
                ricemath_combustion::solve_dense(1, &mut a, &mut rhs),
                Err(Error::Singular)
            ));
            let narrow = [
                Nasa7::new(200.0, 300.0, 400.0, low, low).unwrap(),
                Nasa7::new(500.0, 600.0, 700.0, low, low).unwrap(),
            ];
            let s2 = System::new(&narrow, &formula, &b).unwrap();
            let mut n: [$t; 2] = [1.0; 2];
            assert!(matches!(
                equilibrium_tp(&s2, 350.0, 1.0, &Options::default(), &mut n, &mut work),
                Err(Error::NoSolution { .. })
            ));
        }
    };
}
no_convergence_and_variants!(d3_10_d3_16_no_convergence_and_variants_f64, f64);
no_convergence_and_variants!(d3_10_d3_16_no_convergence_and_variants_f32, f32);
