//! Fixed-seed conservation, inverse, and identity laws for seven equilibrium and flame modules.
#![cfg(test)]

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
use ricemath_combustion::*;

const MODULES: [&str; 7] = [
    "equilibrium_condensed",
    "equilibrium_derivatives",
    "equilibrium_hs",
    "equilibrium_ions",
    "equilibrium_newton",
    "equilibrium_tp",
    "flame",
];
const CASES: usize = 2000;

struct Random(u64);

impl Random {
    fn bits(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from(self.0 >> 32).unwrap()
    }

    fn number(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * f64::from(self.bits()) / 4_294_967_296.0
    }

    fn count(&mut self, lo: usize, hi: usize) -> usize {
        lo + usize::try_from(self.bits()).unwrap() % (hi - lo)
    }
}

fn species(cp: f64, h: f64, s: f64) -> Nasa7<f64> {
    let c = [cp, 0.0, 0.0, 0.0, 0.0, h, s];
    Nasa7::new(200.0, 1000.0, 6000.0, c, c).unwrap()
}

fn isomers(r: &mut Random, len: usize) -> Vec<Nasa7<f64>> {
    (0..len)
        .map(|_| {
            species(
                r.number(2.5, 4.5),
                r.number(-500.0, 500.0),
                r.number(-1.0, 1.0),
            )
        })
        .collect()
}

fn close(got: f64, want: f64, bound: f64, input: &impl core::fmt::Debug) {
    assert!(
        (got - want).abs() <= bound,
        "input={input:?}: got={got:e}, want={want:e}, bound={bound:e}"
    );
}

#[test]
fn each_listed_module_has_a_law_or_a_reason() {
    let text = include_str!("module_laws_1.rs");
    for module in MODULES {
        let has_test = text.contains(&format!("\nfn {module}_"));
        let has_reason = text.lines().any(|line| {
            line.starts_with(&format!("// no law: {module} | "))
                || line.starts_with(&format!("// law elsewhere: {module} | "))
        });
        assert!(has_test || has_reason, "{module}: no law and no reason");
    }
}

// Tolerance: docs/methods/equilibrium_condensed.md, relative element residual
// checked by Options::tol; each element's scale equals its positive total.
// Gas-total summation uses the closed-form 32 eps bound of PLAN.md D17.
// Temperatures 300..5000 K, pressures 0.5..8, 2..4 gases and one X solid.
#[test]
fn equilibrium_condensed_preserves_elements_and_gas_total() {
    let mut r = Random(101);
    let o = Options::default();
    for case in 0..CASES {
        let gases = r.count(2, 5);
        let t = r.number(300.0, 5000.0);
        let p = r.number(0.5, 8.0);
        let gc = r.number(-2.0, 1.0);
        let mut sp = vec![species(0.0, 0.0, 0.0); gases];
        sp.push(species(0.0, 0.0, -gc));
        let b: Vec<_> = (0..gases).map(|_| r.number(0.1, 3.0)).collect();
        let mut formula = vec![0.0; gases * sp.len()];
        for i in 0..gases {
            formula[i * sp.len() + i] = 1.0;
        }
        formula[gases] = 1.0;
        let sys = System::new(&sp, &formula, &b).unwrap();
        let mut n = vec![0.0; sp.len()];
        let mut w = vec![0.0; equilibrium_condensed_work_len(gases, sp.len())];
        let input = (case, t, p, gc, &b);
        let out = equilibrium_condensed_tp(&sys, gases, t, p, &o, &mut n, &mut w)
            .unwrap_or_else(|e| panic!("{input:?}: {e:?}"));
        assert!(n.iter().all(|v| *v >= 0.0), "{input:?}: {n:?}");
        for (i, &total) in b.iter().enumerate() {
            let got = n[i] + if i == 0 { n[gases] } else { 0.0 };
            close(got, total, o.tol * (got + total), &input);
        }
        let gas_total: f64 = n.iter().take(gases).sum();
        close(
            out.n_total,
            gas_total,
            32.0 * f64::EPSILON * gas_total,
            &input,
        );
    }
}

