//! Chemical equilibrium of an ideal-gas mixture at a fixed temperature and pressure: the
//! minimum of the Gibbs energy by the Gordon-McBride iteration in `ln n`.
//!
//! Status: planned. Row `EQUILIBRIUM-TP` writes this module and its test file
//! `tests/equilibrium_tp.rs`, and sets `status: implemented` in `spec/equilibrium_tp.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn equilibrium_work_len(elements: usize, species: usize) -> usize
//! pub fn equilibrium_tp<T: Float, S: Thermo<T>>(system: &System<'_, T, S>, t: T, p_ratio: T, options: &Options<T>, n: &mut [T], work: &mut [T]) -> Result<Equilibrium<T>, Error>
//! ```
//!
//! `equilibrium_work_len(e, s) = (e + 1) (e + 2) + 2 s`: the Newton matrix and right side
//! (`(e + 1)^2 + (e + 1)`), then `ln n_j` and `g_j` (`2 s`). During the iteration the slice
//! `n` holds the steps `d_j`; at the end it holds the moles.
//!
//! Checks, in this order: `t` with `crate::thermo::check_temperature("t", t, range)` on the
//! common range of the species (`crate::thermo::common_range`; `None` gives
//! `Error::NoSolution`); `"p_ratio"` (`crate::error::check_positive`); `options.validate()`;
//! `"n"` when `n.len()` is not the number of species; `"work"` when `work.len()` is less
//! than `equilibrium_work_len`. Gas phase only (no condensed species in 0.1).
//!
//! Notation: `a_ij = formula[i * s + j]`, `b_i` the element totals, `g_j = g_rt_j(t)`,
//! `lnp = ln p_ratio`. The method (design point D11; keep this order):
//!
//! ```text
//! start: every input n_j finite and > 0: ln n_j = ln n_j, ln N = ln(sum n_j)
//!        else: ln n_j = ln(0.1 / s), ln N = ln 0.1
//! for it = 1 .. options.max_iter:
//!     n_j = exp(ln n_j);  N = exp(ln N);  mu_j = g_j + ln n_j - ln N + lnp
//!     matrix (e + 1) x (e + 1), row k < e:  M[k][i] = sum_j a_kj a_ij n_j,  M[k][e] = sum_j a_kj n_j
//!                               row e:      M[e][i] = sum_j a_ij n_j,       M[e][e] = sum_j n_j - N
//!     right side: r[k] = b_k - sum_j a_kj n_j + sum_j a_kj n_j mu_j;  r[e] = N - sum_j n_j + sum_j n_j mu_j
//!     crate::solve_dense(e + 1, M, r)  ->  pi_i = r[i], dlnN = r[e]   (Singular passes through)
//!     d_j = -mu_j + sum_i a_ij pi_i + dlnN
//!     step factor: big = 5 |dlnN|;  lam2 = 1
//!         for each j: f = ln n_j - ln N
//!             f > ln(1e-8):            big = max(big, |d_j|)
//!             else if d_j - dlnN > 0:  lam2 = min(lam2, |(-f - 9.2103404) / (d_j - dlnN)|)
//!         lam1 = 2 / big if big > 2 else 1;  lam = min(1, lam1, lam2)
//!     ln n_j += lam d_j;  ln N += lam dlnN
//!     size = max(|dlnN|, max_j exp(ln n_j - ln N) |d_j|)            (after the update)
//!     lam == 1 and size <= options.tol: n_j = exp(ln n_j); return Equilibrium::new(t, sum n_j, it)
//! Err(NoConvergence { iterations: options.max_iter })
//! ```
//!
//! The sums over `j` run in species order. The result is the unique minimum of the Gibbs
//! energy of the ideal-gas mixture under the element balance; the fixtures hold it, not the
//! path, so the iteration count is not checked. Fixture rows: `equilibrium_tp` (index
//! `n:<species>` and `n_total`; the error rows name the change in the column `variant`:
//! `short_work`, `short_n`, `max_iter_1` (`options.max_iter = 1`), `short_formula`) and
//! `equilibrium_work_len` (index `value`).
