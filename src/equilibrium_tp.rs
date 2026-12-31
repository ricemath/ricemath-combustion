//! Chemical equilibrium of an ideal-gas mixture at a fixed temperature and pressure: the
//! minimum of the Gibbs energy by the Gordon-McBride iteration in `ln n`.
//!
//! Validated by `tests/equilibrium_tp.rs`.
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
//!     size = max(|dlnN|, max_j t_j)                              (after the update)
//!         t_j = |d_j| if ln n_j - ln N > ln(1e-8), else exp(ln n_j - ln N) |d_j|
//!     after a previous iteration passed lam == 1 and size <= options.tol:
//!         n_j = exp(ln n_j); return Equilibrium::new(t, sum n_j, it)
//!     otherwise remember whether lam == 1 and size <= options.tol
//!     (the extra full iteration, with any lam, counts toward options.max_iter)
//! Err(NoConvergence { iterations: options.max_iter })
//! ```
//!
use crate::error::{Error, check_positive, invalid};
use crate::float::Float;
use crate::options::Options;
use crate::outcome::Equilibrium;
use crate::system::System;
use crate::thermo::{Thermo, check_temperature, common_range};

/// Required workspace length: `(elements + 1) * (elements + 2) + 2 * species` values.
///
/// # Usage
/// Call it to size `work` for [`crate::equilibrium_tp()`]; do not guess the length.
/// `elements` and `species` are counts (no unit); use `system.elements()` and `system.species()`.
/// The length counts values of the float type, not bytes, and is the same for `f32` and `f64`.
/// Common mistake: swapping the two counts, which gives a different length.
///
/// # Examples
/// ```
/// use ricemath_combustion::equilibrium_work_len;
/// assert_eq!(equilibrium_work_len(2, 6), 24);
/// ```
///
/// # References
///
/// - Method: `docs/methods/equilibrium_tp.md#equilibrium_work_len`.
/// - Status: complete.
///
/// # See also
/// - [`crate::equilibrium_tp()`]: the solve that takes this workspace.
/// - [`crate::equilibrium_hp`]: equilibrium at fixed enthalpy and pressure.
/// - [`crate::equilibrium_sp`]: equilibrium at fixed entropy and pressure.
#[must_use]
pub fn equilibrium_work_len(elements: usize, species: usize) -> usize {
    elements
        .saturating_add(1)
        .saturating_mul(elements.saturating_add(2))
        .saturating_add(species.saturating_mul(2))
}

struct Lin<'a, T> {
    formula: &'a [T],
    b: &'a [T],
    elements: usize,
    gibbs: &'a [T],
    ln_n: &'a [T],
    ln_total: T,
    lnp: T,
}