// Tolerance: spec/equilibrium_ions.yaml charge/atom constraints and
// docs/methods/equilibrium_ions.md (Options::tol relative residual).
// Mole-total summation uses the closed-form 32 eps bound of PLAN.md D17.
// Random integer cation charges 1..3; 1..3 neutral isomers plus ion and electron.
#[test]
fn omitted_equilibrium_ions_preserves_atoms_and_charge() {
    let mut r = Random(102);
    let o = Options::default();
    for case in 0..CASES {
        let neutral = r.count(1, 4);
        let charge = f64::from(u32::try_from(r.count(1, 4)).unwrap());
        let t = r.number(300.0, 5000.0);
        let p = r.number(0.1, 10.0);
        let b = [r.number(0.1, 3.0)];
        let sp: Vec<_> = (0..neutral + 2)
            .map(|_| species(0.0, 0.0, r.number(-2.0, 2.0)))
            .collect();
        let mut formula = vec![1.0; sp.len()];
        formula[neutral + 1] = 0.0;
        let mut charges = vec![0.0; sp.len()];
        charges[neutral] = charge;
        charges[neutral + 1] = -1.0;
        let sys = System::new(&sp, &formula, &b).unwrap();
        let mut n = vec![0.0; sp.len()];
        let mut w = vec![0.0; equilibrium_ions_work_len(1, sp.len())];
        let input = (case, t, p, b, charge, &sp);
        let out = equilibrium_ions_tp(&sys, &charges, neutral + 1, t, p, &o, &mut n, &mut w)
            .unwrap_or_else(|e| panic!("{input:?}: {e:?}"));
        let atoms: f64 = n.iter().take(neutral + 1).sum();
        close(atoms, b[0], o.tol * (atoms + b[0]), &input);
        close(
            charge * n[neutral],
            n[neutral + 1],
            o.tol * (charge * n[neutral] + n[neutral + 1]),
            &input,
        );
        assert!(n.iter().all(|v| *v >= 0.0), "{input:?}: {n:?}");
        let total: f64 = n.iter().sum();
        close(out.n_total, total, 32.0 * f64::EPSILON * total, &input);
    }
}

// Tolerance: spec/equilibrium_tp.yaml: 1e-9 |n_j| + 1e-12 N.
// Multiplying all element totals by k preserves mole fractions at fixed T,p.
// Random one-element formula counts 1..3 and 2..5 species; k in 0.2..5.
#[test]
fn equilibrium_tp_scales_with_element_totals() {
    let mut r = Random(103);
    for case in 0..CASES {
        let len = r.count(2, 6);
        let sp: Vec<_> = (0..len)
            .map(|_| species(0.0, 0.0, r.number(-2.0, 2.0)))
            .collect();
        let formula: Vec<_> = (0..len)
            .map(|_| f64::from(u32::try_from(r.count(1, 4)).unwrap()))
            .collect();
        let b = [r.number(0.2, 3.0)];
        let k = r.number(0.2, 5.0);
        let scaled = [b[0] * k];
        let t = r.number(300.0, 5000.0);
        let p = r.number(0.1, 10.0);
        let input = (case, t, p, b, k, &formula, &sp);
        let mut results = Vec::new();
        for totals in [&b, &scaled] {
            let sys = System::new(&sp, &formula, totals).unwrap();
            let mut n = vec![0.0; len];
            let mut w = vec![0.0; equilibrium_work_len(1, len)];
            equilibrium_tp(&sys, t, p, &Options::default(), &mut n, &mut w)
                .unwrap_or_else(|e| panic!("{input:?}: {e:?}"));
            results.push(n);
        }
        let total: f64 = results[1].iter().sum();
        for (&a, &b) in results[0].iter().zip(&results[1]) {
            let want = k * a;
            close(
                b,
                want,
                1e-9 * (b.abs() + want.abs()) + 2e-12 * total,
                &input,
            );
        }
    }
}

