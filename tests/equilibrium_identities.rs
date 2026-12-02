//! Thermodynamic identities that tie the equilibrium, reaction and flame functions together:
//! the law of mass action (`reaction_ln_kp`), the Gibbs minimum of the fixed-temperature
//! equilibrium (`mixture_h_r`, `mixture_s_r`) and the flame temperature at the equilibrium of
//! the flame reactants (`equilibrium_hp`, `flame_temperature_hp`).

mod common;

use common::Case;
use ricemath_combustion::equilibrium_hs::equilibrium_hp;
use ricemath_combustion::equilibrium_tp::{equilibrium_tp, equilibrium_work_len};
use ricemath_combustion::flame::flame_temperature_hp;
use ricemath_combustion::mixture::{mixture_h_r, mixture_s_r};
use ricemath_combustion::reaction::{element_totals, reaction_ln_kp};
use ricemath_combustion::{Error, Nasa7, Options, System};

/// The reactions of `row_reaction` in `tools/oracle/gen_fixtures.py`: species and `nu`.
const XY: [&str; 6] = ["X2", "Y2", "X2Y", "XY", "X", "Y"];
const XYZ: [&str; 8] = ["X2", "Y2", "X2Y", "XY", "X", "Y", "Z2", "ZY"];
const REACTIONS: [(&[&str], &[f64]); 4] = [
    (&XY, &[-1.0, -0.5, 1.0, 0.0, 0.0, 0.0]),
    (&XY, &[-1.0, 0.0, 0.0, 0.0, 2.0, 0.0]),
    (&XY, &[0.5, 0.0, -1.0, 1.0, 0.0, 0.0]),
    (&XYZ, &[0.0, -0.5, 0.0, 0.0, 0.0, 0.0, -0.5, 1.0]),
];

/// Tolerance of the law of mass action (absolute, in `ln K`).
const MASS_ACTION_TOL: f64 = 1e-6;
/// Filter: a species with `nu != 0` must hold at least this mole fraction for a mass-action check.
const MASS_ACTION_FRACTION: f64 = 1e-6;
/// Filter: every species of the case must hold at least this mole fraction for a Gibbs check.
const GIBBS_FRACTION: f64 = 1e-4;

#[derive(Default)]
struct Counts {
    mass_action: usize,
    gibbs: usize,
}

fn tp_row<T: ricemath_combustion::Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let thermo = c.thermo();
    let mut formula = c.formula();
    if c.variant == "short_formula" {
        formula.pop();
    }
    let b = c.list("b");
    let system = System::new(&thermo, &formula, &b)?;
    let names = c.names("species");
    let mut n = vec![T::ZERO; names.len()];
    if c.variant == "short_n" {
        n.pop();
    }
    let len = equilibrium_work_len(system.elements(), system.species())
        - usize::from(c.variant == "short_work");
    let mut work = vec![T::ZERO; len];
    let mut options = Options::default();
    if c.variant == "max_iter_1" {
        options.max_iter = 1;
    }
    let (t, p) = (c.num("t"), c.num("p_ratio"));
    let result = equilibrium_tp(&system, t, p, &options, &mut n, &mut work)?;
    let mut out: Vec<(String, T)> = names
        .iter()
        .zip(&n)
        .map(|(name, &nj)| (format!("n:{name}"), nj))
        .collect();
    out.push(("n_total".to_string(), result.n_total));
    let _ = c.index;
    Ok(out)
}

fn value(out: &[(String, f64)], key: &str) -> f64 {
    out.iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| *v)
        .unwrap_or_else(|| panic!("no output {key}"))
}

fn thermo_of(names: &[&str]) -> Vec<Nasa7<f64>> {
    names
        .iter()
        .map(|n| common::nasa7(common::raw(n)))
        .collect()
}

