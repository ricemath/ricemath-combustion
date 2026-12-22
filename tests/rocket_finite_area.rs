//! Finite-area equilibrium combustor balances and independent references.
use ricemath_combustion::rocket_finite_area::{
    FiniteAreaInput, rocket_finite_area, rocket_finite_area_with_options,
};
use ricemath_combustion::{Error, Float, Nasa7, Options, System};

fn species<T: Float>() -> [Nasa7<T>; 1] {
    let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0].map(T::from_f64);
    [Nasa7::new(
        T::from_f64(100.0),
        T::from_f64(1000.0),
        T::from_f64(6000.0),
        c,
        c,
    )
    .unwrap()]
}
fn input<T: Float>(area: f64) -> FiniteAreaInput<T> {
    FiniteAreaInput {
        h_r: T::from_f64(10500.0),
        pinj_ratio: T::from_f64(10.0),
        pinj_pe: T::from_f64(10.0),
        ac_at: T::from_f64(area),
    }
}
fn balances<T: Float>() {
    let sp = species::<T>();
    let f = [T::ONE];
    let sys = System::new(&sp, &f, &f).unwrap();
    let mass = [T::from_f64(0.028)];
    let (mut ni, mut nc, mut ne, mut work) = ([T::ZERO], [T::ZERO], [T::ZERO], [T::ZERO; 8]);
    for area in [1.0, 1.001, 2.0, 5.0, 10000.0] {
        let args = input(area);
        let r =
            rocket_finite_area(&sys, &mass, args, &mut ni, &mut nc, &mut ne, &mut work).unwrap();
        let eps = T::EPSILON.to_f64().sqrt();
        let pi = r.injector.p_ratio.to_f64();
        let pc = r.combustor.p_ratio.to_f64();
        let tc = r.combustor.t.to_f64();
        let uc = r.combustor.velocity.to_f64();
        let gas = ricemath_combustion::GAS_CONSTANT / mass[0].to_f64();
        assert!((pi - pc * (1.0 + uc * uc / (gas * tc))).abs() < 64.0 * eps * pi);
        assert!(
            (3.5 * gas * tc + uc * uc / 2.0 - 3.5 * gas * 3000.0).abs() < 64.0 * eps * gas * 3000.0
        );
        let flux_c = pc * uc / tc;
        let flux_t = r.p_inf_ratio.to_f64() * gas / r.rocket.cstar.to_f64();
        assert!((flux_t / flux_c - area).abs() < 128.0 * eps * area);
        assert!(r.injector.velocity == T::ZERO && r.combustor.p_ratio < r.injector.p_ratio);
        for v in ni.into_iter().chain(nc).chain(ne) {
            assert!((v.to_f64() - 1.0).abs() < 64.0 * eps);
        }
        if area > 9999.0 {
            let infinite = ricemath_combustion::rocket_shifting(
                &sys,
                &mass,
                args.h_r,
                args.pinj_ratio,
                args.pinj_pe,
                &Options::default(),
                &mut ne,
                &mut work,
            )
            .unwrap();
            assert!(
                (r.rocket.velocity_exit / infinite.velocity_exit - T::ONE)
                    .abs()
                    .to_f64()
                    < 64.0 * eps
            );
            assert!((r.p_inf_ratio / args.pinj_ratio - T::ONE).abs().to_f64() < 64.0 * eps);
        }
    }
}
#[test]
fn balances_and_infinite_limit_f64() {
    balances::<f64>();
}
#[test]
fn balances_and_infinite_limit_f32() {
    balances::<f32>();
}

#[test]
fn invalid_arguments_and_options() {
    let sp = species::<f64>();
    let sys = System::new(&sp, &[1.0], &[1.0]).unwrap();
    let (mut ni, mut nc, mut ne, mut work) = ([0.0], [0.0], [0.0], [0.0; 8]);
    for name in [
        "h_r",
        "pinj_ratio",
        "pinj_pe",
        "ac_at",
        "molar_mass",
        "n_injector",
        "n_combustor",
        "n_exit",
        "work",
        "tol",
        "max_iter",
    ] {
        let mut args = input(2.0);
        let mut mass = [0.028];
        let mut options = Options::default();
        match name {
            "h_r" => args.h_r = f64::NAN,
            "pinj_ratio" => args.pinj_ratio = 0.0,
            "pinj_pe" => args.pinj_pe = 1.0,
            "ac_at" => args.ac_at = 0.99,
            "molar_mass" => mass[0] = 0.0,
            "tol" => options.tol = 0.0,
            "max_iter" => options.max_iter = 0,
            _ => (),
        }
        let result = rocket_finite_area_with_options(
            &sys,
            &mass,
            args,
            &options,
            if name == "n_injector" {
                &mut []
            } else {
                &mut ni
            },
            if name == "n_combustor" {
                &mut []
            } else {
                &mut nc
            },
            if name == "n_exit" { &mut [] } else { &mut ne },
            if name == "work" { &mut [] } else { &mut work },
        );
        assert!(
            matches!(result, Err(Error::InvalidInput { name: actual, .. }) if actual == name),
            "{name}: {result:?}"
        );
    }
}

