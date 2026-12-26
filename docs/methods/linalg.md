# Methods: linalg

## solve_dense

Solves `A x = b` for a dense `n x n` matrix stored by rows (`a[i*n + j]`); `x` replaces `b` and `a` holds the eliminated matrix. Steps: check `n >= 1`, `a.len() = n*n`, all `a` finite, `b.len() = n`, all `b` finite (`InvalidInput "a"` or `"b"`); for each column `k` pick the pivot row by the largest magnitude (partial pivoting), swap rows of `a` and `b`, report `Singular` when the pivot is exactly zero (or NaN), eliminate below, then back-substitute. No condition estimate. Gap: the method is Gaussian elimination with partial pivoting as in Golub and Van Loan; the book was not read.
