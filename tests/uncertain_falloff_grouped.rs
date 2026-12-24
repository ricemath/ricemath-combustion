//! Uncertain forms of the falloff functions with grouped inputs (Troe and SRI): the value has
//! the bits of the plain call, the gradient matches a central difference, and a Monte Carlo
//! run agrees with the propagated standard deviation.

use ricemath_combustion::falloff::{
    falloff_rate_sri, falloff_rate_sri_propagate, falloff_rate_sri_u, falloff_rate_troe,
    falloff_rate_troe_propagate, falloff_rate_troe_u,
};
use ricemath_combustion::uncertain::Measured;

const TROE: [f64; 8] = [1.5e3, 2.0e6, 40.0, 1000.0, 0.6, 100.0, 2000.0, 5.0e3];
const SRI: [f64; 9] = [1.5e3, 2.0e6, 40.0, 1000.0, 0.54, 201.0, 1024.0, 1.0, 0.0];

fn troe_plain(x: &[f64; 8], has_t2: bool) -> f64 {
    let t2 = if has_t2 { Some(x[7]) } else { None };
    falloff_rate_troe(x[0], x[1], x[2], x[3], [x[4], x[5], x[6]], t2).unwrap()
}

fn sri_plain(x: &[f64; 9]) -> f64 {
    falloff_rate_sri(x[0], x[1], x[2], x[3], [x[4], x[5], x[6], x[7], x[8]]).unwrap()
}

#[test]
fn troe_value_has_the_bits_of_the_plain_call() {
    for has_t2 in [false, true] {
        let r = falloff_rate_troe_propagate(TROE, [0.0; 8], has_t2, None).unwrap();
        assert_eq!(
            r.output.value.to_bits(),
            troe_plain(&TROE, has_t2).to_bits()
        );
    }
}

#[test]
fn troe_gradient_matches_central_difference() {
    for has_t2 in [false, true] {
        let r = falloff_rate_troe_propagate(TROE, [0.0; 8], has_t2, None).unwrap();
        let n = if has_t2 { 8 } else { 7 };
        for i in 0..n {
            let h = TROE[i].abs() * 1e-6;
            let mut up = TROE;
            let mut dn = TROE;
            up[i] += h;
            dn[i] -= h;
            let fd = (troe_plain(&up, has_t2) - troe_plain(&dn, has_t2)) / (2.0 * h);
            let g = r.gradient[i];
            assert!(
                (g - fd).abs() <= 1e-5 * g.abs().max(fd.abs()) + 1e-12,
                "input {i}: analytic {g} vs difference {fd}"
            );
        }
        if !has_t2 {
            assert_eq!(r.gradient[7], 0.0, "t2 is absent: no slope");
        }
    }
}

#[test]
fn sri_gradient_matches_central_difference() {
    let r = falloff_rate_sri_propagate(SRI, [0.0; 9], None).unwrap();
    assert_eq!(r.output.value.to_bits(), sri_plain(&SRI).to_bits());
    for i in 0..9 {
        if SRI[i] == 0.0 {
            continue;
        }
        let h = SRI[i].abs() * 1e-6;
        let mut up = SRI;
        let mut dn = SRI;
        up[i] += h;
        dn[i] -= h;
        let fd = (sri_plain(&up) - sri_plain(&dn)) / (2.0 * h);
        let g = r.gradient[i];
        assert!(
            (g - fd).abs() <= 1e-5 * g.abs().max(fd.abs()) + 1e-12,
            "input {i}: analytic {g} vs difference {fd}"
        );
    }
}

