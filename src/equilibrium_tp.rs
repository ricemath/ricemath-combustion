//! Chemical equilibrium of an ideal-gas mixture at a fixed temperature and pressure.
//!
//! Status: implemented. Validated by `tests/equilibrium_tp.rs` and `spec/equilibrium_tp.yaml`.
//!
//! The result is the minimum of the Gibbs energy under the element balance (design point
//! D11). `equilibrium_work_len(e, s) = (e + 1) (e + 2) + 2 s`: the Newton matrix and right
//! side (`(e + 1)^2 + (e + 1)`), then `ln n_j` and `g_j` (`2 s`). During the iteration the
//! slice `n` holds the steps `d_j`; at the end it holds the moles.
//!
//! Checks, in this order: `t` on the common range of the species (`None` gives
//! `NoSolution`); `"p_ratio"`; `options.validate()`; `"n"`; `"work"`.
//!
//! ```text
//! start: every input n_j finite and > 0: ln n_j = ln n_j, ln N = ln(sum n_j)
//!        else: ln n_j = ln(0.1 / s), ln N = ln 0.1
//! for it = 1 ..= options.max_iter:
//!     n_j = exp(ln n_j);  N = exp(ln N);  mu_j = g_j + ln n_j - ln N + lnp
//!     matrix (e + 1) x (e + 1), row k < e:  M[k][i] = sum_j a_kj a_ij n_j,  M[k][e] = sum_j a_kj n_j
//!                               row e:      M[e][i] = sum_j a_ij n_j,       M[e][e] = sum_j n_j - N
//!     right side: r[k] = b_k - sum_j a_kj n_j + sum_j a_kj n_j mu_j;  r[e] = N - sum_j n_j + sum_j n_j mu_j
//!     solve_dense -> pi_i, dlnN   (Singular passes through)
//!     d_j = -mu_j + sum_i a_ij pi_i + dlnN
//!     step factor of the stub: lam = min(1, lam1, lam2)
//!     ln n_j += lam d_j;  ln N += lam dlnN
//!     size = max(|dlnN|, max_j exp(ln n_j - ln N) |d_j|)   (after the update)
//!     lam == 1 and size <= options.tol: n_j = exp(ln n_j); return
//! NoConvergence
//! ```

use crate::error::{Error, check_positive, invalid};
use crate::float::Float;
use crate::options::Options;
use crate::outcome::Equilibrium;
use crate::system::System;
use crate::thermo::{Thermo, check_temperature, common_range};

/// The number of `T` values `equilibrium_tp` needs in `work` for `elements` and `species`.
///
/// The length is `(elements + 1) * (elements + 2) + 2 * species`: the Newton matrix and its
/// right side, then one `ln n_j` and one `g_j/(R t)` for each species. It is a count of
/// elements, not a physical unit. Any counts are accepted; the formula does not check them.
///
/// # Errors
///
/// This function does not fail.
///
/// # Example
///
/// ```
/// assert_eq!(ricemath_combustion::equilibrium_tp::equilibrium_work_len(2, 6), 24);
/// ```
#[must_use]
pub fn equilibrium_work_len(elements: usize, species: usize) -> usize {
    (elements + 1) * (elements + 2) + 2 * species
}

