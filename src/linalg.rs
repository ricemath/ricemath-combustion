//! A small dense linear solve: Gaussian elimination with partial pivoting, in place.
//!
//! The specification is in `spec/linalg.yaml` and the tests are in `tests/linalg.rs`.
//! The equilibrium rows call it for their Newton systems.
//!
//! The method (design point D8):
//!
//! ```text
//! for k = 0 .. n-1:
//!     p = the first row i >= k with the largest |a[i][k]|;  |a[p][k]| = 0 (or NaN): Singular
//!     swap the rows k and p of a and the entries k and p of b
//!     for each row i > k:  f = a[i][k] / a[k][k];  a[i][j] -= f a[k][j] (j >= k);  b[i] -= f b[k]
//! for k = n-1 down to 0:  b[k] = (b[k] - sum_{j > k} a[k][j] b[j]) / a[k][k]
//! ```

use crate::error::{Error, invalid};
use crate::float::Float;

/// Solves `A x = b` for a square matrix `A` of order `n`, stored row by row in `a`
/// (`a[i * n + j]`). The solution replaces `b`; `a` holds the eliminated matrix after the
/// call.
///
/// # Usage
/// For small dense systems (Gaussian elimination, partial pivoting); the equilibrium solve uses it.
/// `n` >= 1; `a`: `n * n` finite values, row by row; `b`: `n` finite values. No physical units.
/// No condition estimate: only an exactly zero (or NaN) pivot is reported as singular.
/// Common mistakes: a column-by-column `a`; reusing `a` or `b` after the call (both are overwritten).
///
/// # Errors
/// [`Error::InvalidInput`]: `"a"` when `n` is 0, `a.len()` is not `n * n` or an entry is not
/// finite; `"b"` when `b.len()` is not `n` or an entry is not finite. [`Error::Singular`] when
/// a pivot is 0.
///
/// # Examples
/// ```
/// use ricemath_combustion::solve_dense;
/// let mut a = [2.0_f64, 1.0, 1.0, 3.0];
/// let mut b = [3.0, 5.0];
/// solve_dense(2, &mut a, &mut b).unwrap();
/// assert!((b[0] - 0.8).abs() < 1e-15 && (b[1] - 1.4).abs() < 1e-15);
/// ```
///
/// # References
///
/// - Golub, G. H. (not checked), missing; read: none.
/// - Method: `docs/methods/linalg.md#solve_dense`.
/// - Status: gap. source not read; only named.
///
/// # See also
/// - [`crate::equilibrium_tp()`]: calls this solve for its Newton system.
/// - [`crate::element_totals`]: builds element totals, a matrix-times-moles product.
pub fn solve_dense<T: Float>(n: usize, a: &mut [T], b: &mut [T]) -> Result<(), Error> {
    if n == 0 || n.checked_mul(n) != Some(a.len()) || !a.iter().all(|v| v.is_finite()) {
        return Err(invalid("a", "must hold n * n finite values, n at least 1"));
    }
    if b.len() != n || !b.iter().all(|v| v.is_finite()) {
        return Err(invalid("b", "must hold n finite values"));
    }
    for k in 0..n {
        let p = pivot_row(n, a, k)?;
        if p != k {
            for j in 0..n {
                a.swap(k * n + j, p * n + j);
            }
            b.swap(k, p);
        }
        eliminate(n, a, b, k);
    }
    for k in (0..n).rev() {
        let row = a.chunks_exact(n).nth(k).ok_or(Error::Singular)?;
        let (head, tail) = b.split_at_mut(k + 1);
        let mut s = head.last().copied().ok_or(Error::Singular)?;
        for (&ak, &xj) in row.iter().skip(k + 1).zip(tail.iter()) {
            s = s - ak * xj;
        }
        let d = row.get(k).copied().ok_or(Error::Singular)?;
        if let Some(x) = head.last_mut() {
            *x = s / d;
        }
    }
    if !b.iter().all(|v| v.is_finite()) {
        return Err(Error::NoSolution {
            reason: "the solution is not finite",
        });
    }
    Ok(())
}

/// The pivot row of column `k`: the first row `i >= k` with the largest `|a[i][k]|`.
fn pivot_row<T: Float>(n: usize, a: &[T], k: usize) -> Result<usize, Error> {
    let mut best = T::ZERO;
    let mut p = None;
    for (i, row) in a.chunks_exact(n).enumerate().skip(k) {
        let v = row.get(k).copied().unwrap_or(T::ZERO).abs();
        if v > best {
            best = v;
            p = Some(i);
        }
    }
    p.ok_or(Error::Singular)
}

/// Subtracts multiples of row `k` from the rows below it (in `a` and `b`).
fn eliminate<T: Float>(n: usize, a: &mut [T], b: &mut [T], k: usize) {
    let (top, bottom) = a.split_at_mut((k + 1) * n);
    let (rhs_top, rhs_rest) = b.split_at_mut(k + 1);
    let (Some(pivot), Some(&rhs_pivot)) = (top.chunks_exact(n).nth(k), rhs_top.last()) else {
        return;
    };
    let d = pivot.get(k).copied().unwrap_or(T::ONE);
    for (row, rhs) in bottom.chunks_exact_mut(n).zip(rhs_rest.iter_mut()) {
        let f = row.get(k).copied().unwrap_or(T::ZERO) / d;
        for (x, &pv) in row.iter_mut().zip(pivot.iter()).skip(k) {
            *x = *x - f * pv;
        }
        *rhs = *rhs - f * rhs_pivot;
    }
}

#[cfg(test)]
mod tests {
    use super::solve_dense;
    use crate::error::Error;

    #[test]
    fn pivoting_and_errors() {
        let mut a = [0.0_f64, 1.0, 1.0, 0.0];
        let mut b = [2.0, 3.0];
        solve_dense(2, &mut a, &mut b).unwrap();
        assert_eq!(b, [3.0, 2.0]);
        let mut a = [1.0_f32, 2.0, 2.0, 4.0];
        let mut b = [1.0, 1.0];
        assert_eq!(solve_dense(2, &mut a, &mut b), Err(Error::Singular));
        let mut a = [1.0_f64; 3];
        let mut b = [1.0; 2];
        assert!(matches!(
            solve_dense(2, &mut a, &mut b),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        let mut a = [1.0_f64];
        let mut b = [f64::NAN];
        assert!(matches!(
            solve_dense(1, &mut a, &mut b),
            Err(Error::InvalidInput { name: "b", .. })
        ));
        let mut e: [f64; 0] = [];
        let mut f: [f64; 0] = [];
        assert!(solve_dense(0, &mut e, &mut f).is_err());
    }
}
