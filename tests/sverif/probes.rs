//! Fresh two-precision property probes; all species are synthetic caller inputs.
use super::*;
use ricemath_combustion::{
    Error, Float, Nasa7, Options, System, equilibrium_tp, equilibrium_work_len, solve_dense,
};

macro_rules! both {
    ($t:ident, $body:block) => {{
        type $t = f64;
        $body
    }
    {
        type $t = f32;
        $body
    }};
}

fn close<T: Float>(actual: T, expected: T, scale: T) {
    assert!(
        (actual - expected).abs() <= T::from_f64(32.0) * T::EPSILON * scale,
        "actual {actual:?}, expected {expected:?}, scale {scale:?}"
    );
}

#[test]
fn d4_2_scaling_and_inverse_round_trips() {
    both!(T, {
        let sp = species::<T>();
        let n = [0.37, 1.13, 0.19, 0.41].map(T::from_f64);
        let scaled = n.map(|v| v * T::TWO);
        let t = T::from_f64(1733.0);
        for function in [mixture_cp_r, mixture_h_r, mixture_u_r] {
            let base = function(&sp, &n, t).unwrap();
            close(
                function(&sp, &scaled, t).unwrap(),
                T::TWO * base,
                T::TWO * base.abs(),
            );
        }
        let h = mixture_h_r(&sp, &n, t).unwrap();
        let s = mixture_s_r(&sp, &n, t, T::ONE).unwrap();
        close(
            mixture_s_r(&sp, &scaled, t, T::ONE).unwrap(),
            T::TWO * s,
            T::TWO * s.abs(),
        );
        close(temperature_from_enthalpy(&sp, &n, h).unwrap(), t, t);
        close(temperature_from_entropy(&sp, &n, s, T::ONE).unwrap(), t, t);
    });
}

#[test]
fn d4_3_pressure_and_zero_species() {
    both!(T, {
        let sp = species::<T>();
        let n = [0.37, 1.13, 0.19, 0.0].map(T::from_f64);
        let t = T::from_f64(1733.0);
        let s = mixture_s_r(&sp, &n, t, T::ONE).unwrap();
        let ten = T::from_f64(10.0);
        let expected = s - n.iter().copied().fold(T::ZERO, |a, b| a + b) * ten.ln();
        close(mixture_s_r(&sp, &n, t, ten).unwrap(), expected, s.abs());
        assert_eq!(mixture_s_r(&sp[..3], &n[..3], t, T::ONE).unwrap(), s);
    });
}

#[test]
fn d4_4_balance_and_stoichiometry() {
    both!(T, {
        let matrix = [2.0, 0.0, 2.0, 0.0, 2.0, 1.0].map(T::from_f64);
        let mut a = [T::ZERO; 2];
        let mut b = a;
        element_totals(&matrix, &[T::ONE, T::ONE / T::TWO, T::ZERO], &mut a).unwrap();
        element_totals(&matrix, &[T::ZERO, T::ZERO, T::ONE], &mut b).unwrap();
        assert_eq!(a, b);
        let valence = [T::ONE, -T::TWO];
        let fuel = [T::ONE, T::ZERO];
        let ox = [T::ZERO, T::ONE];
        let ratio = stoichiometric_ratio(&valence, &fuel, &ox).unwrap();
        close(
            equivalence_ratio(&valence, &fuel, &ox, ratio).unwrap(),
            T::ONE,
            T::ONE,
        );
    });
}

#[test]
fn d4_5_and_6_reaction_identities() {
    both!(T, {
        let sp = species::<T>();
        let nu = [-0.7, 0.0, 0.7, 0.0].map(T::from_f64);
        let reverse = nu.map(|v| -v);
        let t = T::from_f64(1733.0);
        for function in [reaction_h_r, reaction_s_r, reaction_cp_r, reaction_ln_kp] {
            let value = function(&sp, &nu, t).unwrap();
            close(function(&sp, &reverse, t).unwrap(), -value, value.abs());
        }
        let h = reaction_h_r(&sp, &nu, t).unwrap() / t;
        let s = reaction_s_r(&sp, &nu, t).unwrap();
        let kp = reaction_ln_kp(&sp, &nu, t).unwrap();
        close(kp, s - h, s.abs() + h.abs());
        assert_eq!(
            reaction_ln_kc(&sp, &nu, t, T::from_f64(73123.0)).unwrap(),
            kp
        );
    });
}

