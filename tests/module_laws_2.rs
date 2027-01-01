//! Laws with a fixed seed for the modules reaction, reflected_shock and four rocket modules.
#![cfg(test)]

use ricemath_combustion::equilibrium_tp::equilibrium_work_len;
use ricemath_combustion::reaction::{
    arrhenius_rate, element_totals, rate_of_progress, reaction_cp_r, reaction_h_r, reaction_ln_kc,
    reaction_ln_kp, reaction_s_r, reverse_rate_constant,
};
use ricemath_combustion::reflected_shock::reflected_shock;
use ricemath_combustion::rocket_finite_area::{FiniteAreaInput, rocket_finite_area};
use ricemath_combustion::rocket_frozen::{frozen_gamma, frozen_sound_speed, rocket_frozen};
use ricemath_combustion::rocket_gamma::{
    area_ratio_from_mach, characteristic_velocity, exhaust_velocity, normal_shock,
    pressure_ratio_from_mach, thrust_coefficient,
};
use ricemath_combustion::rocket_shifting::rocket_shifting;
use ricemath_combustion::{GAS_CONSTANT, Nasa7, Options, System};

const MODULES: [&str; 6] = [
    "reaction",
    "reflected_shock",
    "rocket_finite_area",
    "rocket_frozen",
    "rocket_gamma",
    "rocket_shifting",
];

#[test]
fn each_listed_module_has_a_law_or_a_reason() {
    let text = include_str!("module_laws_2.rs");
    for module in MODULES {
        let has_test = text.contains(&format!("\nfn {module}_"));
        let has_reason = text.lines().any(|line| {
            line.starts_with(&format!("// no law: {module} | "))
                || line.starts_with(&format!("// law elsewhere: {module} | "))
        });
        assert!(has_test || has_reason, "{module}: no law and no reason");
    }
}

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
    /// A whole number in `low..=high`.
    fn whole(&mut self, low: u32, high: u32) -> u32 {
        let span = f64::from(high - low + 1);
        low + (self.number(0.0, span) as u32).min(high - low)
    }
}

/// Runs `check` on `cases` random draws; the message of a failure names the seed and the case.
fn run(seed: u64, cases: u32, mut check: impl FnMut(&mut Random, &str)) {
    let mut random = Random(seed);
    for case in 0..cases {
        check(&mut random, &format!("seed {seed} case {case}"));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * (want.abs() + 1e-300),
        "{what}: {got:e}, not {want:e}"
    );
}

/// Closeness that allows an absolute part, for sums that can cancel.
fn close_abs(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * (want.abs() + 1.0),
        "{what}: {got:e}, not {want:e}"
    );
}

/// A species with constant `cp/R`.
fn constant_cp(cp: f64, h: f64, s: f64) -> Nasa7<f64> {
    let c = [cp, 0.0, 0.0, 0.0, 0.0, h, s];
    Nasa7::new(100.0, 1000.0, 6000.0, c, c).unwrap()
}

fn three_species() -> [Nasa7<f64>; 3] {
    [
        constant_cp(3.5, -1000.0, 5.0),
        constant_cp(2.5, 20000.0, 3.0),
        constant_cp(4.5, -8000.0, 6.0),
    ]
}

// Tolerance source: docs/methods/reaction.md (sums of species terms, double precision);
// a scale by whole numbers and a sign change move each term by at most a few ulp, so 1e-12.
#[test]
fn reaction_thermo_sums_change_sign_and_scale_with_the_coefficients() {
    let thermo = three_species();
    run(101, CASES, |r, at| {
        let nu = [
            r.number(-2.0, 2.0),
            r.number(-2.0, 2.0),
            r.number(-2.0, 2.0),
        ];
        let t = r.number(300.0, 3000.0);
        let back = nu.map(|v| -v);
        let twice = nu.map(|v| 2.0 * v);
        type F = fn(&[Nasa7<f64>], &[f64], f64) -> Result<f64, ricemath_combustion::Error>;
        let functions: [(&str, F); 4] = [
            ("h_r", reaction_h_r),
            ("s_r", reaction_s_r),
            ("cp_r", reaction_cp_r),
            ("ln_kp", reaction_ln_kp),
        ];
        for (name, f) in functions {
            let v = f(&thermo, &nu, t).unwrap();
            close_abs(
                &format!("{name} reversed {at}"),
                f(&thermo, &back, t).unwrap(),
                -v,
                1e-12,
            );
            close_abs(
                &format!("{name} twice {at}"),
                f(&thermo, &twice, t).unwrap(),
                2.0 * v,
                1e-12,
            );
        }
    });
}