/// Checks the law of mass action and the Gibbs minimum on one solved case.
fn check_case(c: &Case, out: &[(String, f64)], counts: &mut Counts, failures: &mut Vec<String>) {
    let names = c.names("species");
    let n: Vec<f64> = names
        .iter()
        .map(|x| value(out, &format!("n:{x}")))
        .collect();
    let total = value(out, "n_total");
    let (t, p) = (c.num::<f64>("t"), c.num::<f64>("p_ratio"));
    let at = format!("{} {} t={t} p={p}", c.label, c.variant);

    for (sel, nu) in REACTIONS {
        if !sel.iter().all(|s| names.iter().any(|x| x == s)) {
            continue;
        }
        let mole = |s: &str| -> f64 {
            let i = names.iter().position(|x| x == s).unwrap_or(0);
            n[i] / total
        };
        // Law of mass action over the species of the reaction.
        let mass_ok = sel
            .iter()
            .zip(nu)
            .all(|(s, &v)| v == 0.0 || mole(s) >= MASS_ACTION_FRACTION);
        if mass_ok {
            match reaction_ln_kp(&thermo_of(sel), nu, t) {
                Ok(lnk) => {
                    let lhs: f64 = sel
                        .iter()
                        .zip(nu)
                        .filter(|(_, v)| **v != 0.0)
                        .map(|(s, v)| v * (mole(s) * p).ln())
                        .sum();
                    counts.mass_action += 1;
                    if (lhs - lnk).abs() > MASS_ACTION_TOL {
                        failures.push(format!("mass action {at} {sel:?} {nu:?}: {lhs} vs {lnk}"));
                    }
                }
                Err(e) => failures.push(format!("mass action {at}: reaction_ln_kp {e:?}")),
            }
        }

        // Gibbs minimum: G(n) = H/T - S over the case species, moved along the reaction.
        if n.iter().all(|&x| x / total >= GIBBS_FRACTION) {
            let thermo = c.thermo::<f64>();
            let nu_full: Vec<f64> = names
                .iter()
                .map(|x| sel.iter().position(|s| s == x).map_or(0.0, |i| nu[i]))
                .collect();
            let g = |m: &[f64]| -> Result<f64, Error> {
                Ok(mixture_h_r(&thermo, m, t)? / t - mixture_s_r(&thermo, m, t, p)?)
            };
            let d = nu
                .iter()
                .zip(sel)
                .filter(|(v, _)| **v != 0.0)
                .map(|(v, s)| {
                    let i = names.iter().position(|x| x == s).unwrap_or(0);
                    1e-3 * n[i] / v.abs()
                })
                .fold(f64::INFINITY, f64::min);
            let shift = |sign: f64| -> Vec<f64> {
                n.iter()
                    .zip(&nu_full)
                    .map(|(&x, &v)| x + sign * d * v)
                    .collect()
            };
            match (g(&n), g(&shift(1.0)), g(&shift(-1.0))) {
                (Ok(g0), Ok(gp), Ok(gm)) => {
                    counts.gibbs += 1;
                    if !(gp > g0 && gm > g0) {
                        failures.push(format!("gibbs {at} {nu:?}: g0={g0} plus={gp} minus={gm}"));
                    }
                }
                _ => failures.push(format!("gibbs {at}: evaluation error")),
            }
        }
    }
}

#[test]
fn equilibrium_rows_satisfy_mass_action_and_gibbs_minimum() {
    let mut failures = Vec::new();
    let mut counts = Counts::default();
    let _ = common::replay::<f64, _>("equilibrium_tp", |c| {
        let out = tp_row::<f64>(c)?;
        if c.variant == "-" && c.index == "n_total" {
            check_case(c, &out, &mut counts, &mut failures);
        }
        Ok(out)
    });
    assert!(failures.is_empty(), "{failures:#?}");
    assert!(
        counts.mass_action >= 10,
        "only {} mass-action checks ran",
        counts.mass_action
    );
    assert!(counts.gibbs >= 1, "no Gibbs check ran");
}

/// Element-major formula of the species `names` over `elements` (the layout of `System`).
fn formula_of(names: &[&str], elements: &[&str]) -> Vec<f64> {
    let mut out = Vec::new();
    for element in elements {
        for name in names {
            let count = common::raw(name)
                .formula
                .iter()
                .find(|(e, _)| e == element)
                .map_or(0.0, |(_, k)| *k);
            out.push(count);
        }
    }
    out
}

/// The flame reactants of `row_flame` at 298.15 K: the equilibrium at their enthalpy gives the
/// temperature that `flame_temperature_hp` returns for the same equilibrium composition.
#[test]
fn flame_temperature_matches_equilibrium_at_reactant_enthalpy() {
    let cases: [(&[&str], &[&str], &[f64]); 2] = [
        (&XY, &["X", "Y"], &[2.0, 1.0, 0.0, 0.0, 0.0, 0.0]),
        (
            &XYZ,
            &["X", "Y", "Z"],
            &[2.0, 1.0, 0.0, 0.0, 0.0, 0.0, 3.76, 0.0],
        ),
    ];
    for (names, elements, reactants) in cases {
        let thermo = thermo_of(names);
        let formula = formula_of(names, elements);
        let mut b = vec![0.0; elements.len()];
        element_totals(&formula, reactants, &mut b).unwrap();
        let system = System::new(&thermo, &formula, &b).unwrap();
        let t_r = 298.15;
        let h_r = mixture_h_r(&thermo, reactants, t_r).unwrap();
        let mut n = vec![1.0; names.len()];
        let mut work = vec![0.0; equilibrium_work_len(system.elements(), system.species())];
        let eq = equilibrium_hp(&system, h_r, 1.0, &Options::default(), &mut n, &mut work).unwrap();
        let flame = flame_temperature_hp(&thermo, reactants, t_r, &n).unwrap();
        assert!(
            (flame - eq.t).abs() <= 1e-6 * eq.t,
            "{names:?}: flame {flame} vs equilibrium {}",
            eq.t
        );
    }
}
