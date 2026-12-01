//! Tests of the fixed-temperature equilibrium: replay of every fixture row (routes O, X and
//! the error rows) and the route P properties (element balance, start, species order).

mod common;

use common::Case;
use ricemath_combustion::equilibrium_tp::{equilibrium_tp, equilibrium_work_len};
use ricemath_combustion::{Error, Float, Options, System};

/// One `equilibrium_tp` row: the system, the start and the options of the variant.
fn tp_row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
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
    let mut len = equilibrium_work_len(system.elements(), system.species());
    if c.variant == "short_work" {
        len -= 1;
    }
    let mut work = vec![T::ZERO; len];
    let mut options = Options::default();
    if c.variant == "max_iter_1" {
        options.max_iter = 1;
    }
    let result = equilibrium_tp(
        &system,
        c.num("t"),
        c.num("p_ratio"),
        &options,
        &mut n,
        &mut work,
    )?;
    let mut out: Vec<(String, T)> = names
        .iter()
        .zip(&n)
        .map(|(name, &nj)| (format!("n:{name}"), nj))
        .collect();
    out.push(("n_total".to_string(), result.n_total));
    let _ = c.index;
    Ok(out)
}

/// One `equilibrium_work_len` row.
fn len_row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let value = equilibrium_work_len(c.count("n_elements"), c.count("n_species"));
    let bits = u32::try_from(value).expect("the work length fits in u32");
    Ok(vec![("value".to_string(), T::from_f64(f64::from(bits)))])
}

#[test]
fn replay_equilibrium_tp_f64() {
    let r = common::replay::<f64, _>("equilibrium_tp", tp_row);
    assert_eq!((r.rows, r.error_rows, r.x_rows), (215, 10, 178));
}

#[test]
fn replay_equilibrium_tp_f32() {
    let r = common::replay::<f32, _>("equilibrium_tp", tp_row);
    assert_eq!((r.rows, r.error_rows, r.x_rows), (215, 10, 172));
}

#[test]
fn replay_equilibrium_work_len_f64() {
    let r = common::replay::<f64, _>("equilibrium_work_len", len_row);
    assert_eq!((r.rows, r.error_rows, r.x_rows), (4, 0, 0));
}

#[test]
fn replay_equilibrium_work_len_f32() {
    let r = common::replay::<f32, _>("equilibrium_work_len", len_row);
    assert_eq!((r.rows, r.error_rows, r.x_rows), (4, 0, 0));
}

/// Species X2, Y2, X2Y, XY, X, Y and elements X, Y with `b = (2, 1)`.
const SPECIES: [&str; 6] = ["X2", "Y2", "X2Y", "XY", "X", "Y"];
/// The route P temperatures.
const TEMPERATURES: [f64; 3] = [1500.0, 3000.0, 5000.0];