// Tolerance source: docs/methods/reaction.md#reaction_ln_kc, the formula
// ln Kc = ln Kp - dn ln(R T / p_ref); a few operations in double precision, so 1e-11.
#[test]
fn reaction_ln_kc_is_ln_kp_shifted_by_the_mole_change() {
    let thermo = three_species();
    run(102, CASES, |r, at| {
        let nu = [
            r.number(-2.0, 2.0),
            r.number(-2.0, 2.0),
            r.number(-2.0, 2.0),
        ];
        let t = r.number(300.0, 3000.0);
        let p_ref = r.number(1e3, 1e6);
        let dn: f64 = nu.iter().sum();
        let kp = reaction_ln_kp(&thermo, &nu, t).unwrap();
        let want = kp - dn * (GAS_CONSTANT * t / p_ref).ln();
        close_abs(
            &format!("ln_kc {at}"),
            reaction_ln_kc(&thermo, &nu, t, p_ref).unwrap(),
            want,
            1e-11,
        );
    });
}

// Tolerance source: docs/methods/reaction.md#arrhenius_rate and #reverse_rate_constant
// (exp and ln in double precision); a round trip through exp and ln loses at most 1e-11.
#[test]
fn reaction_reverse_constant_times_kc_gives_back_the_forward_constant() {
    run(103, CASES, |r, at| {
        let a = r.number(1e-3, 1e6);
        let b = r.number(-2.0, 3.0);
        let ea_r = r.number(0.0, 20000.0);
        let t = r.number(300.0, 3000.0);
        let k = r.number(0.5, 8.0);
        let ln_kc = r.number(-20.0, 20.0);
        let kf = arrhenius_rate(a, b, ea_r, t).unwrap();
        close(
            &format!("scale {at}"),
            arrhenius_rate(k * a, b, ea_r, t).unwrap(),
            k * kf,
            1e-11,
        );
        let kr = reverse_rate_constant(kf, ln_kc).unwrap();
        close(&format!("round trip {at}"), kr * ln_kc.exp(), kf, 1e-11);
    });
}

// Tolerance source: docs/methods/reaction.md#rate_of_progress (products of powers, double
// precision); swapping the sides negates the result with the same terms, so 1e-12.
#[test]
fn reaction_rate_of_progress_changes_sign_when_the_sides_swap() {
    run(104, CASES, |r, at| {
        let len = r.whole(1, 6) as usize;
        let conc: Vec<f64> = (0..len).map(|_| r.number(0.0, 5.0)).collect();
        let nu: Vec<f64> = (0..len).map(|_| f64::from(r.whole(0, 4)) - 2.0).collect();
        let back: Vec<f64> = nu.iter().map(|v| -v).collect();
        let (kf, kr) = (r.number(0.0, 10.0), r.number(0.0, 10.0));
        let forward = rate_of_progress(kf, kr, &conc, &nu).unwrap();
        let swapped = rate_of_progress(kr, kf, &conc, &back).unwrap();
        close_abs(&format!("swap {at}"), swapped, -forward, 1e-12);
        close_abs(
            &format!("no rates {at}"),
            rate_of_progress(0.0, 0.0, &conc, &nu).unwrap(),
            0.0,
            0.0,
        );
    });
}

// Tolerance source: docs/methods/reaction.md#element_totals (sums of products); the result is
// linear in the moles, so the sum of two calls equals one call on the sum, to 1e-12.
#[test]
fn reaction_element_totals_are_linear_in_the_moles() {
    run(105, CASES, |r, at| {
        let species = r.whole(1, 6) as usize;
        let elements = r.whole(1, 4) as usize;
        let formula: Vec<f64> = (0..species * elements)
            .map(|_| f64::from(r.whole(0, 6)))
            .collect();
        let n1: Vec<f64> = (0..species).map(|_| r.number(0.0, 10.0)).collect();
        let n2: Vec<f64> = (0..species).map(|_| r.number(0.0, 10.0)).collect();
        let sum: Vec<f64> = n1.iter().zip(&n2).map(|(a, b)| a + b).collect();
        let (mut b1, mut b2, mut bs) = (
            vec![0.0; elements],
            vec![0.0; elements],
            vec![0.0; elements],
        );
        element_totals(&formula, &n1, &mut b1).unwrap();
        element_totals(&formula, &n2, &mut b2).unwrap();
        element_totals(&formula, &sum, &mut bs).unwrap();
        for e in 0..elements {
            close_abs(&format!("element {e} {at}"), bs[e], b1[e] + b2[e], 1e-12);
        }
    });
}