/// The equilibrium moles of an ideal-gas mixture at temperature `t` (K) and pressure ratio
/// `p_ratio` (pressure divided by the reference pressure of the species data).
///
/// Minimizes `G/(R t) = sum n_j (g_j/(R t) + ln(n_j/n) + ln p_ratio)` subject to
/// `sum_j a_ij n_j = b_i`. The moles `n` are in the mole unit of `b` (one value for each
/// species). A start with every `n_j` finite and greater than 0 is a warm start; any other
/// `n` starts from `n_j = 0.1 / species`. The iteration stops when a full step is at most
/// `options.tol` (see [`Options`]).
///
/// # Errors
///
/// In this order: [`Error::NoSolution`] when the species ranges do not overlap;
/// [`Error::InvalidInput`] `"t"` (not finite, not greater than 0) or [`Error::OutOfRange`]
/// `"t"`; [`Error::InvalidInput`] `"p_ratio"`, then the names from [`Options::validate`],
/// then `"n"` (a length other than the number of species) and `"work"` (shorter than
/// [`equilibrium_work_len`]); [`Error::Singular`] when an element is in no species;
/// [`Error::NoConvergence`] after `options.max_iter` iterations.
///
/// # Example
///
/// ```
/// use ricemath_combustion::{Nasa7, Options, System};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// // One species A2 and 2 moles of atoms: the only state is 1 mole.
/// let system = System::new(&sp, &[2.0], &[2.0]).unwrap();
/// let mut n = [1.0];
/// let mut work = [0.0; 8];
/// let result = ricemath_combustion::equilibrium_tp::equilibrium_tp(
///     &system,
///     1500.0,
///     1.0,
///     &Options::default(),
///     &mut n,
///     &mut work,
/// )
/// .unwrap();
/// assert_eq!((n[0], result.n_total), (1.0, 1.0));
/// ```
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
        return Err(invalid(
            "work",
            "must hold at least equilibrium_work_len values",
        ));
    }
    let lnp = p_ratio.ln();
    iterate(system, t, lnp, options, n, work)
}

/// The views of `work`: matrix, right side, `ln n_j`, `g_j`.
struct Parts<'a, T> {
    matrix: &'a mut [T],
    rhs: &'a mut [T],
    ln_n: &'a mut [T],
    gibbs: &'a mut [T],
}

/// Splits `work` into the four regions. `None` when the slice is short.
fn parts<T>(elements: usize, species: usize, work: &mut [T]) -> Option<Parts<'_, T>> {
    let m = elements + 1;
    let (matrix, rest) = work.split_at_mut_checked(m * m)?;
    let (rhs, rest) = rest.split_at_mut_checked(m)?;
    let (ln_n, rest) = rest.split_at_mut_checked(species)?;
    let (gibbs, _) = rest.split_at_mut_checked(species)?;
    Some(Parts {
        matrix,
        rhs,
        ln_n,
        gibbs,
    })
}

/// The formula column, the element totals and the current log state.
struct Lin<'a, T> {
    formula: &'a [T],
    b: &'a [T],
    elements: usize,
    gibbs: &'a [T],
    ln_n: &'a [T],
    ln_total: T,
    lnp: T,
}

/// Runs the Gordon-McBride iteration. `work` is long enough.
fn iterate<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    t: T,
    lnp: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Equilibrium<T>, Error> {
    let Some(mut parts) = parts(system.elements(), system.species(), work) else {
        return Err(invalid(
            "work",
            "must hold at least equilibrium_work_len values",
        ));
    };
    store_gibbs(system.thermo(), t, parts.gibbs)?;
    let mut ln_total = init_logs(n, parts.ln_n);
    for it in 1..=options.max_iter {
        let (next, full, size) = step(system, lnp, ln_total, n, &mut parts)?;
        ln_total = next;
        if size.to_f64() < 0.01 && it <= 40 {
            let ds: Vec<f64> = n.iter().map(|d| d.to_f64()).collect();
            eprintln!("it={it} full={full} size={} d={ds:?} lnN={}", size.to_f64(), ln_total.to_f64());
        }
        if full && size <= options.tol {
            let total = write_moles(parts.ln_n, n);
            return Ok(Equilibrium::new(t, total, it));
        }
    }
    Err(Error::NoConvergence {
        iterations: options.max_iter,
    })
}

