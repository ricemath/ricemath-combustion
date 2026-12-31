//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_combustion::batch::{nasa7_cp_r_batch, nasa7_h_rt_batch};
use ricemath_combustion::equilibrium_condensed::{
    equilibrium_condensed_tp, equilibrium_condensed_work_len,
};
use ricemath_combustion::equilibrium_derivatives::{
    equilibrium_derivatives, equilibrium_derivatives_work_len, equilibrium_sound_speed,
};
use ricemath_combustion::equilibrium_ions::{equilibrium_ions_tp, equilibrium_ions_work_len};
use ricemath_combustion::equilibrium_newton::{
    equilibrium_newton_hp, equilibrium_newton_sp, equilibrium_newton_tp,
    equilibrium_newton_work_len,
};
use ricemath_combustion::falloff::{falloff_rate_lindemann, falloff_rate_sri, falloff_rate_troe};
use ricemath_combustion::flame::{
    cj_detonation, explosion_pressure_ratio, flame_temperature_hp, flame_temperature_hp_loss,
    flame_temperature_uv, mixture_u_r, preheat_temperature_hp,
};
use ricemath_combustion::nasa9::Nasa9;
use ricemath_combustion::reaction::{
    arrhenius_rate, element_totals, equivalence_ratio, rate_of_progress, reaction_cp_r,
    reaction_h_r, reaction_ln_kc, reaction_ln_kp, reaction_s_r, reverse_rate_constant,
    stoichiometric_ratio,
};
use ricemath_combustion::reflected_shock::reflected_shock;
use ricemath_combustion::rocket_finite_area::{
    FiniteAreaInput, rocket_finite_area, rocket_finite_area_with_options,
};
use ricemath_combustion::rocket_gamma::{
    area_ratio_from_mach, characteristic_velocity, exhaust_velocity, mach_from_area_ratio,
    mach_from_shock_pressure_ratio, normal_shock, pressure_ratio_from_mach, thrust_coefficient,
};
use ricemath_combustion::*;
use std::panic::catch_unwind;

// not here: batch_kernel: it gives the name of a kernel and takes no number.
// not here: force_scalar_kernel: it switches a kernel and takes no number; it exists with the feature simd only.
// not here: from_array: it copies nine numbers into a result and makes no calculation.
// not here: new: Equilibrium::new copies three numbers into a result; Nasa7::new, Nasa9::new and System::new are below.
// not here: error_kind, error_kind_name, note_text, version: C functions that give a number or a text.

/// A solver call with the mole and work buffers.
type SolveCall<'a> = dyn Fn(&mut [f64; 5], &mut [f64]) -> Result<Equilibrium<f64>, Error> + 'a;
/// A name and a work-length function.
type NamedLength = (&'static str, fn(usize, usize) -> usize);

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

std::thread_local! {
    /// The first fault of each function in this test.
    static FAULTS: core::cell::RefCell<Vec<String>> = const { core::cell::RefCell::new(Vec::new()) };
}

fn fault(name: &str, text: String) {
    FAULTS.with(|faults| {
        let mut faults = faults.borrow_mut();
        if !faults.iter().any(|f| f.starts_with(&format!("{name}["))) {
            faults.push(text);
        }
    });
}

/// Fails with the first fault of each function, when there is one.
fn finish() {
    let faults = FAULTS.with(|faults| faults.borrow().clone());
    assert!(faults.is_empty(), "faults:\n{}", faults.join("\n"));
}

/// The values for a slow function: the other values (zero, the smallest numbers and some ordinary ones) start a long search and give an error after some seconds.
const FEW: [f64; 6] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::MAX,
    f64::MIN,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let Ok(result) = catch_unwind(AssertUnwindSafe(call)) else {
        return fault(name, format!("panic in {name}{a:?}"));
    };
    if let Ok(value) = result {
        if a.iter().any(|x| x.is_nan()) {
            return fault(name, format!("{name}{a:?}: NaN was accepted"));
        }
        let text = format!("{value:?}");
        if text.contains("NaN") {
            fault(name, format!("{name}{a:?} gave {text}"));
        }
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    sweep_with(name, good, true, call);
}

/// The same for a slow function (one equilibrium solve for each call): each special value in one argument only.
fn sweep_alone<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    sweep_with(name, good, false, call);
}