// Tolerance: spec/equilibrium_hs.yaml, 1e-9 relative plus 1e-12 mole scale;
// two independently converged states contribute their bounds. T=500..3500 K,
// p=0.2..5, 2..4 interconverting isomers with random heat capacities/constants.
#[test]
fn equilibrium_hs_inverts_equilibrium_enthalpy_and_entropy() {
    let mut r = Random(104);
    for case in 0..CASES {
        let len = r.count(2, 5);
        let sp = isomers(&mut r, len);
        let b = [r.number(0.2, 3.0)];
        let formula = vec![1.0; len];
        let sys = System::new(&sp, &formula, &b).unwrap();
        let t = r.number(500.0, 3500.0);
        let p = r.number(0.2, 5.0);
        let input = (case, t, p, b, &sp);
        let mut n = vec![0.0; len];
        let mut w = vec![0.0; equilibrium_work_len(1, len)];
        let o = Options::default();
        equilibrium_tp(&sys, t, p, &o, &mut n, &mut w)
            .unwrap_or_else(|e| panic!("{input:?}: {e:?}"));
        let h = mixture_h_r(&sp, &n, t).unwrap();
        let s = mixture_s_r(&sp, &n, t, p).unwrap();
        let expected = n.clone();
        for (entropy, target) in [(false, h), (true, s)] {
            n.fill(0.0);
            let solve = if entropy {
                equilibrium_sp
            } else {
                equilibrium_hp
            };
            let out = solve(&sys, target, p, &o, &mut n, &mut w)
                .unwrap_or_else(|e| panic!("{input:?}, target={target}: {e:?}"));
            close(out.t, t, 2e-9 * t, &input);
            for (&got, &want) in n.iter().zip(&expected) {
                close(got, want, 1e-9 * (got + want) + 2e-12 * b[0], &input);
            }
        }
    }
}

// Tolerance: spec/equilibrium_newton.yaml and spec/equilibrium_tp.yaml,
// sum of their 1e-9 relative + 1e-12 N bounds for independent solvers.
// 2..4 isomers, T=500..3500 K, p=0.2..5; HP/SP start within factor 1.5.
#[test]
fn equilibrium_newton_matches_tp_and_inverts_h_and_s() {
    let mut r = Random(105);
    for case in 0..CASES {
        let len = r.count(2, 5);
        let sp = isomers(&mut r, len);
        let formula = vec![1.0; len];
        let b = [r.number(0.2, 3.0)];
        let sys = System::new(&sp, &formula, &b).unwrap();
        let t = r.number(500.0, 3500.0);
        let p = r.number(0.2, 5.0);
        let start = t * r.number(0.8, 1.2);
        let input = (case, t, p, start, b, &sp);
        let o = Options::default();
        let mut expected = vec![0.0; len];
        let mut w = vec![0.0; equilibrium_newton_work_len(1, len)];
        equilibrium_tp(&sys, t, p, &o, &mut expected, &mut w)
            .unwrap_or_else(|e| panic!("{input:?}: {e:?}"));
        let h = mixture_h_r(&sp, &expected, t).unwrap();
        let s = mixture_s_r(&sp, &expected, t, p).unwrap();
        let mut n = vec![0.0; len];
        equilibrium_newton_tp(&sys, t, p, &o, &mut n, &mut w)
            .unwrap_or_else(|e| panic!("{input:?}: {e:?}"));
        for (&got, &want) in n.iter().zip(&expected) {
            close(got, want, 1e-9 * (got + want) + 2e-12 * b[0], &input);
        }
        for (entropy, target) in [(false, h), (true, s)] {
            n.fill(0.0);
            let solve = if entropy {
                equilibrium_newton_sp
            } else {
                equilibrium_newton_hp
            };
            let out = solve(&sys, target, p, start, &o, &mut n, &mut w)
                .unwrap_or_else(|e| panic!("{input:?}, target={target}: {e:?}"));
            close(out.t, t, 2e-9 * t, &input);
            for (&got, &want) in n.iter().zip(&expected) {
                close(got, want, 1e-9 * (got + want) + 2e-12 * b[0], &input);
            }
        }
    }
}