fn values<T: Float>(
    r: ricemath_combustion::rocket_finite_area::FiniteAreaRocket<T>,
    ni: &[T],
    nc: &[T],
    ne: &[T],
) -> Vec<T> {
    let mut actual = vec![
        r.injector.t,
        r.injector.p_ratio,
        r.injector.velocity,
        r.injector.n_total,
        r.combustor.t,
        r.combustor.p_ratio,
        r.combustor.velocity,
        r.combustor.n_total,
        r.p_inf_ratio,
        r.rocket.t_chamber,
        r.rocket.t_throat,
        r.rocket.pt_pc,
        r.rocket.t_exit,
        r.rocket.velocity_exit,
        r.rocket.area_ratio,
        r.rocket.cstar,
        r.rocket.cf,
        r.rocket.isp_vacuum,
    ];
    actual.extend([ni.get(1), nc.get(1), ne.get(1)].map(|v| v.copied().unwrap_or(T::ZERO)));
    actual
}

fn state_balances<T: Float>(
    sp: &[Nasa7<T>],
    r: ricemath_combustion::rocket_finite_area::FiniteAreaRocket<T>,
    args: FiniteAreaInput<T>,
    compositions: [&[T]; 3],
    rtol: f64,
) {
    let [ni, nc, ne] = compositions;
    // Given an equilibrium FAC, when states are replayed, then conserve energy and entropy.
    let h0 = ricemath_combustion::mixture_h_r(sp, ni, r.injector.t)
        .unwrap()
        .to_f64();
    let hc = ricemath_combustion::mixture_h_r(sp, nc, r.combustor.t)
        .unwrap()
        .to_f64();
    let kinetic =
        r.combustor.velocity.to_f64().powi(2) * 0.028 / (2.0 * ricemath_combustion::GAS_CONSTANT);
    assert!((hc + kinetic - h0).abs() < rtol * h0.abs());
    let sc = ricemath_combustion::mixture_s_r(sp, nc, r.combustor.t, r.combustor.p_ratio)
        .unwrap()
        .to_f64();
    let se =
        ricemath_combustion::mixture_s_r(sp, ne, r.rocket.t_exit, args.pinj_ratio / args.pinj_pe)
            .unwrap()
            .to_f64();
    assert!((sc - se).abs() < rtol * sc.abs());
}

fn replay<T: Float>(text: &str) {
    let mut rows = 0;
    let mut independent = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let cols: Vec<_> = line.split('\t').collect();
        let mode: usize = cols[1].parse().unwrap();
        let mut sp = species::<T>().to_vec();
        if mode == 1 {
            let a = [3.5, 0.0001, 0.0, 0.0, 0.0, 0.0, 0.0].map(T::from_f64);
            let b = [4.0, 0.0002, 0.0, 0.0, 0.0, 1000.0, -3.0].map(T::from_f64);
            sp = [a, b]
                .map(|c| {
                    Nasa7::new(
                        T::from_f64(100.0),
                        T::from_f64(1000.0),
                        T::from_f64(6000.0),
                        c,
                        c,
                    )
                    .unwrap()
                })
                .to_vec();
        }
        let formula = vec![T::ONE; sp.len()];
        let totals = [T::ONE];
        let system = System::new(&sp, &formula, &totals).unwrap();
        let mass = vec![T::from_f64(0.028); sp.len()];
        let args = FiniteAreaInput {
            ac_at: T::from_f64(cols[2].parse().unwrap()),
            h_r: T::from_f64(cols[3].parse().unwrap()),
            pinj_ratio: T::from_f64(cols[4].parse().unwrap()),
            pinj_pe: T::from_f64(cols[5].parse().unwrap()),
        };
        let (mut ni, mut nc, mut ne) = (
            vec![T::ZERO; sp.len()],
            vec![T::ZERO; sp.len()],
            vec![T::ZERO; sp.len()],
        );
        let mut work = vec![T::ZERO; ricemath_combustion::equilibrium_work_len(1, sp.len())];
        let r = rocket_finite_area(&system, &mass, args, &mut ni, &mut nc, &mut ne, &mut work)
            .unwrap_or_else(|e| panic!("mode {mode}, input {args:?}: {e:?}"));
        let actual = values(r, &ni, &nc, &ne);
        let oracle: Vec<f64> = cols[6].split(',').map(|s| s.parse().unwrap()).collect();
        let rtol: f64 = cols[8].parse().unwrap();
        assert_eq!(actual.len(), oracle.len());
        for (i, (&value, &o)) in actual.iter().zip(&oracle).enumerate() {
            assert!(
                (value.to_f64() - o).abs() <= rtol * o.abs().max(1.0),
                "mode {mode}, area {:?}, index {i}: {value:?} vs {o}",
                args.ac_at
            );
        }
        if cols[7] != "-" {
            for (x, &o) in cols[7].split(',').zip(&oracle) {
                assert!((x.parse::<f64>().unwrap() - o).abs() <= 1e-7 * o.abs().max(1.0));
            }
            independent += 1;
        }
        state_balances(&sp, r, args, [&ni, &nc, &ne], rtol);
        rows += 1;
    }
    assert_eq!(rows, 20);
    assert_eq!(independent, 16);
}
#[test]
fn independent_balances_f64() {
    replay::<f64>(include_str!("data/rocket_finite_area.tsv"));
}
#[test]
fn independent_balances_f32() {
    replay::<f32>(include_str!("data/rocket_finite_area_f32.tsv"));
}

