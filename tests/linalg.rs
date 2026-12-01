//! Tests of the dense solve (seed): the replay of every fixture row with the routes O, X and
//! P, and the residual of the solution.

mod common;

use common::Case;
use ricemath_combustion::{Error, Float, solve_dense};

/// One `solve_dense` row: the matrix and the right side of the inputs.
fn row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let n = c.count("size");
    let mut a = c.list::<T>("a");
    let mut b = c.list::<T>("b");
    solve_dense(n, &mut a, &mut b)?;
    Ok(b.iter()
        .enumerate()
        .map(|(i, &v)| (format!("x:{i}"), v))
        .collect())
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("solve_dense", row);
    assert_eq!((r.rows, r.error_rows, r.x_rows), (26, 6, 20));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("solve_dense", row);
    assert_eq!((r.rows, r.error_rows, r.x_rows), (24, 6, 18));
}

/// Route P: the residual of a solve of a diagonally dominant system is at the rounding level,
/// and a permuted system gives the same solution.
#[test]
fn residual_and_row_order() {
    let a0 = [4.0_f64, 1.0, 0.5, 1.0, 5.0, 1.0, 0.5, 1.0, 6.0];
    let b0 = [1.0, 2.0, 3.0];
    let (mut a, mut x) = (a0, b0);
    solve_dense(3, &mut a, &mut x).unwrap();
    for i in 0..3 {
        let r: f64 = (0..3).map(|j| a0[i * 3 + j] * x[j]).sum::<f64>() - b0[i];
        assert!(r.abs() < 1e-14, "{i}: {r}");
    }
    let mut p = [0.5, 1.0, 6.0, 4.0, 1.0, 0.5, 1.0, 5.0, 1.0];
    let mut y = [3.0, 1.0, 2.0];
    solve_dense(3, &mut p, &mut y).unwrap();
    for (u, v) in x.iter().zip(&y) {
        assert!((u - v).abs() < 1e-15);
    }
}