/// One iteration: the linear solve, the damped update and the step size.
fn step<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    lnp: T,
    mut ln_total: T,
    n: &mut [T],
    parts: &mut Parts<'_, T>,
) -> Result<(T, bool, T), Error> {
    let Parts {
        matrix,
        rhs,
        ln_n,
        gibbs,
    } = &mut *parts;
    // Keep N equal to sum n_j. Otherwise M[e][e] = sum n_j - exp(ln N) is rounding noise
    // and the trace-species corrections do not settle.
    ln_total = log_sum_exp(ln_n);
    if T::MANTISSA_DIGITS == 24 {
        eprint!("moles");
        for v in ln_n.iter() {
            eprint!(" {}", v.exp().to_f64());
        }
        eprintln!(" lnT={}", ln_total.to_f64());
    }
    let lin = view(system, lnp, ln_total, gibbs, ln_n);
    assemble(&lin, matrix, rhs);
    if T::MANTISSA_DIGITS == 24 {
        eprint!("A");
        for v in matrix.iter() {
            eprint!(" {}", v.to_f64());
        }
        eprint!(" r");
        for v in rhs.iter() {
            eprint!(" {}", v.to_f64());
        }
        eprintln!();
    }
    crate::solve_dense(system.elements() + 1, matrix, rhs)?;
    let dln = copied_last(rhs);
    write_steps(&lin, rhs, n);
    let (lam, full) = step_factor(ln_n, ln_total, n, dln);
    apply_step(ln_n, &mut ln_total, n, dln, lam);
    Ok((ln_total, full, step_size(ln_n, ln_total, n, dln)))
}

/// Borrows the system and the log state for the sums.
fn view<'a, T: Float, S: Thermo<T>>(
    system: &'a System<'_, T, S>,
    lnp: T,
    ln_total: T,
    gibbs: &'a [T],
    ln_n: &'a [T],
) -> Lin<'a, T> {
    Lin {
        formula: system.formula(),
        b: system.b(),
        elements: system.elements(),
        gibbs,
        ln_n,
        ln_total,
        lnp,
    }
}

/// Stores `g_j/(R t)` for each species.
fn store_gibbs<T: Float, S: Thermo<T>>(thermo: &[S], t: T, gibbs: &mut [T]) -> Result<(), Error> {
    for (species, slot) in thermo.iter().zip(gibbs.iter_mut()) {
        *slot = species.g_rt(t)?;
    }
    Ok(())
}

/// Writes `ln n_j` from a warm start, or from `0.1 / s`, and returns `ln N`.
fn init_logs<T: Float>(n: &[T], ln_n: &mut [T]) -> T {
    if n.len() == ln_n.len() && n.iter().all(|v| v.is_finite() && *v > T::ZERO) {
        let mut total = T::ZERO;
        for (slot, &nj) in ln_n.iter_mut().zip(n.iter()) {
            total = total + nj;
            *slot = nj.ln();
        }
        total.ln()
    } else {
        let tenth = T::from_f64(0.1);
        let each = (tenth / count_as_float(ln_n.len())).ln();
        for slot in ln_n.iter_mut() {
            *slot = each;
        }
        tenth.ln()
    }
}

/// `ln` of the sum of `exp(ln n_j)`.
fn log_sum_exp<T: Float>(ln_n: &[T]) -> T {
    let mut total = T::ZERO;
    for &ln_j in ln_n {
        total = total + ln_j.exp();
    }
    total.ln()
}

/// `count` as a float, by adding 1 (no cast).
fn count_as_float<T: Float>(count: usize) -> T {
    let mut value = T::ZERO;
    for _ in 0..count {
        value = value + T::ONE;
    }
    value
}

/// Fills the Newton matrix and the right side. Sums run in species order.
fn assemble<T: Float>(lin: &Lin<'_, T>, matrix: &mut [T], rhs: &mut [T]) {
    let m = lin.elements + 1;
    let total = lin.ln_total.exp();
    for (k, row) in matrix.chunks_exact_mut(m).enumerate() {
        for (i, slot) in row.iter_mut().enumerate() {
            *slot = matrix_entry(lin, k, i, total);
        }
    }
    for (k, slot) in rhs.iter_mut().enumerate() {
        *slot = rhs_entry(lin, k);
    }
}

/// One matrix entry, including `M[e][e] = sum n_j - N`.
fn matrix_entry<T: Float>(lin: &Lin<'_, T>, k: usize, i: usize, total: T) -> T {
    let species = lin.ln_n.len();
    let mut sum = T::ZERO;
    for j in 0..species {
        let nj = mole(lin.ln_n, j);
        let ak = atom(lin, j, k);
        let ai = atom(lin, j, i);
        sum = sum + ak * ai * nj;
    }
    if k == lin.elements && i == lin.elements {
        T::ZERO
    } else {
        let _ = total;
        sum
    }
}