/// Equilibrium moles at `t` (K) and dimensionless `p_ratio` relative to the data pressure.
/// Minimizes `G/(R t) = sum n_j (g_j/(R t) + ln(n_j/N) + ln p_ratio)` under `A n = b`.
/// A full step within `options.tol` triggers one extra iteration within `options.max_iter`.
///
/// # Usage
/// For a known `t` and pressure; use [`crate::equilibrium_hp`] or [`crate::equilibrium_sp`] if `t` is unknown.
/// `t`: K, finite, positive, within every species range. `p_ratio`: pressure / data pressure, > 0.
/// `n`: one value per species, in the mole unit of `b`; positive finite starts are warm, else `0.1 / s`.
/// `work`: at least [`equilibrium_work_len`] values. Gas phase only.
/// The tested bound is looser in `f32` (`2e-3 |n_j| + 1e-6 n_total`; `f64`: `1e-9`, `1e-12`).
/// Common mistakes: a pressure in Pa as `p_ratio`; an element that is in no species.
///
/// # Errors
/// In order: [`Error::NoSolution`] for disjoint temperature ranges; [`Error::InvalidInput`] or
/// [`Error::OutOfRange`] for `t`; [`Error::InvalidInput`] for `p_ratio`; [`Options::validate`]
/// errors; [`Error::InvalidInput`] for a wrong `n` length, then a short `work`.
/// [`Error::Singular`] propagates from the Newton solve; [`Error::NoConvergence`] reports
/// exhaustion of the iteration budget, including the extra iteration.
///
/// # Examples
/// ```
/// use ricemath_combustion::equilibrium_tp;
/// use ricemath_combustion::{Nasa7, Options, System};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let system = System::new(&sp, &[2.0], &[2.0]).unwrap();
/// let (mut n, mut work) = ([1.0], [0.0; 8]);
/// let result = equilibrium_tp(&system, 1500.0, 1.0, &Options::default(), &mut n, &mut work).unwrap();
/// assert_eq!((n[0], result.n_total), (1.0, 1.0));
/// ```
///
/// # References
///
/// - Gordon, S. (1994), section 2.3, equations (2.7a), (2.10), (2.11), (2.12a), (2.12b), pages 4-5; section 3.1, page 13; section 3.3, equations (3.1) to (3.4), page 14; read: direct.
/// - Method: `docs/methods/equilibrium_tp.md#equilibrium_tp`.
/// - Status: complete.
///
/// # See also
/// - [`crate::equilibrium_hp`]: fixed enthalpy and pressure; finds `t`.
/// - [`crate::equilibrium_sp`]: fixed entropy and pressure; finds `t`.
/// - [`equilibrium_work_len`]: the length of `work`.
/// - [`crate::flame_temperature_hp`]: flame temperature with given products (no dissociation).
pub fn equilibrium_tp<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    t: T,
    p_ratio: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Equilibrium<T>, Error> {
    let range = common_range(system.thermo()).ok_or(Error::NoSolution {
        reason: "the temperature ranges of the species do not overlap",
    })?;
    check_temperature("t", t, range)?;
    check_positive("p_ratio", p_ratio)?;
    options.validate()?;
    if n.len() != system.species() {
        return Err(invalid("n", "must have one value for each species"));
    }
    if work.len() < equilibrium_work_len(system.elements(), system.species()) {
        return Err(invalid("work", "shorter than equilibrium_work_len"));
    }
    let lnp = p_ratio.ln();
    let m = system.elements() + 1;
    let (matrix, rest) = work.split_at_mut(m * m);
    let (rhs, rest) = rest.split_at_mut(m);
    let (ln_n, rest) = rest.split_at_mut(n.len());
    let (gibbs, _) = rest.split_at_mut(n.len());
    for (species, slot) in system.thermo().iter().zip(gibbs.iter_mut()) {
        *slot = species.g_rt(t)?;
    }
    let mut ln_total = init_logs(n, ln_n);
    let mut finishing = false;
    for it in 1..=options.max_iter {
        let lin = Lin {
            formula: system.formula(),
            b: system.b(),
            elements: system.elements(),
            gibbs,
            ln_n,
            ln_total,
            lnp,
        };
        assemble(&lin, matrix, rhs);
        crate::solve_dense(m, matrix, rhs)?;
        let dln = rhs.last().copied().unwrap_or(T::ZERO);
        write_steps(&lin, rhs, n);
        let (lam, full) = step_factor(ln_n, ln_total, n, dln);
        for (slot, &dj) in ln_n.iter_mut().zip(n.iter()) {
            *slot = *slot + lam * dj;
        }
        ln_total = ln_total + lam * dln;
        if finishing {
            let mut total = T::ZERO;
            for (slot, &ln_j) in n.iter_mut().zip(ln_n.iter()) {
                *slot = ln_j.exp();
                total = total + *slot;
            }
            return Ok(Equilibrium::new(t, total, it));
        }
        let trace = T::from_f64(1e-8).ln();
        let size = ln_n
            .iter()
            .zip(n.iter())
            .fold(dln.abs(), |size, (&ln_j, &dj)| {
                let frac = ln_j - ln_total;
                let term = if frac > trace {
                    dj.abs()
                } else {
                    frac.exp() * dj.abs()
                };
                if term > size { term } else { size }
            });
        finishing = full && size <= options.tol;
    }
    Err(Error::NoConvergence {
        iterations: options.max_iter,
    })
}

fn init_logs<T: Float>(n: &[T], ln_n: &mut [T]) -> T {
    let warm = n.iter().all(|v| v.is_finite() && *v > T::ZERO);
    let total = if warm {
        n.iter().fold(T::ZERO, |sum, &nj| sum + nj)
    } else {
        T::from_f64(0.1)
    };
    let count = n.iter().fold(T::ZERO, |sum, _| sum + T::ONE);
    let cold = (total / count).ln();
    for (slot, &nj) in ln_n.iter_mut().zip(n.iter()) {
        *slot = if warm { nj.ln() } else { cold };
    }
    total.ln()
}

/// Fills the Newton matrix and the right side. Sums run in species order.
fn assemble<T: Float>(lin: &Lin<'_, T>, matrix: &mut [T], rhs: &mut [T]) {
    let m = lin.elements + 1;
    let total = lin.ln_total.exp();
    for (k, (row, rhs_slot)) in matrix.chunks_exact_mut(m).zip(rhs.iter_mut()).enumerate() {
        for (i, slot) in row.iter_mut().enumerate() {
            let sum = lin.ln_n.iter().enumerate().fold(T::ZERO, |sum, (j, ln_j)| {
                sum + atom(lin, j, k) * atom(lin, j, i) * ln_j.exp()
            });
            *slot = if k == lin.elements && i == lin.elements {
                sum - total
            } else {
                sum
            };
        }
        let mut sum_an = T::ZERO;
        let mut sum_an_mu = T::ZERO;
        for j in 0..lin.ln_n.len() {
            let nj = lin.ln_n.get(j).copied().unwrap_or(T::ZERO).exp();
            let ak = atom(lin, j, k);
            sum_an = sum_an + ak * nj;
            sum_an_mu = sum_an_mu + ak * nj * mu(lin, j);
        }
        let base = if k == lin.elements {
            lin.ln_total.exp()
        } else {
            lin.b.get(k).copied().unwrap_or(T::ZERO)
        };
        *rhs_slot = base - sum_an + sum_an_mu;
    }
}

