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

/// Replays both functions for one floating-point type.
fn replay<T: Float>(x_rows: usize) {
    let r = common::replay::<T, _>("equilibrium_tp", tp_row);
    assert_eq!((r.rows, r.error_rows, r.x_rows), (215, 10, x_rows));
    let r = common::replay::<T, _>("equilibrium_work_len", |c| {
        let len = equilibrium_work_len(c.count("n_elements"), c.count("n_species"));
        let value = f64::from(u32::try_from(len).expect("work length fits u32"));
        Ok(vec![("value".to_string(), T::from_f64(value))])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (4, 0, 0));
}
#[test]
fn replay_f64() {
    replay::<f64>(178);
}
#[test]
fn replay_f32() {
    replay::<f32>(172);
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

/// Route P: element balance, warm/unit starts and reversed species at three temperatures.
#[test]
fn balance_starts_and_species_order() {
    let rev: Vec<_> = SPECIES.iter().rev().copied().collect();
    for t in TEMPERATURES {
        let (cold, _) = solve(&SPECIES, t, &[0.0; 6]);
        for (row, b) in formula_of(&SPECIES).chunks_exact(6).zip([2.0, 1.0]) {
            let sum: f64 = row.iter().zip(&cold).map(|(a, n)| a * n).sum();
            assert!((sum - b).abs() <= 1e-10, "{t}: {sum} != {b}");
        }
        let (warm, iterations) = solve(&SPECIES, t, &cold);
        assert!(iterations <= 3, "{t}: {iterations}");
        let (ones, _) = solve(&SPECIES, t, &[1.0; 6]);
        let (backward, _) = solve(&rev, t, &[0.0; 6]);
        for ((&a, &b), (&c, &d)) in cold
            .iter()
            .zip(&warm)
            .zip(ones.iter().zip(backward.iter().rev()))
        {
            assert_rel(a, b, 1e-10);
            assert_rel(a, c, 1e-9);
            assert_rel(a, d, 1e-10);
        }
    }
}

/// A converged state still needs the extra iteration, within the caller's budget.
#[test]
fn finishing_iteration_counts_toward_limit() {
    finishing_limit::<f64>();
    finishing_limit::<f32>();
}

/// One species already at its only balanced state converges on the first step.
fn finishing_limit<T: Float>() {
    let thermo = [common::nasa7::<T>(common::raw("X2"))];
    let formula = [T::TWO];
    let b = [T::TWO];
    let system = System::new(&thermo, &formula, &b).unwrap();
    let mut work = vec![T::ZERO; equilibrium_work_len(1, 1)];
    let mut n = [T::ONE];
    let t = T::from_f64(1500.0);
    let mut options = Options::default();
    options.max_iter = 1;
    let result = equilibrium_tp(&system, t, T::ONE, &options, &mut n, &mut work);
    assert_eq!(result, Err(Error::NoConvergence { iterations: 1 }));
    n.fill(T::ONE);
    options.max_iter = 2;
    let result = equilibrium_tp(&system, t, T::ONE, &options, &mut n, &mut work).unwrap();
    assert_eq!(result.iterations, 2);
    assert_eq!(result.n_total, T::ONE);
    assert_eq!(n, [T::ONE]);
}