#[test]
fn d4_7_permuted_dense_residual() {
    both!(T, {
        let original = [3.7, 0.2, -0.4, 2.9].map(T::from_f64);
        let rhs = [1.3, -0.7].map(T::from_f64);
        let mut a = original;
        let mut x = rhs;
        solve_dense(2, &mut a, &mut x).unwrap();
        let mut permuted = [original[2], original[3], original[0], original[1]];
        let mut y = [rhs[1], rhs[0]];
        solve_dense(2, &mut permuted, &mut y).unwrap();
        for (v, w) in x.iter().zip(y) {
            close(*v, w, v.abs() + w.abs());
        }
        for (row, target) in original.chunks_exact(2).zip(rhs) {
            let lhs = row[0] * x[0] + row[1] * x[1];
            close(
                lhs,
                target,
                (row[0] * x[0]).abs() + (row[1] * x[1]).abs() + target.abs(),
            );
        }
    });
}

#[test]
fn d4_8_and_10_equilibrium_balance_and_starts() {
    both!(T, {
        let sp = species::<T>();
        let atoms = [2.0, 0.0, 2.0, 1.0, 0.0, 2.0, 1.0, 1.0].map(T::from_f64);
        let totals = [2.31, 1.17].map(T::from_f64);
        let sys = System::new(&sp, &atoms, &totals).unwrap();
        let opts = Options::default();
        let mut n = [T::ZERO; 4];
        let mut work = [T::ZERO; 20];
        let t = T::from_f64(2733.0);
        let result = equilibrium_tp(&sys, t, T::ONE, &opts, &mut n, &mut work).unwrap();
        let tol = if T::EPSILON.to_f64() > 1e-10 {
            0.002
        } else {
            1e-9
        };
        let bound = T::from_f64(tol);
        for (row, target) in atoms.chunks_exact(4).zip(totals) {
            let value = row.iter().zip(n).fold(T::ZERO, |a, (b, c)| a + *b * c);
            assert!((value - target).abs() <= bound * target);
        }
        close(
            n.iter().copied().fold(T::ZERO, |a, b| a + b),
            result.n_total,
            result.n_total,
        );
        close(
            n.iter()
                .copied()
                .fold(T::ZERO, |a, b| a + b / result.n_total),
            T::ONE,
            T::ONE,
        );
        let original = n;
        for (index, start) in [original, original.map(|v| T::TWO * v), [T::ONE; 4]]
            .into_iter()
            .enumerate()
        {
            n = start;
            let warm = equilibrium_tp(&sys, t, T::ONE, &opts, &mut n, &mut work).unwrap();
            if index == 0 {
                assert!(warm.iterations <= 3);
            }
            for (actual, expected) in n.iter().zip(original) {
                assert!(
                    (*actual - expected).abs()
                        <= bound * expected.abs() + bound * result.n_total / T::from_f64(1000.0)
                );
            }
        }
    });
}

#[test]
fn d4_13_loss_identity_and_preheat_round_trip() {
    both!(T, {
        let sp = species::<T>();
        let r = [1.0, 2.5, 0.0, 0.0].map(T::from_f64);
        let p = [0.0, 2.0, 1.0, 0.0].map(T::from_f64);
        let t = T::from_f64(713.0);
        let flame = flame_temperature_hp(&sp, &r, t, &p).unwrap();
        assert_eq!(
            flame_temperature_hp_loss(&sp, &r, t, &p, T::ZERO).unwrap(),
            flame
        );
        assert!(flame_temperature_hp_loss(&sp, &r, t, &p, T::from_f64(500.0)).unwrap() < flame);
        close(
            preheat_temperature_hp(&sp, &r, &p, flame).unwrap(),
            t,
            t + flame,
        );
    });
}

#[test]
fn d4_14_nozzle_round_trips_and_matched_pressure() {
    both!(T, {
        let g = T::from_f64(1.37);
        for (m, branch) in [(0.43, false), (1.73, true), (4.31, true)] {
            let mach = T::from_f64(m);
            let area = area_ratio_from_mach(g, mach).unwrap();
            close(mach_from_area_ratio(g, area, branch).unwrap(), mach, mach);
        }
        assert_eq!(
            area_ratio_from_mach(g, T::ONE).unwrap().to_bits(),
            T::ONE.to_bits()
        );
        let p = T::from_f64(0.037);
        let r = T::from_f64(287.3);
        let t = T::from_f64(3013.0);
        let expected =
            exhaust_velocity(g, r, t, p).unwrap() / characteristic_velocity(g, r, t).unwrap();
        close(
            thrust_coefficient(g, p, p, T::TWO).unwrap(),
            expected,
            expected,
        );
    });
}