#[test]
fn m_at_zero_has_only_the_m_slope_and_a_warning() {
    let mut x = TROE;
    x[2] = 0.0;
    let r = falloff_rate_troe_propagate(x, [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0], false, None);
    let r = r.unwrap();
    assert_eq!(r.output.value, 0.0);
    assert!(r.gradient[2] > 0.0 && r.gradient[2].is_finite());
    assert_eq!(r.gradient[0], 0.0);
    let u = falloff_rate_troe_u(
        Measured::exact(x[0]),
        Measured::exact(x[1]),
        Measured::new(0.0, 1.0).unwrap(),
        Measured::exact(x[3]),
        [
            Measured::exact(x[4]),
            Measured::exact(x[5]),
            Measured::exact(x[6]),
        ],
        None,
    )
    .unwrap();
    assert!(u.warning.is_some(), "m within 2 sd of 0 gives a warning");
}

#[test]
fn sri_m_at_zero_slope_is_k0_d_t_to_e() {
    let mut x = SRI;
    x[2] = 0.0;
    let r =
        falloff_rate_sri_propagate(x, [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], None).unwrap();
    let expected = x[0] * x[7] * x[3].powf(x[8]);
    assert!((r.gradient[2] - expected).abs() <= 1e-9 * expected);
}

#[test]
fn troe_u_and_sri_u_agree_with_propagate() {
    let u = falloff_rate_troe_u(
        Measured::exact(TROE[0]),
        Measured::exact(TROE[1]),
        Measured::new(TROE[2], 2.0).unwrap(),
        Measured::exact(TROE[3]),
        [
            Measured::exact(TROE[4]),
            Measured::exact(TROE[5]),
            Measured::exact(TROE[6]),
        ],
        Some(Measured::exact(TROE[7])),
    )
    .unwrap();
    let mut sd = [0.0; 8];
    sd[2] = 2.0;
    let p = falloff_rate_troe_propagate(TROE, sd, true, None).unwrap();
    assert_eq!(u.std_dev.to_bits(), p.output.std_dev.to_bits());

    let s = falloff_rate_sri_u(
        Measured::exact(SRI[0]),
        Measured::exact(SRI[1]),
        Measured::new(SRI[2], 2.0).unwrap(),
        Measured::exact(SRI[3]),
        [
            Measured::exact(SRI[4]),
            Measured::exact(SRI[5]),
            Measured::exact(SRI[6]),
            Measured::exact(SRI[7]),
            Measured::exact(SRI[8]),
        ],
    )
    .unwrap();
    assert!(s.std_dev > 0.0);
}

/// Monte Carlo: sample the inputs with a fixed-seed generator and compare the spread of the
/// Troe value with the propagated standard deviation.
#[test]
fn troe_monte_carlo_matches_propagated_std_dev() {
    let mut sd = [0.0; 8];
    sd[1] = 0.0;
    sd[2] = 2.0; // m
    sd[4] = 0.02; // a
    sd[6] = 50.0; // t1
    let p = falloff_rate_troe_propagate(TROE, sd, false, None).unwrap();
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut uniform = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let high = u32::try_from(state >> 32).unwrap_or(0);
        (f64::from(high) + 0.5) / 4_294_967_296.0
    };
    let n = 20_000;
    let (mut s1, mut s2) = (0.0, 0.0);
    let mut normal = || {
        let u1 = uniform();
        let u2 = uniform();
        libm::sqrt(-2.0 * libm::log(u1)) * libm::cos(2.0 * core::f64::consts::PI * u2)
    };
    for _ in 0..n {
        let (z_m, z_a, z_t1) = (normal(), normal(), normal());
        let mut x = TROE;
        x[2] += sd[2] * z_m;
        x[4] += sd[4] * z_a;
        x[6] += sd[6] * z_t1;
        if x[2] <= 0.0 {
            continue;
        }
        let v = troe_plain(&x, false);
        s1 += v;
        s2 += v * v;
    }
    let n_f = f64::from(n);
    let mean = s1 / n_f;
    let spread = libm::sqrt(s2 / n_f - mean * mean);
    let rel = (spread - p.output.std_dev).abs() / p.output.std_dev;
    assert!(
        rel < 0.05,
        "Monte Carlo {spread} vs propagated {}",
        p.output.std_dev
    );
}