// Tolerance source: docs/methods/reflected_shock.md (closed form in double precision); the
// order of the outputs is exact in the model, so only a rounding slack of 1e-12 is allowed.
#[test]
fn reflected_shock_outputs_never_fall_when_the_mach_number_rises() {
    run(201, CASES, |r, at| {
        let gamma = r.number(1.05, 1.67);
        let low = r.number(1.0, 8.0);
        let high = low + r.number(0.0, 4.0);
        let a = reflected_shock(gamma, low).unwrap();
        let b = reflected_shock(gamma, high).unwrap();
        for i in 0..4 {
            assert!(
                b[i] >= a[i] * (1.0 - 1e-12),
                "output {i} fell: {a:?} {b:?} {at} gamma {gamma}"
            );
            assert!(a[i] >= 1.0 - 1e-12, "output {i} below 1: {a:?} {at}");
        }
        close(&format!("T ratio {at}"), a[3], a[1] / a[2], 1e-12);
    });
    assert_eq!(reflected_shock(1.4_f64, 1.0).unwrap(), [1.0; 4]);
}

// Tolerance source: docs/methods/rocket_gamma.md (closed forms, double precision); a few
// sqrt, exp and ln calls, so 1e-11.
#[test]
fn rocket_gamma_velocities_scale_with_the_square_root_of_temperature_and_gas_constant() {
    run(301, CASES, |r, at| {
        let gamma = r.number(1.05, 1.67);
        let gas = r.number(100.0, 800.0);
        let t = r.number(1000.0, 4000.0);
        let pe = r.number(0.001, 0.99);
        let u = exhaust_velocity(gamma, gas, t, pe).unwrap();
        close(
            &format!("u T {at}"),
            exhaust_velocity(gamma, gas, 4.0 * t, pe).unwrap(),
            2.0 * u,
            1e-11,
        );
        close(
            &format!("u R {at}"),
            exhaust_velocity(gamma, 4.0 * gas, t, pe).unwrap(),
            2.0 * u,
            1e-11,
        );
        let c = characteristic_velocity(gamma, gas, t).unwrap();
        close(
            &format!("c* {at}"),
            characteristic_velocity(gamma, gas, 4.0 * t).unwrap(),
            2.0 * c,
            1e-11,
        );
    });
}

// Tolerance source: docs/methods/rocket_gamma.md#thrust_coefficient: Cf = u_e/c* + (pe-pa)*eps
// with momentum thrust; the two sides differ in operations only, so 1e-10.
#[test]
fn rocket_gamma_thrust_coefficient_is_exhaust_over_cstar_plus_pressure_term() {
    run(302, CASES, |r, at| {
        let gamma = r.number(1.05, 1.67);
        let gas = r.number(100.0, 800.0);
        let t = r.number(1000.0, 4000.0);
        let pe = r.number(0.001, 0.99);
        let pa = r.number(0.0, 0.05);
        let eps = r.number(1.0, 200.0);
        let cf = thrust_coefficient(gamma, pe, pa, eps).unwrap();
        let u = exhaust_velocity(gamma, gas, t, pe).unwrap();
        let c = characteristic_velocity(gamma, gas, t).unwrap();
        close_abs(&format!("cf {at}"), cf, u / c + (pe - pa) * eps, 1e-10);
    });
}