// Tolerance: spec/equilibrium_derivatives.yaml, 1e-6 relative.
// A diagonal element matrix fixes composition: equilibrium equals frozen gas.
// Random 1..4 species, 300..5000 K, p=0.1..10, molar mass 0.01..0.1 kg/mol.
#[test]
fn equilibrium_derivatives_equals_frozen_without_reactions() {
    let mut r = Random(106);
    for case in 0..CASES {
        let len = r.count(1, 5);
        let sp = isomers(&mut r, len);
        let b: Vec<_> = (0..len).map(|_| r.number(0.1, 3.0)).collect();
        let masses: Vec<_> = (0..len).map(|_| r.number(0.01, 0.1)).collect();
        let mut formula = vec![0.0; len * len];
        for i in 0..len {
            formula[i * len + i] = 1.0;
        }
        let sys = System::new(&sp, &formula, &b).unwrap();
        let t = r.number(300.0, 5000.0);
        let p = r.number(0.1, 10.0);
        let input = (case, t, p, &b, &masses, &sp);
        let mut n = vec![0.0; len];
        let mut w = vec![0.0; equilibrium_derivatives_work_len(len, len)];
        let o = Options::default();
        let d = equilibrium_derivatives(&sys, t, p, &o, &mut n, &mut w)
            .unwrap_or_else(|e| panic!("{input:?}: {e:?}"));
        let cp = mixture_cp_r(&sp, &b, t).unwrap();
        let cv = cp - b.iter().sum::<f64>();
        for (got, want) in [
            (d.cp_r, cp),
            (d.cv_r, cv),
            (d.gamma_s, cp / cv),
            (d.dlnv_dlnt, 1.0),
            (d.dlnv_dlnp, -1.0),
        ] {
            close(got, want, 1e-6 * want.abs(), &input);
        }
        let a = equilibrium_sound_speed(&sys, t, p, &masses, &o, &mut n, &mut w)
            .unwrap_or_else(|e| panic!("{input:?}: {e:?}"));
        let frozen = frozen_sound_speed(&sp, &b, &masses, t).unwrap();
        close(a, frozen, 1e-6 * frozen, &input);
    }
}

// Tolerance: spec/flame.yaml: 32 eps (T + energy rounding scale / Cp or Cv).
// Equal constant Cp and zero formation energy make arbitrary random compositions
// with equal total moles have identical H and U at T. Lengths 1..5, T=300..5000 K.
#[test]
fn flame_preserves_energy_when_composition_changes_at_equal_cp() {
    let mut r = Random(107);
    for case in 0..CASES {
        let len = r.count(1, 6);
        let cp = r.number(2.5, 5.0);
        let sp = vec![species(cp, 0.0, 0.0); len];
        let reactants: Vec<_> = (0..len).map(|_| r.number(0.1, 3.0)).collect();
        let mut products = reactants.clone();
        products.rotate_left(1);
        let t = r.number(300.0, 5000.0);
        let input = (case, cp, t, &reactants, &products);
        for solve in [flame_temperature_hp, flame_temperature_uv] {
            let got =
                solve(&sp, &reactants, t, &products).unwrap_or_else(|e| panic!("{input:?}: {e:?}"));
            close(got, t, 32.0 * f64::EPSILON * (t + t), &input);
        }
        let total: f64 = reactants.iter().sum();
        let u = mixture_u_r(&sp, &reactants, t).unwrap();
        let want = (cp - 1.0) * total * t;
        // U = H - NT; rounding scale includes both subtracted terms.
        close(
            u,
            want,
            32.0 * f64::EPSILON * (cp + 1.0) * total * t,
            &input,
        );
    }
}