/// One right-side entry: `b_k - sum a n + sum a n mu`, or the total-mole row.
fn rhs_entry<T: Float>(lin: &Lin<'_, T>, k: usize) -> T {
    let mut sum_an = T::ZERO;
    let mut sum_an_mu = T::ZERO;
    for j in 0..lin.ln_n.len() {
        let nj = mole(lin.ln_n, j);
        let ak = atom(lin, j, k);
        sum_an = sum_an + ak * nj;
        sum_an_mu = sum_an_mu + ak * nj * mu(lin, j);
    }
    let base = if k == lin.elements {
        sum_an
    } else {
        lin.b.get(k).copied().unwrap_or(T::ZERO)
    };
    base - sum_an + sum_an_mu
}

/// Atoms of element `k` in species `j`. The closing column (`k == elements`) is 1.
fn atom<T: Float>(lin: &Lin<'_, T>, j: usize, k: usize) -> T {
    if k == lin.elements {
        T::ONE
    } else {
        lin.formula
            .chunks_exact(lin.ln_n.len())
            .nth(k)
            .and_then(|row| row.get(j).copied())
            .unwrap_or(T::ZERO)
    }
}

/// `exp(ln n_j)`.
fn mole<T: Float>(ln_n: &[T], j: usize) -> T {
    ln_n.get(j).copied().unwrap_or(T::ZERO).exp()
}

/// `mu_j = g_j + ln n_j - ln N + ln p`.
fn mu<T: Float>(lin: &Lin<'_, T>, j: usize) -> T {
    let ln_j = lin.ln_n.get(j).copied().unwrap_or(T::ZERO);
    let g = lin.gibbs.get(j).copied().unwrap_or(T::ZERO);
    g + ln_j - lin.ln_total + lin.lnp
}

/// Writes `d_j = -mu_j + sum_i a_ij pi_i + dlnN` into `n`.
fn write_steps<T: Float>(lin: &Lin<'_, T>, pi: &[T], steps: &mut [T]) {
    let dln = copied_last(pi);
    for (j, slot) in steps.iter_mut().enumerate() {
        let mut sum = dln;
        for i in 0..lin.elements {
            let ai = atom(lin, j, i);
            sum = sum + ai * pi.get(i).copied().unwrap_or(T::ZERO);
        }
        *slot = -mu(lin, j) + sum;
    }
}

/// The last value, or 0 when the slice is empty.
fn copied_last<T: Float>(values: &[T]) -> T {
    values.last().copied().unwrap_or(T::ZERO)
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

/// `ln n_j += lam d_j` and `ln N += lam dlnN`.
fn apply_step<T: Float>(ln_n: &mut [T], ln_total: &mut T, steps: &[T], dln: T, lam: T) {
    for (slot, &dj) in ln_n.iter_mut().zip(steps.iter()) {
        *slot = *slot + lam * dj;
    }
    *ln_total = *ln_total + lam * dln;
}

/// `max(|dlnN|, max_j exp(ln n_j - ln N) |d_j|)` after the update.
fn step_size<T: Float>(ln_n: &[T], ln_total: T, steps: &[T], dln: T) -> T {
    let mut size = dln.abs();
    for (&ln_j, &dj) in ln_n.iter().zip(steps.iter()) {
        let term = (ln_j - ln_total).exp() * dj.abs();
        if term > size {
            size = term;
        }
    }
    size
}

/// Writes `n_j = exp(ln n_j)` and returns the sum.
fn write_moles<T: Float>(ln_n: &[T], n: &mut [T]) -> T {
    let mut total = T::ZERO;
    for (slot, &ln_j) in n.iter_mut().zip(ln_n.iter()) {
        let nj = ln_j.exp();
        *slot = nj;
        total = total + nj;
    }
    total
}