// Tolerance source: docs/methods/rocket_gamma.md; the exit speed equals M times the exit sound
// speed with T_e = T_c / (1 + (gamma-1) M^2 / 2); double precision closed forms, so 1e-10.
#[test]
fn rocket_gamma_exhaust_velocity_at_the_pressure_of_a_mach_number_is_mach_times_sound_speed() {
    run(303, CASES, |r, at| {
        let gamma = r.number(1.05, 1.67);
        let gas = r.number(100.0, 800.0);
        let t = r.number(1000.0, 4000.0);
        let mach = r.number(0.2, 5.0);
        let pe = pressure_ratio_from_mach(gamma, mach).unwrap();
        let u = exhaust_velocity(gamma, gas, t, pe).unwrap();
        let te = t / (1.0 + (gamma - 1.0) / 2.0 * mach * mach);
        close(
            &format!("u {at}"),
            u,
            mach * (gamma * gas * te).sqrt(),
            1e-10,
        );
        // Area ratio is 1 at Mach 1 and at least 1 elsewhere.
        assert!(
            area_ratio_from_mach(gamma, mach).unwrap() >= 1.0 - 1e-12,
            "{at}"
        );
        close(
            &format!("A/A* {at}"),
            area_ratio_from_mach(gamma, 1.0).unwrap(),
            1.0,
            1e-12,
        );
    });
}

// Tolerance source: docs/methods/rocket_gamma.md#normal_shock (Rankine-Hugoniot, double
// precision). Continuity rho1 u1 = rho2 u2 with u = M sqrt(T) holds to 1e-10.
#[test]
fn rocket_gamma_normal_shock_conserves_mass_flow_and_loses_stagnation_pressure() {
    run(304, CASES, |r, at| {
        let gamma = r.number(1.05, 1.67);
        let mach = r.number(1.0, 10.0);
        let [m2, p, rho, t, p0] = normal_shock(gamma, mach).unwrap();
        close(
            &format!("continuity {at}"),
            rho * m2 * t.sqrt(),
            mach,
            1e-10,
        );
        close(&format!("state {at}"), p, rho * t, 1e-10);
        assert!(
            m2 <= 1.0 + 1e-12 && p0 <= 1.0 + 1e-12 && p >= 1.0 - 1e-12,
            "{at}: {m2} {p0} {p}"
        );
    });
}

/// Frozen species of constant `cp/R`, as used by the closed forms.
fn frozen_case(r: &mut Random) -> ([Nasa7<f64>; 3], [f64; 3], [f64; 3], [f64; 3]) {
    let cps = [r.number(2.5, 6.0), r.number(2.5, 6.0), r.number(2.5, 6.0)];
    let species = [
        constant_cp(cps[0], -1000.0, 5.0),
        constant_cp(cps[1], 20000.0, 3.0),
        constant_cp(cps[2], -8000.0, 6.0),
    ];
    let n = [r.number(0.1, 3.0), r.number(0.1, 3.0), r.number(0.1, 3.0)];
    let mass = [
        r.number(0.002, 0.05),
        r.number(0.002, 0.05),
        r.number(0.002, 0.05),
    ];
    (species, cps, n, mass)
}

// Tolerance source: docs/methods/rocket_frozen.md#frozen_gamma and #frozen_sound_speed:
// gamma = cp/(cp-1) in units of R, a = sqrt(gamma N R T / m); double precision, so 1e-12.
// Doubling all moles leaves the speed unchanged.
#[test]
fn rocket_frozen_gamma_and_sound_speed_follow_the_closed_forms() {
    run(401, CASES, |r, at| {
        let (species, cps, n, mass) = frozen_case(r);
        let t = r.number(300.0, 3000.0);
        let cp: f64 = cps.iter().zip(&n).map(|(c, x)| c * x).sum();
        let total: f64 = n.iter().sum();
        let gamma = frozen_gamma(&species, &n, t).unwrap();
        close(&format!("gamma {at}"), gamma, cp / (cp - total), 1e-12);
        let m: f64 = n.iter().zip(&mass).map(|(x, w)| x * w).sum();
        let a = frozen_sound_speed(&species, &n, &mass, t).unwrap();
        close(
            &format!("a {at}"),
            a,
            (gamma * total * GAS_CONSTANT * t / m).sqrt(),
            1e-12,
        );
        let n2 = n.map(|x| 2.0 * x);
        close(
            &format!("a doubled {at}"),
            frozen_sound_speed(&species, &n2, &mass, t).unwrap(),
            a,
            1e-12,
        );
    });
}