/// The formula matrix of `names` for elements X, Y, row by row.
fn formula_of(names: &[&str]) -> Vec<f64> {
    let mut out = Vec::new();
    for element in ["X", "Y"] {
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

/// Solves the route P system from `start` at `t` and `p_ratio = 1`.
fn solve(names: &[&str], t: f64, start: &[f64]) -> (Vec<f64>, u32) {
    let thermo: Vec<_> = names
        .iter()
        .map(|n| common::nasa7(common::raw(n)))
        .collect();
    let formula = formula_of(names);
    let b = [2.0, 1.0];
    let system = System::new(&thermo, &formula, &b).unwrap();
    let mut n = start.to_vec();
    let mut work = vec![0.0; equilibrium_work_len(system.elements(), system.species())];
    let result = equilibrium_tp(&system, t, 1.0, &Options::default(), &mut n, &mut work).unwrap();
    (n, result.iterations)
}

/// `|a - b| <= rel * max(|a|, |b|)`.
fn assert_rel(a: f64, b: f64, rel: f64) {
    let scale = a.abs().max(b.abs());
    assert!((a - b).abs() <= rel * scale, "{a} vs {b}");
}

/// Route P: `sum_j a_ij n_j = b_i` at 1500, 3000 and 5000 K.
#[test]
fn element_balance_at_three_temperatures() {
    let thermo: Vec<_> = SPECIES
        .iter()
        .map(|n| common::nasa7(common::raw(n)))
        .collect();
    let formula = formula_of(&SPECIES);
    let b = [2.0, 1.0];
    let system = System::new(&thermo, &formula, &b).unwrap();
    let mut n = vec![0.0; SPECIES.len()];
    let mut work = vec![0.0; equilibrium_work_len(2, SPECIES.len())];
    for t in TEMPERATURES {
        equilibrium_tp(&system, t, 1.0, &Options::default(), &mut n, &mut work).unwrap();
        for (i, row) in formula.chunks_exact(SPECIES.len()).enumerate() {
            let sum: f64 = row.iter().zip(&n).map(|(a, nj)| a * nj).sum();
            assert!((sum - b[i]).abs() <= 1e-10, "{t} element {i}: {sum}");
        }
    }
}

/// Route P: a warm start from the result matches to 1e-10 relative in at most 3 iterations.
#[test]
fn warm_start_matches_within_three_iterations() {
    for t in TEMPERATURES {
        let (moles, _) = solve(&SPECIES, t, &[0.0; 6]);
        let (again, iterations) = solve(&SPECIES, t, &moles);
        assert!(iterations <= 3, "{t}: {iterations}");
        for (&a, &b) in moles.iter().zip(&again) {
            assert_rel(a, b, 1e-10);
        }
    }
}

/// Route P: a start of `n_j = 1` matches the cold start to 1e-9 relative.
#[test]
fn unit_start_matches_cold_start() {
    for t in TEMPERATURES {
        let (cold, _) = solve(&SPECIES, t, &[0.0; 6]);
        let (ones, _) = solve(&SPECIES, t, &[1.0; 6]);
        for (&a, &b) in cold.iter().zip(&ones) {
            assert_rel(a, b, 1e-9);
        }
    }
}

#[test]
fn debug_tol() {
    for (label, tol) in [("default", f64::EPSILON.sqrt()), ("tight", 1e-14), ("tighter", 1e-16)] {
        let mut opt = Options::default();
        opt.tol = tol;
        let thermo: Vec<_> = SPECIES.iter().map(|n| common::nasa7(common::raw(n))).collect();
        let formula = formula_of(&SPECIES);
        let b = [2.0, 1.0];
        let system = System::new(&thermo, &formula, &b).unwrap();
        let mut n = vec![0.0; SPECIES.len()];
        let mut work = vec![0.0; equilibrium_work_len(2, SPECIES.len())];
        let r = equilibrium_tp(&system, 1000.0, 1.0, &opt, &mut n, &mut work).unwrap();
        eprintln!("{label} it={} n={n:?} N={}", r.iterations, r.n_total);
    }
    // f32
    let thermo: Vec<_> = SPECIES.iter().map(|n| common::nasa7::<f32>(common::raw(n))).collect();
    let formula: Vec<f32> = formula_of(&SPECIES).iter().map(|v| *v as f32).collect();
    let b = [2.0_f32, 1.0];
    let system = System::new(&thermo, &formula, &b).unwrap();
    for (label, tol) in [("f32def", f32::EPSILON.sqrt()), ("f32t", 1e-6_f32), ("f32tt", 1e-7)] {
        let mut opt = Options::<f32>::default();
        opt.tol = tol;
        let mut n = vec![0.0; SPECIES.len()];
        let mut work = vec![0.0; equilibrium_work_len(2, SPECIES.len())];
        match equilibrium_tp(&system, 1000.0, 1.0, &opt, &mut n, &mut work) {
            Ok(r) => eprintln!("{label} it={} n={n:?} N={}", r.iterations, r.n_total),
            Err(e) => eprintln!("{label} err {e:?}"),
        }
    }
}

/// Route P: reversing the species, and the formula columns, does not change the moles.
#[test]
fn reversed_species_order_matches() {
    let rev: Vec<&str> = SPECIES.iter().rev().copied().collect();
    for t in TEMPERATURES {
        let (forward, _) = solve(&SPECIES, t, &[0.0; 6]);
        let (backward, _) = solve(&rev, t, &[0.0; 6]);
        for (i, name) in SPECIES.iter().enumerate() {
            let j = rev.iter().position(|n| n == name).expect("species");
            assert_rel(forward[i], backward[j], 1e-10);
        }
    }
}