#[test]
fn d4_17_kinetic_identities() {
    both!(T, {
        let k = T::from_f64(2.3);
        assert_eq!(
            arrhenius_rate(k, T::ZERO, T::ZERO, T::from_f64(713.0)).unwrap(),
            k
        );
        let c = [T::from_f64(0.37), T::from_f64(1.13)];
        let nu = [-T::ONE, T::ONE];
        let kr = T::from_f64(0.71);
        close(
            rate_of_progress(k, kr, &c, &nu).unwrap(),
            -rate_of_progress(kr, k, &c, &[T::ONE, -T::ONE]).unwrap(),
            k + kr,
        );
        let eq = [T::ONE, k / kr];
        close(rate_of_progress(k, kr, &eq, &nu).unwrap(), T::ZERO, k + k);
        assert!(
            arrhenius_rate(k, T::ZERO, T::from_f64(913.0), T::from_f64(1733.0)).unwrap()
                > arrhenius_rate(k, T::ZERO, T::from_f64(913.0), T::from_f64(713.0)).unwrap()
        );
    });
}

#[test]
fn d4_18_and_19_shock_and_cj_limits() {
    both!(T, {
        let g = T::from_f64(1.37);
        assert!(
            cj_detonation(g, T::ZERO)
                .unwrap()
                .iter()
                .all(|v| v.to_bits() == T::ONE.to_bits())
        );
        assert!(
            normal_shock(g, T::ONE)
                .unwrap()
                .iter()
                .all(|v| v.to_bits() == T::ONE.to_bits())
        );
        let mut prev_m = T::ONE;
        let mut prev_p = T::ONE;
        for q in [0.13, 1.73, 4.31] {
            let v = cj_detonation(g, T::from_f64(q)).unwrap();
            assert!(v[0] > prev_m && v[1] > prev_p && v[2] > T::ONE);
            assert!((v[3] - v[1] / v[2]).abs() <= T::from_f64(8.0) * T::EPSILON * v[3]);
            prev_m = v[0];
            prev_p = v[1];
        }
        let mut prev_stag = T::ONE;
        for m in [1.0001, 1.73, 4.31] {
            let mach = T::from_f64(m);
            let v = normal_shock(g, mach).unwrap();
            assert!(v[0] < T::ONE && v[4] <= prev_stag);
            close(mach_from_shock_pressure_ratio(g, v[1]).unwrap(), mach, mach);
            prev_stag = v[4];
        }
    });
}

#[test]
fn d3_6_zero_species_still_checks_temperature() {
    both!(T, {
        let wide = Nasa7::new(
            T::from_f64(200.0),
            T::from_f64(1000.0),
            T::from_f64(6000.0),
            [T::ONE; 7],
            [T::ONE; 7],
        )
        .unwrap();
        let narrow = Nasa7::new(
            T::from_f64(400.0),
            T::from_f64(1000.0),
            T::from_f64(2000.0),
            [T::ONE; 7],
            [T::ONE; 7],
        )
        .unwrap();
        let sp = [wide, narrow];
        let n = [T::ONE, T::ZERO];
        let t = T::from_f64(300.0);
        for function in [
            mixture_cp_r,
            mixture_h_r,
            reaction_h_r,
            reaction_cp_r,
            reaction_s_r,
            reaction_ln_kp,
        ] {
            assert_eq!(function(&sp, &n, t), Err(Error::OutOfRange { name: "t" }));
        }
    });
}

#[test]
fn d3_8_workspace_and_d3_10_iteration_limit() {
    both!(T, {
        assert_eq!(equilibrium_work_len(2, 4), 20);
        let sp = species::<T>();
        let atoms = [2.0, 0.0, 2.0, 1.0, 0.0, 2.0, 1.0, 1.0].map(T::from_f64);
        let totals = [2.31, 1.17].map(T::from_f64);
        let sys = System::new(&sp, &atoms, &totals).unwrap();
        let t = T::from_f64(2733.0);
        let mut n = [T::ZERO; 4];
        let mut work = [T::ZERO; 20];
        let mut opts = Options::default();
        assert!(matches!(
            equilibrium_tp(&sys, t, T::ONE, &opts, &mut n[..3], &mut work),
            Err(Error::InvalidInput { name: "n", .. })
        ));
        assert!(matches!(
            equilibrium_tp(&sys, t, T::ONE, &opts, &mut n, &mut work[..19]),
            Err(Error::InvalidInput { name: "work", .. })
        ));
        opts.max_iter = 1;
        assert_eq!(
            equilibrium_tp(&sys, t, T::ONE, &opts, &mut n, &mut work),
            Err(Error::NoConvergence { iterations: 1 })
        );
    });
}