// Tolerance: spec/flameloss.yaml and spec/flame.yaml, 32 eps times
// temperature plus enthalpy rounding scale / Cp for each root in the round trip.
// Random 2..5 species, equal total moles, T=1000..3000 K; removing up to
// 10% of reactant enthalpy keeps every root within the common 200..6000 K range.
#[test]
fn flame_preheat_inverts_hp_and_heat_loss_obeys_energy_balance() {
    use ricemath_combustion::flame::{flame_temperature_hp_loss, preheat_temperature_hp};
    let mut r = Random(108);
    for case in 0..CASES {
        let len = r.count(2, 6);
        let sp = isomers(&mut r, len);
        let reactants: Vec<_> = (0..len).map(|_| r.number(0.1, 3.0)).collect();
        let mut products = reactants.clone();
        products.rotate_left(1);
        let t = r.number(1000.0, 3000.0);
        let fraction = r.number(0.0, 0.1);
        let input = (case, t, fraction, &sp, &reactants, &products);
        let h = mixture_h_r(&sp, &reactants, t).unwrap();
        let flame = flame_temperature_hp(&sp, &reactants, t, &products)
            .unwrap_or_else(|e| panic!("{input:?}: {e:?}"));
        let back = preheat_temperature_hp(&sp, &reactants, &products, flame)
            .unwrap_or_else(|e| panic!("{input:?}: {e:?}"));
        // H's rounding scale includes |formation energy| even near a cancellation.
        let scale = |n: &[f64], temp: f64| -> f64 {
            sp.iter()
                .zip(n)
                .map(|(s, &v)| v * (s.cp_r(temp).unwrap() * temp + 500.0))
                .sum()
        };
        let cp_r = mixture_cp_r(&sp, &reactants, t).unwrap();
        let cp_p = mixture_cp_r(&sp, &products, flame).unwrap();
        let flame_bound =
            32.0 * f64::EPSILON * (flame + (scale(&reactants, t) + scale(&products, flame)) / cp_p);
        let back_bound =
            32.0 * f64::EPSILON * (t + (scale(&reactants, t) + scale(&products, flame)) / cp_r);
        close(back, t, back_bound + flame_bound * cp_p / cp_r, &input);
        let loss = fraction * h;
        let cooled = flame_temperature_hp_loss(&sp, &reactants, t, &products, loss)
            .unwrap_or_else(|e| panic!("{input:?}: {e:?}"));
        let hp = mixture_h_r(&sp, &products, cooled).unwrap();
        let energy_bound = 32.0
            * f64::EPSILON
            * (cp_p * cooled + scale(&reactants, t) + scale(&products, cooled) + loss);
        close(hp, h - loss, energy_bound, &input);
        assert!(
            cooled <= flame + flame_bound,
            "{input:?}: cooled={cooled}, flame={flame}"
        );
    }
}

// Tolerance: spec/cjdetonation.yaml, 32 eps relative for each output.
// Propagate those bounds through the sonic identity M^2 = rho^2 T:
// first-order contributions 2+2+1, with a further 32 eps for arithmetic.
// gamma=1.05..1.9, q/(R T)=0..100; also check the zero-heat limit each case.
#[test]
fn flame_cj_products_are_sonic_and_zero_heat_has_no_jump() {
    use ricemath_combustion::flame::cj_detonation;
    let mut r = Random(109);
    for case in 0..CASES {
        let gamma = r.number(1.05, 1.9);
        let q = r.number(0.0, 100.0);
        let input = (case, gamma, q);
        let [mach, p, rho, t] = cj_detonation(gamma, q).unwrap();
        let m2 = mach * mach;
        let sonic = rho * rho * t;
        close(m2, sonic, 192.0 * f64::EPSILON * m2, &input);
        close(p, rho * t, 128.0 * f64::EPSILON * p, &input);
        for value in cj_detonation(gamma, 0.0).unwrap() {
            close(value, 1.0, 32.0 * f64::EPSILON, &input);
        }
    }
}