#[test]
fn finite_limits_errors_and_validation_order() {
    let sp = species::<f64>();
    let sys = System::new(&sp, &[1.0], &[1.0]).unwrap();
    let (mut ni, mut nc, mut ne, mut work) = ([0.0], [0.0], [0.0], [0.0; 8]);
    for field in ["pinj_ratio", "pinj_pe", "ac_at"] {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
            let mut args = input(2.0);
            match field {
                "pinj_ratio" => args.pinj_ratio = value,
                "pinj_pe" => args.pinj_pe = value,
                _ => args.ac_at = value,
            }
            let error =
                rocket_finite_area(&sys, &[0.028], args, &mut ni, &mut nc, &mut ne, &mut work);
            assert!(matches!(error, Err(Error::InvalidInput { name, .. }) if name == field));
        }
    }
    let mut args = input(2.0);
    args.h_r = f64::NAN;
    assert!(matches!(
        rocket_finite_area(&sys, &[], args, &mut ni, &mut nc, &mut ne, &mut work),
        Err(Error::InvalidInput {
            name: "molar_mass",
            ..
        })
    ));
    args = input(2.0);
    args.pinj_pe = 1.01;
    assert!(matches!(
        rocket_finite_area(&sys, &[0.028], args, &mut ni, &mut nc, &mut ne, &mut work),
        Err(Error::InvalidInput {
            name: "pinj_pe",
            ..
        })
    ));
    args = input(2.0);
    args.h_r = 1e9;
    assert!(matches!(
        rocket_finite_area(&sys, &[0.028], args, &mut ni, &mut nc, &mut ne, &mut work),
        Err(Error::NoSolution { .. })
    ));
    // Given explicit defaults, when used, then the plain call has identical bits.
    args = input(2.0);
    let plain =
        rocket_finite_area(&sys, &[0.028], args, &mut ni, &mut nc, &mut ne, &mut work).unwrap();
    ni.fill(0.0);
    nc.fill(0.0);
    ne.fill(0.0);
    let explicit = rocket_finite_area_with_options(
        &sys,
        &[0.028],
        args,
        &Options::default(),
        &mut ni,
        &mut nc,
        &mut ne,
        &mut work,
    )
    .unwrap();
    assert_eq!(
        values(plain, &ni, &nc, &ne)
            .iter()
            .map(|v| v.to_bits())
            .collect::<Vec<_>>(),
        values(explicit, &ni, &nc, &ne)
            .iter()
            .map(|v| v.to_bits())
            .collect::<Vec<_>>()
    );
}

#[test]
fn dissociation_conserves_elements_and_mass() {
    let coefs = [
        [3.5, 0., 0., 0., 0., -5000., 2.],
        [2.5, 0., 0., 0., 0., 0., 0.],
    ];
    let sp = coefs.map(|c| Nasa7::new(100.0_f64, 1000., 6000., c, c).unwrap());
    let sys = System::new(&sp, &[2., 1.], &[2.]).unwrap();
    let (mut ni, mut nc, mut ne, mut work) = ([0.; 2], [0.; 2], [0.; 2], [0.; 10]);
    let args = FiniteAreaInput {
        h_r: 7000.,
        pinj_ratio: 10.,
        pinj_pe: 20.,
        ac_at: 3.,
    };
    let r = rocket_finite_area(
        &sys,
        &[0.028, 0.014],
        args,
        &mut ni,
        &mut nc,
        &mut ne,
        &mut work,
    )
    .unwrap();
    for n in [ni, nc, ne] {
        assert!((2. * n[0] + n[1] - 2.).abs() < 1e-8);
        assert!((0.028 * n[0] + 0.014 * n[1] - 0.028).abs() < 1e-10);
    }
    assert!((ni[1] - ne[1]).abs() > 1e-3);
    let density_c = r.combustor.p_ratio * 0.028
        / (r.combustor.n_total * r.combustor.t * ricemath_combustion::GAS_CONSTANT);
    assert!(
        (r.combustor.p_ratio + density_c * r.combustor.velocity.powi(2) - args.pinj_ratio).abs()
            < 1e-8
    );
}