fn sweep_with<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    pairs: bool,
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    if let Err(error) = call(good) {
        panic!("{name}: the good input fails: {error:?}");
    }
    let values: &[f64] = if pairs { &SPECIAL[..] } else { &FEW[..] };
    for i in 0..N {
        for j in i..if pairs { N } else { i + 1 } {
            for &x in values {
                let one = [x];
                for &y in if pairs { values } else { &one[..] } {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

macro_rules! sweeps_alone {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep_alone(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// The test species: X2, Y2, XY, X, Y with constant heat capacity.
fn species() -> [Nasa7<f64>; 5] {
    let make = |cp: f64, h: f64, s: f64| {
        let c = [cp, 0.0, 0.0, 0.0, 0.0, h, s];
        Nasa7::new(200.0, 1000.0, 6000.0, c, c).unwrap()
    };
    [
        make(3.5, -1000.0, 5.0),
        make(3.5, -500.0, 4.0),
        make(3.5, -8000.0, 6.0),
        make(2.5, 20000.0, 3.0),
        make(2.5, 15000.0, 2.0),
    ]
}

const FORMULA: [f64; 10] = [2.0, 0.0, 1.0, 1.0, 0.0, 0.0, 2.0, 1.0, 0.0, 1.0];
const MASS: [f64; 5] = [0.032, 0.002, 0.017, 0.016, 0.001];

#[test]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the swept value is a small whole number or a special value to test the cast"
)]
fn nasa_data_and_system() {
    sweeps! {
        nasa7_new(t0 = 200.0, t1 = 1000.0, t2 = 6000.0, c0 = 3.5, c6 = 10.0) => {
            let low = [c0, 0.0, 0.0, 0.0, 0.0, 0.0, c6];
            Nasa7::new(t0, t1, t2, low, low).and_then(|s| s.cp_r(1500.0))
        };
        nasa9_new(t0 = 200.0, t1 = 1000.0, t2 = 6000.0, c0 = 3.5, c8 = 10.0) => {
            let c = [0.0, 0.0, c0, 0.0, 0.0, 0.0, 0.0, 0.0, c8];
            Nasa9::new(&[t0, t1, t2], &[c, c]).and_then(|s| s.cp_r(1500.0))
        };
        system_new(a = 2.0, b = 2.0, f = 1.0) => {
            let thermo = species();
            let formula = [a, 0.0, f, 1.0, 0.0, 0.0, 2.0, 1.0, 0.0, 1.0];
            System::new(&thermo, &formula, &[b, 2.0]).map(|s| s.elements())
        };
        options_validate(tol = 1.0e-9, iterations = 50.0) => {
            let mut o = Options::default();
            o.tol = tol;
            o.max_iter = iterations as u32;
            o.validate()
        };
    }
    finish();
}

#[test]
fn nasa_values_at_a_temperature() {
    let thermo = species();
    sweeps! {
        nasa7_values(t = 1500.0) => {
            thermo[0].cp_r(t).and_then(|a| thermo[0].h_rt(t).and_then(|b| thermo[0].s_r(t).and_then(|c| thermo[0].g_rt(t).map(|d| [a, b, c, d]))))
        };
        nasa7_cp_r_batch(a = 300.0, b = 1500.0) => {
            let mut out = [Ok(0.0); 2];
            nasa7_cp_r_batch(&thermo[0], &[a, b], &mut out).map_err(|e| format!("{e:?}"))?;
            // The batch call reports a bad element in its own slot.
            if out.iter().any(Result::is_err) { Err(format!("{out:?}")) } else { Ok(out) }
        };
        nasa7_h_rt_batch(a = 300.0, b = 1500.0) => {
            let mut out = [Ok(0.0); 2];
            nasa7_h_rt_batch(&thermo[0], &[a, b], &mut out).map_err(|e| format!("{e:?}"))?;
            // The batch call reports a bad element in its own slot.
            if out.iter().any(Result::is_err) { Err(format!("{out:?}")) } else { Ok(out) }
        };
    }
    finish();
}

#[test]
fn mixtures_and_reactions() {
    let thermo = species();
    let h = mixture_h_r(&thermo, &[1.0, 1.0, 0.0, 0.0, 0.0], 1000.0).unwrap();
    let s = mixture_s_r(&thermo, &[1.0, 1.0, 0.0, 0.0, 0.0], 1000.0, 1.0).unwrap();
    sweeps! {
        mixture_cp_r(a = 1.0, b = 1.0, t = 1000.0) => mixture_cp_r(&thermo, &[a, b, 0.0, 0.0, 0.0], t);
        mixture_h_r(a = 1.0, b = 1.0, t = 1000.0) => mixture_h_r(&thermo, &[a, b, 0.0, 0.0, 0.0], t);
        mixture_u_r(a = 1.0, b = 1.0, t = 1000.0) => mixture_u_r(&thermo, &[a, b, 0.0, 0.0, 0.0], t);
        mixture_s_r(a = 1.0, b = 1.0, t = 1000.0, p = 1.0) => mixture_s_r(&thermo, &[a, b, 0.0, 0.0, 0.0], t, p);
        temperature_from_enthalpy(a = 1.0, b = 1.0, h_r = h) => temperature_from_enthalpy(&thermo, &[a, b, 0.0, 0.0, 0.0], h_r);
        temperature_from_entropy(a = 1.0, b = 1.0, s_r = s, p = 1.0) => temperature_from_entropy(&thermo, &[a, b, 0.0, 0.0, 0.0], s_r, p);
        reaction_h_r(a = -1.0, b = 2.0, t = 1000.0) => reaction_h_r(&thermo, &[a, a, b, 0.0, 0.0], t);
        reaction_s_r(a = -1.0, b = 2.0, t = 1000.0) => reaction_s_r(&thermo, &[a, a, b, 0.0, 0.0], t);
        reaction_cp_r(a = -1.0, b = 2.0, t = 1000.0) => reaction_cp_r(&thermo, &[a, a, b, 0.0, 0.0], t);
        reaction_ln_kp(a = -1.0, b = 2.0, t = 1000.0) => reaction_ln_kp(&thermo, &[a, a, b, 0.0, 0.0], t);
        reaction_ln_kc(a = -1.0, b = 2.0, t = 1000.0, p = 1.0) => reaction_ln_kc(&thermo, &[a, a, b, 0.0, 0.0], t, p);
        element_totals(a = 1.0, b = 1.0, f = 2.0) => {
            let mut out = [0.0; 2];
            let formula = [f, 0.0, 1.0, 1.0, 0.0, 0.0, 2.0, 1.0, 0.0, 1.0];
            element_totals(&formula, &[a, b, 0.0, 0.0, 0.0], &mut out).map(|()| out)
        };
        stoichiometric_ratio(v0 = 1.0, v1 = -2.0, f = 2.0, o = 2.0) => stoichiometric_ratio(&[v0, v1], &[f, 0.0], &[0.0, o]);
        equivalence_ratio(v0 = 1.0, v1 = -2.0, f = 2.0, r = 0.25) => equivalence_ratio(&[v0, v1], &[f, 0.0], &[0.0, 2.0], r);
        arrhenius_rate(a = 1.0e10, b = 0.5, ea = 1.0e4, t = 1000.0) => arrhenius_rate(a, b, ea, t);
        reverse_rate_constant(kf = 1.0e5, ln_kc = 2.0) => reverse_rate_constant(kf, ln_kc);
        rate_of_progress(kf = 2.0, kr = 1.0, c0 = 3.0, c1 = 2.0) => rate_of_progress(kf, kr, &[c0, c1], &[-1.0, 1.0]);
    }
    finish();
}

#[test]
fn flames_and_falloff() {
    let thermo = species();
    sweeps! {
        flame_temperature_hp(a = 1.0, b = 1.0, t = 298.15, p = 2.0) => flame_temperature_hp(&thermo, &[a, b, 0.0, 0.0, 0.0], t, &[0.0, 0.0, p, 0.0, 0.0]);
        flame_temperature_uv(a = 1.0, b = 1.0, t = 298.15, p = 2.0) => flame_temperature_uv(&thermo, &[a, b, 0.0, 0.0, 0.0], t, &[0.0, 0.0, p, 0.0, 0.0]);
        flame_temperature_hp_loss(a = 1.0, b = 1.0, t = 298.15, loss = 100.0) => flame_temperature_hp_loss(&thermo, &[a, b, 0.0, 0.0, 0.0], t, &[0.0, 0.0, 2.0, 0.0, 0.0], loss);
        preheat_temperature_hp(a = 1.0, p = 2.0, t = 3000.0) => preheat_temperature_hp(&thermo, &[a, 1.0, 0.0, 0.0, 0.0], &[0.0, 0.0, p, 0.0, 0.0], t);
        explosion_pressure_ratio(a = 1.0, t0 = 298.15, p = 2.0, t1 = 2400.0) => explosion_pressure_ratio(&[a, 1.0], t0, &[p, 0.0], t1);
        cj_detonation(gamma = 1.3, q = 10.0) => cj_detonation(gamma, q);
        falloff_rate_lindemann(k0 = 1.0e3, kinf = 1.0e9, m = 1.0e-2) => falloff_rate_lindemann(k0, kinf, m);
        falloff_rate_troe(k0 = 1.0e3, kinf = 1.0e9, m = 1.0e-2, t = 1000.0, a = 0.6, b = 100.0, c = 1000.0, t2 = 5000.0) => falloff_rate_troe(k0, kinf, m, t, [a, b, c], Some(t2));
        falloff_rate_sri(k0 = 1.0e3, kinf = 1.0e9, m = 1.0e-2, t = 1000.0, a = 0.5, b = 100.0, c = 1000.0, d = 1.0, e = 0.0) => falloff_rate_sri(k0, kinf, m, t, [a, b, c, d, e]);
    }
    finish();
}

#[test]
fn shocks_and_nozzles() {
    sweeps! {
        reflected_shock(gamma = 1.4, mach = 2.0) => reflected_shock(gamma, mach);
        normal_shock(gamma = 1.4, mach = 2.0) => normal_shock(gamma, mach);
        mach_from_shock_pressure_ratio(gamma = 1.4, p = 4.5) => mach_from_shock_pressure_ratio(gamma, p);
        area_ratio_from_mach(gamma = 1.4, mach = 2.0) => area_ratio_from_mach(gamma, mach);
        pressure_ratio_from_mach(gamma = 1.4, mach = 2.0) => pressure_ratio_from_mach(gamma, mach);
        mach_from_area_ratio(gamma = 1.4, ratio = 2.0) => mach_from_area_ratio(gamma, ratio, true);
        characteristic_velocity(gamma = 1.2, r = 300.0, t = 3000.0) => characteristic_velocity(gamma, r, t);
        thrust_coefficient(gamma = 1.2, pe = 0.01, amb = 0.0, area = 10.0) => thrust_coefficient(gamma, pe, amb, area);
        exhaust_velocity(gamma = 1.2, r = 300.0, t = 3000.0, pe = 0.01) => exhaust_velocity(gamma, r, t, pe);
    }
    finish();
}

#[test]
fn linear_algebra() {
    sweeps! {
        solve_dense(a = 2.0, b = 1.0, c = 1.0, d = 3.0) => {
            let (mut m, mut x) = ([a, b, c, d], [1.0, 2.0]);
            solve_dense(2, &mut m, &mut x).map(|()| x)
        };
    }
    finish();
}

#[test]
fn frozen_rockets() {
    let thermo = species();
    let n = [1.0, 1.0, 0.0, 0.0, 0.0];
    sweeps! {
        frozen_gamma(a = 1.0, b = 1.0, t = 1000.0) => frozen_gamma(&thermo, &[a, b, 0.0, 0.0, 0.0], t);
        frozen_sound_speed(a = 1.0, b = 1.0, m = 0.032, t = 1000.0) => frozen_sound_speed(&thermo, &[a, b, 0.0, 0.0, 0.0], &[m, 0.002, 0.017, 0.016, 0.001], t);
        rocket_frozen(a = 1.0, m = 0.032, t = 3000.0, p = 20.0) => rocket_frozen(&thermo, &[a, n[1], 0.0, 0.0, 0.0], &[m, 0.002, 0.017, 0.016, 0.001], t, p);
    }
    finish();
}

/// The equilibrium solvers on the system of the test species.
#[test]
fn equilibrium_solvers() {
    let thermo = species();
    let b = [2.0, 2.0];
    let system = System::new(&thermo, &FORMULA, &b).unwrap();
    let reactants = [1.0, 1.0, 0.0, 0.0, 0.0];
    let h_r = mixture_h_r(&thermo, &reactants, 298.15).unwrap();
    let s_r = mixture_s_r(&thermo, &reactants, 2000.0, 1.0).unwrap();
    let options = Options::default();
    let work_len = equilibrium_work_len(2, 5) + 64;
    let solve = |f: &SolveCall<'_>| {
        let mut n = [0.0; 5];
        let mut work = vec![0.0; work_len];
        f(&mut n, &mut work).map(|e| (e, n))
    };
    sweeps! {
        equilibrium_tp(t = 2500.0, p = 1.0) => solve(&|n, w| equilibrium_tp(&system, t, p, &options, n, w));
        equilibrium_hp(h = h_r, p = 1.0) => solve(&|n, w| equilibrium_hp(&system, h, p, &options, n, w));
        equilibrium_sp(s = s_r, p = 1.0) => solve(&|n, w| equilibrium_sp(&system, s, p, &options, n, w));
        equilibrium_newton_tp(t = 2500.0, p = 1.0) => solve(&|n, w| equilibrium_newton_tp(&system, t, p, &options, n, w));
        equilibrium_newton_hp(h = h_r, p = 1.0, t = 2500.0) => solve(&|n, w| equilibrium_newton_hp(&system, h, p, t, &options, n, w));
        equilibrium_newton_sp(s = s_r, p = 1.0, t = 2500.0) => solve(&|n, w| equilibrium_newton_sp(&system, s, p, t, &options, n, w));
        equilibrium_derivatives(t = 2500.0, p = 1.0) => {
            let mut n = [0.0; 5];
            let mut w = vec![0.0; work_len + equilibrium_derivatives_work_len(2, 5)];
            equilibrium_derivatives(&system, t, p, &options, &mut n, &mut w)
        };
        equilibrium_sound_speed(t = 2500.0, p = 1.0, m = 0.032) => {
            let mut n = [0.0; 5];
            let mut w = vec![0.0; work_len + equilibrium_derivatives_work_len(2, 5)];
            equilibrium_sound_speed(&system, t, p, &[m, 0.002, 0.017, 0.016, 0.001], &options, &mut n, &mut w)
        };
    }
    finish();
}

/// The rockets with shifting equilibrium: slow, so each special value goes in one argument only.
#[test]
fn shifting_rockets() {
    let thermo = species();
    let system = System::new(&thermo, &FORMULA, &[2.0, 2.0]).unwrap();
    let h_r = mixture_h_r(&thermo, &[1.0, 1.0, 0.0, 0.0, 0.0], 298.15).unwrap();
    let options = Options::default();
    let work_len = equilibrium_work_len(2, 5) + 64;
    sweeps_alone! {
        rocket_shifting(h = h_r, pc = 1.0, pe = 20.0) => {
            let mut n = [0.0; 5];
            let mut w = vec![0.0; work_len];
            rocket_shifting(&system, &MASS, h, pc, pe, &options, &mut n, &mut w)
        };
        rocket_finite_area(h = h_r, pinj = 10.0, pe = 100.0, ac = 3.0) => {
            let input = FiniteAreaInput { h_r: h, pinj_ratio: pinj, pinj_pe: pe, ac_at: ac };
            let (mut a, mut b, mut c) = ([0.0; 5], [0.0; 5], [0.0; 5]);
            let mut w = vec![0.0; work_len];
            rocket_finite_area(&system, &MASS, input, &mut a, &mut b, &mut c, &mut w).map(|r| (r, a, b, c))
        };
        rocket_finite_area_with_options(h = h_r, pinj = 10.0, pe = 100.0, ac = 3.0) => {
            let input = FiniteAreaInput { h_r: h, pinj_ratio: pinj, pinj_pe: pe, ac_at: ac };
            let (mut a, mut b, mut c) = ([0.0; 5], [0.0; 5], [0.0; 5]);
            let mut w = vec![0.0; work_len];
            rocket_finite_area_with_options(&system, &MASS, input, &options, &mut a, &mut b, &mut c, &mut w).map(|r| (r, a, b, c))
        };
    }
    finish();
}

/// The ion and condensed-phase solvers on the small systems of their documentation.
#[test]
fn ion_and_condensed_solvers() {
    let c = [2.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let three = [Nasa7::new(200.0, 1000.0, 6000.0, c, c).unwrap(); 3];
    let ions = System::new(&three, &[1.0, 1.0, 0.0], &[1.0]).unwrap();
    let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    let two = [Nasa7::new(200.0, 1000.0, 6000.0, c, c).unwrap(); 2];
    let solid = System::new(&two, &[1.0, 1.0], &[1.0]).unwrap();
    sweeps! {
        equilibrium_ions_tp(t = 1500.0, p = 1.0, q = 1.0) => {
            let mut n = [0.0; 3];
            let mut w = vec![0.0; equilibrium_ions_work_len(1, 3)];
            equilibrium_ions_tp(&ions, &[0.0, q, -q], 2, t, p, &Options::default(), &mut n, &mut w).map(|e| (e, n))
        };
        equilibrium_condensed_tp(t = 1200.0, p = 1.0) => {
            let mut n = [0.0; 2];
            let mut w = vec![0.0; equilibrium_condensed_work_len(1, 2)];
            equilibrium_condensed_tp(&solid, 2, t, p, &Options::default(), &mut n, &mut w).map(|e| (e, n))
        };
    }
    finish();
}

/// Whole numbers: 0, 1, the largest values below the limit, and the largest `usize`.
#[test]
fn work_lengths_with_whole_numbers() {
    let values = [0, 1, 2, usize::MAX - 1, usize::MAX];
    let lengths: [NamedLength; 5] = [
        ("equilibrium_work_len", equilibrium_work_len),
        ("equilibrium_newton_work_len", equilibrium_newton_work_len),
        (
            "equilibrium_derivatives_work_len",
            equilibrium_derivatives_work_len,
        ),
        (
            "equilibrium_condensed_work_len",
            equilibrium_condensed_work_len,
        ),
        ("equilibrium_ions_work_len", equilibrium_ions_work_len),
    ];
    for (name, f) in lengths {
        for a in values {
            for b in values {
                assert!(
                    catch_unwind(|| f(a, b)).is_ok(),
                    "panic in {name}({a}, {b})"
                );
            }
        }
    }
}

/// Empty lists and lists of a wrong length give an error and never a panic.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one list of calls, one line for each function"
)]
fn wrong_lengths() {
    let thermo = species();
    let none: [f64; 0] = [];
    let ok = |name: &str, r: Result<(), Error>| {
        assert!(r.is_err(), "{name}: a wrong length was accepted");
    };
    let call = |name: &str, f: &dyn Fn() -> Result<(), Error>| {
        let r = catch_unwind(AssertUnwindSafe(f));
        ok(name, r.unwrap_or_else(|_| panic!("panic in {name}")));
    };
    for n in [&none[..], &[1.0], &[1.0; 4], &[1.0; 6]] {
        call("mixture_cp_r", &|| {
            mixture_cp_r(&thermo, n, 1000.0).map(|_| ())
        });
        call("mixture_h_r", &|| {
            mixture_h_r(&thermo, n, 1000.0).map(|_| ())
        });
        call("mixture_u_r", &|| {
            mixture_u_r(&thermo, n, 1000.0).map(|_| ())
        });
        call("mixture_s_r", &|| {
            mixture_s_r(&thermo, n, 1000.0, 1.0).map(|_| ())
        });
        call("frozen_gamma", &|| {
            frozen_gamma(&thermo, n, 1000.0).map(|_| ())
        });
        call("frozen_sound_speed", &|| {
            frozen_sound_speed(&thermo, n, &MASS, 1000.0).map(|_| ())
        });
        call("rocket_frozen", &|| {
            rocket_frozen(&thermo, n, &MASS, 3000.0, 20.0).map(|_| ())
        });
        call("temperature_from_enthalpy", &|| {
            temperature_from_enthalpy(&thermo, n, 0.0).map(|_| ())
        });
        call("temperature_from_entropy", &|| {
            temperature_from_entropy(&thermo, n, 0.0, 1.0).map(|_| ())
        });
        call("reaction_h_r", &|| {
            reaction_h_r(&thermo, n, 1000.0).map(|_| ())
        });
        call("reaction_s_r", &|| {
            reaction_s_r(&thermo, n, 1000.0).map(|_| ())
        });
        call("reaction_cp_r", &|| {
            reaction_cp_r(&thermo, n, 1000.0).map(|_| ())
        });
        call("reaction_ln_kp", &|| {
            reaction_ln_kp(&thermo, n, 1000.0).map(|_| ())
        });
        call("reaction_ln_kc", &|| {
            reaction_ln_kc(&thermo, n, 1000.0, 1.0).map(|_| ())
        });
        call("flame_temperature_hp", &|| {
            flame_temperature_hp(&thermo, n, 298.15, &[0.0, 0.0, 2.0, 0.0, 0.0]).map(|_| ())
        });
        call("flame_temperature_uv", &|| {
            flame_temperature_uv(&thermo, n, 298.15, &[0.0, 0.0, 2.0, 0.0, 0.0]).map(|_| ())
        });
        call("flame_temperature_hp_loss", &|| {
            flame_temperature_hp_loss(&thermo, n, 298.15, &[0.0, 0.0, 2.0, 0.0, 0.0], 1.0)
                .map(|_| ())
        });
        call("preheat_temperature_hp", &|| {
            preheat_temperature_hp(&thermo, n, &[0.0, 0.0, 2.0, 0.0, 0.0], 3000.0).map(|_| ())
        });
        call("explosion_pressure_ratio", &|| {
            explosion_pressure_ratio(n, 298.15, &[2.0; 3], 2400.0).map(|_| ())
        });
        call("element_totals", &|| {
            element_totals(&FORMULA, n, &mut [0.0; 2])
        });
        call("rate_of_progress", &|| {
            rate_of_progress(1.0, 1.0, n, &[-1.0, 1.0]).map(|_| ())
        });
        call("stoichiometric_ratio", &|| {
            stoichiometric_ratio(&[1.0, -2.0], n, &[0.0, 2.0]).map(|_| ())
        });
        call("equivalence_ratio", &|| {
            equivalence_ratio(&[1.0, -2.0], &[2.0, 0.0], n, 1.0).map(|_| ())
        });
        call("solve_dense", &|| {
            solve_dense(2, &mut n.to_vec(), &mut [1.0, 2.0])
        });
        call("system_new", &|| {
            System::new(&thermo, n, &[2.0, 2.0]).map(|_| ())
        });
        call("nasa9_new", &|| Nasa9::new(n, &[[1.0; 9]]).map(|_| ()));
    }
    let b = [2.0, 2.0];
    let system = System::new(&thermo, &FORMULA, &b).unwrap();
    let options = Options::default();
    for len in [0, 1, 4, 6, 100] {
        let mut n = vec![0.0; len];
        let mut work = vec![0.0; len];
        call("equilibrium_tp", &|| {
            equilibrium_tp(
                &system,
                2500.0,
                1.0,
                &options,
                &mut n.clone(),
                &mut work.clone(),
            )
            .map(|_| ())
        });
        call("equilibrium_hp", &|| {
            equilibrium_hp(
                &system,
                0.0,
                1.0,
                &options,
                &mut n.clone(),
                &mut work.clone(),
            )
            .map(|_| ())
        });
        call("equilibrium_sp", &|| {
            equilibrium_sp(
                &system,
                0.0,
                1.0,
                &options,
                &mut n.clone(),
                &mut work.clone(),
            )
            .map(|_| ())
        });
        call("equilibrium_newton_tp", &|| {
            equilibrium_newton_tp(
                &system,
                2500.0,
                1.0,
                &options,
                &mut n.clone(),
                &mut work.clone(),
            )
            .map(|_| ())
        });
        call("equilibrium_derivatives", &|| {
            equilibrium_derivatives(
                &system,
                2500.0,
                1.0,
                &options,
                &mut n.clone(),
                &mut work.clone(),
            )
            .map(|_| ())
        });
        call("equilibrium_sound_speed", &|| {
            equilibrium_sound_speed(
                &system,
                2500.0,
                1.0,
                &MASS[..len.min(5)],
                &options,
                &mut n.clone(),
                &mut work.clone(),
            )
            .map(|_| ())
        });
        call("equilibrium_condensed_tp", &|| {
            equilibrium_condensed_tp(
                &system,
                4,
                2500.0,
                1.0,
                &options,
                &mut n.clone(),
                &mut work.clone(),
            )
            .map(|_| ())
        });
        call("equilibrium_ions_tp", &|| {
            equilibrium_ions_tp(
                &system,
                &MASS[..len.min(5)],
                4,
                2500.0,
                1.0,
                &options,
                &mut n.clone(),
                &mut work.clone(),
            )
            .map(|_| ())
        });
        n.clear();
        work.clear();
    }
    call("element_totals_empty", &|| {
        element_totals(&none, &none, &mut [])
    });
    call("nasa9_new_empty", &|| Nasa9::new(&none, &[]).map(|_| ()));
}