// Tolerance source: docs/methods/rocket_frozen.md; with constant cp the variable-heat
// expansion equals the constant-gamma closed forms. The temperature solver is iterative, so
// 1e-7. One call takes under 1 ms; 2000 cases.
#[test]
fn rocket_frozen_with_constant_heat_capacity_matches_the_constant_gamma_rocket() {
    run(402, CASES, |r, at| {
        let (species, cps, n, mass) = frozen_case(r);
        let t_c = r.number(1500.0, 4000.0);
        let pc_pe = r.number(2.0, 200.0);
        let cp: f64 = cps.iter().zip(&n).map(|(c, x)| c * x).sum();
        let total: f64 = n.iter().sum();
        let gamma = cp / (cp - total);
        let m: f64 = n.iter().zip(&mass).map(|(x, w)| x * w).sum();
        let gas = GAS_CONSTANT * total / m;
        let got = rocket_frozen(&species, &n, &mass, t_c, pc_pe).unwrap();
        close(
            &format!("u_e {at}"),
            got.velocity_exit,
            exhaust_velocity(gamma, gas, t_c, 1.0 / pc_pe).unwrap(),
            1e-7,
        );
        close(
            &format!("c* {at}"),
            got.cstar,
            characteristic_velocity(gamma, gas, t_c).unwrap(),
            1e-7,
        );
    });
}

// Tolerance source: docs/methods/rocket_shifting.md; a single constant-cp species cannot shift,
// so the result equals the constant-gamma closed forms. Iterative solver, so 1e-6. Each call
// solves an equilibrium and takes a few milliseconds, so 300 cases.
#[test]
fn rocket_shifting_of_one_unshifting_species_matches_the_constant_gamma_rocket() {
    let species = [constant_cp(3.5, 0.0, 0.0)];
    let system = System::new(&species, &[1.0], &[1.0]).unwrap();
    run(501, 300, |r, at| {
        let t_c = r.number(1500.0, 4000.0);
        let pc_pe = r.number(2.0, 100.0);
        let mut n = [0.0];
        let mut work = vec![0.0; equilibrium_work_len(1, 1)];
        let got = rocket_shifting(
            &system,
            &[0.028],
            3.5 * t_c,
            1.0,
            pc_pe,
            &Options::default(),
            &mut n,
            &mut work,
        )
        .unwrap();
        let gas = GAS_CONSTANT / 0.028;
        close(&format!("T_c {at}"), got.t_chamber, t_c, 1e-6);
        close(
            &format!("u_e {at}"),
            got.velocity_exit,
            exhaust_velocity(1.4, gas, t_c, 1.0 / pc_pe).unwrap(),
            1e-6,
        );
        close(
            &format!("A ratio {at}"),
            got.area_ratio,
            {
                let mach = ((2.0 / 0.4) * (pc_pe.powf(0.4 / 1.4) - 1.0)).sqrt();
                area_ratio_from_mach(1.4, mach).unwrap()
            },
            1e-6,
        );
    });
}

// Tolerance source: docs/methods/rocket_finite_area.md; for one constant-cp species the
// injector temperature is h_r / (cp/R), and at Ac/At = 1 the combustor end is sonic:
// u = sqrt(gamma R T / m). Iterative solver, so 1e-6. 300 cases (equilibrium solve each).
#[test]
fn rocket_finite_area_sonic_combustor_end_has_the_sound_speed() {
    let species = [constant_cp(3.5, 0.0, 0.0)];
    let system = System::new(&species, &[1.0], &[1.0]).unwrap();
    run(601, 300, |r, at| {
        let h_r = r.number(7000.0, 15000.0);
        let input = FiniteAreaInput {
            h_r,
            pinj_ratio: r.number(1.0, 100.0),
            pinj_pe: r.number(10.0, 1000.0),
            ac_at: 1.0,
        };
        let (mut inj, mut end, mut exit, mut work) = ([0.0], [0.0], [0.0], [0.0; 8]);
        let got = rocket_finite_area(
            &system,
            &[0.028],
            input,
            &mut inj,
            &mut end,
            &mut exit,
            &mut work,
        )
        .unwrap();
        close(&format!("T inj {at}"), got.injector.t, h_r / 3.5, 1e-6);
        assert_eq!(got.injector.velocity, 0.0, "{at}");
        let sound = (1.4 * GAS_CONSTANT * got.combustor.t / 0.028).sqrt();
        close(&format!("sonic {at}"), got.combustor.velocity, sound, 1e-6);
    });
}