/// Atoms of element `k` in species `j`. The closing column (`k == elements`) is 1.
fn atom<T: Float>(lin: &Lin<'_, T>, j: usize, k: usize) -> T {
    if k == lin.elements {
        T::ONE
    } else {
        lin.formula
            .get(k * lin.ln_n.len() + j)
            .copied()
            .unwrap_or(T::ZERO)
    }
}

fn mu<T: Float>(lin: &Lin<'_, T>, j: usize) -> T {
    let ln_j = lin.ln_n.get(j).copied().unwrap_or(T::ZERO);
    let g = lin.gibbs.get(j).copied().unwrap_or(T::ZERO);
    g + ln_j - lin.ln_total + lin.lnp
}

fn write_steps<T: Float>(lin: &Lin<'_, T>, pi: &[T], steps: &mut [T]) {
    let dln = pi.last().copied().unwrap_or(T::ZERO);
    for (j, slot) in steps.iter_mut().enumerate() {
        let mut sum = T::ZERO;
        for i in 0..lin.elements {
            let ai = atom(lin, j, i);
            sum = sum + ai * pi.get(i).copied().unwrap_or(T::ZERO);
        }
        *slot = -mu(lin, j) + sum + dln;
    }
}

/// The step factor `(lam, full)`. `full` is true when `lam` is exactly 1.
fn step_factor<T: Float>(ln_n: &[T], ln_total: T, steps: &[T], dln: T) -> (T, bool) {
    let five = T::TWO + T::TWO + T::ONE;
    let mut big = five * dln.abs();
    let mut lam2 = T::ONE;
    let trace = T::from_f64(1e-8).ln();
    // The stub's truncated constant, about ln(1e4), not a recomputed logarithm.
    let floor = T::from_f64(9.210_340_4);
    for (&ln_j, &dj) in ln_n.iter().zip(steps.iter()) {
        let frac = ln_j - ln_total;
        if frac > trace {
            let mag = dj.abs();
            if mag > big {
                big = mag;
            }
        } else if dj - dln > T::ZERO {
            let next = ((-frac - floor) / (dj - dln)).abs();
            if next < lam2 {
                lam2 = next;
            }
        }
    }
    let limited = big > T::TWO;
    let lam1 = if limited { T::TWO / big } else { T::ONE };
    if lam2 < lam1 {
        (lam2, false)
    } else {
        (lam1, !limited)
    }
}

#[rustfmt::skip]
#[path = "generated/equilibrium_tp.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::step_factor;
    use crate::Float;

    #[test]
    fn full_step_and_total_limit_boundaries() {
        assert_eq!(step_factor(&[0.0_f64], 0.0, &[0.0], 1.0), (0.4, false));
        assert_eq!(step_factor(&[0.0_f64], 0.0, &[2.0], 0.0), (1.0, true));
        assert_eq!(step_factor(&[0.0_f64], 0.0, &[4.0], 0.0), (0.5, false));
    }

    #[test]
    fn trace_growth_is_limited_but_decline_is_full() {
        // Exact inputs make the trace cap one half, without reproducing the algorithm.
        let floor = 9.210_340_4_f64;
        assert_eq!(
            step_factor(&[-2.0 * floor], 0.0, &[2.0 * floor], 0.0),
            (0.5, false)
        );
        assert_eq!(
            step_factor(&[-2.0 * floor], 0.0, &[-2.0 * floor], 0.0),
            (1.0, true)
        );
        assert_eq!(step_factor(&[-2.0 * floor], 0.0, &[0.0], 0.0), (1.0, true));
        assert_eq!(step_factor(&[-2.0 * floor], 0.0, &[1.0], 0.0), (1.0, true));
        assert_eq!(
            step_factor(&[-2.0 * floor], 0.0, &[2.0 * floor + 0.25], 0.25),
            (0.5, false)
        );
        assert_eq!(
            step_factor(&[-2.0 * floor], 0.0, &[2.0 * floor - 0.25], -0.25),
            (0.5, false)
        );
        let trace = Float::ln(1e-8_f64);
        assert_eq!(step_factor(&[trace], 0.0, &[-4.0], 0.0), (1.0, true));
    }
    #[test]
    fn trace_at_threshold_uses_weighted_convergence_size() {
        use crate::{Nasa7, Options, System};
        let c = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let species = [Nasa7::new(0.5_f64, 1.0, 2.0, c, c).unwrap(); 2];
        let trace_moles = Float::exp(Float::ln(1e-8_f64) - 1.0);
        let totals = [2.0 * trace_moles, 1.0 - 2.0 * trace_moles];
        let system = System::new(&species, &[1.0, 0.0, 0.0, 1.0], &totals).unwrap();
        let mut n = [trace_moles, 1.0 - trace_moles];
        let mut work = [0.0; 16];
        let result = super::equilibrium_tp(
            &system,
            1.0,
            1.0,
            &Options {
                tol: 1e-6,
                max_iter: 2,
            },
            &mut n,
            &mut work,
        )
        .unwrap();
        assert_eq!(result.iterations, 2);
    }
}
