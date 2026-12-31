//! Gas-phase equilibrium with the temperature in the same Newton system: given `t` and
//! pressure, enthalpy and pressure, or entropy and pressure.
//!
//! Validated by `tests/equilibrium_newton.rs`.
//!
//! The unknowns are the element potentials `pi_i`, `d ln N` and `d ln t`; the matrix has
//! `e + 2` rows (`e` elements). The element, mole-sum and state rows follow the
//! linearised conditions of NASA RP-1311 part 1, section 2.4 (read: direct); the
//! temperature column of a row is its coefficient times `h_j`, the state row of an
//! assigned enthalpy or entropy adds the frozen heat capacity on its diagonal. The step
//! control is that of [`crate::equilibrium_tp()`] with `5 |d ln t|` joining the bound of the
//! largest step (so a temperature step is at most 0.4 per iteration).
//!
//! `equilibrium_newton_work_len(e, s) = (e + 2) (e + 2) + (e + 2) + 2 s`.
//!
//! Checks, in this order: `"t"`/`"t_start"` and the common range (`NoSolution` for disjoint
//! ranges), `"h_r"` / `"s_r"` finite, `"p_ratio"` positive, [`Options::validate`], `"n"`
//! length, `"work"` length.
use crate::error::{Error, check_finite, check_positive, invalid};
use crate::float::Float;
use crate::options::Options;
use crate::outcome::Equilibrium;
use crate::system::System;
use crate::thermo::{Thermo, check_temperature, common_range};

/// Which state is assigned.
#[derive(Clone, Copy)]
enum Mode<T> {
    Tp,
    Hp(T),
    Sp(T),
}

/// Required workspace length: `(e + 2) (e + 2) + (e + 2) + 2 s` values.
///
/// # Usage
/// Size `work` for [`equilibrium_newton_tp()`], [`equilibrium_newton_hp()`] and
/// [`equilibrium_newton_sp()`]. `elements` and `species` are counts; the unit is values of
/// the float type, equal for `f32` and `f64`.
///
/// # Examples
/// ```
/// use ricemath_combustion::equilibrium_newton::equilibrium_newton_work_len;
/// assert_eq!(equilibrium_newton_work_len(2, 6), 16 + 4 + 12);
/// ```
///
/// # References
///
/// - Method: `docs/methods/equilibrium_newton.md#equilibrium_newton_work_len`.
/// - Status: complete.
///
/// # See also
/// - [`equilibrium_newton_hp()`]: a solve that takes this workspace.
#[must_use]
pub fn equilibrium_newton_work_len(elements: usize, species: usize) -> usize {
    let e2 = elements.saturating_add(2);
    e2.saturating_mul(e2)
        .saturating_add(e2)
        .saturating_add(species.saturating_mul(2))
}

/// Equilibrium at `t` (K) and `p_ratio`; the temperature row is `d ln t = 0`.
///
/// # Usage
/// Same result as [`crate::equilibrium_tp()`] by the combined matrix. `t`: K, finite, in the
/// common range. `p_ratio`: pressure / data pressure, > 0. `n`: one value per species (warm
/// start when all positive and finite). `work`: at least [`equilibrium_newton_work_len`].
///
/// # Errors
/// [`Error::NoSolution`], [`Error::InvalidInput`] or [`Error::OutOfRange`] for `t`;
/// [`Error::InvalidInput`] for `p_ratio`, `n`, `work`; [`Options::validate`] errors;
/// [`Error::Singular`]; [`Error::NoConvergence`].
///
/// # Examples
/// ```
/// use ricemath_combustion::equilibrium_newton::equilibrium_newton_tp;
/// use ricemath_combustion::{Nasa7, Options, System};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let system = System::new(&sp, &[2.0], &[2.0]).unwrap();
/// let (mut n, mut work) = ([1.0], [0.0; 14]);
/// let r = equilibrium_newton_tp(&system, 1500.0, 1.0, &Options::default(), &mut n, &mut work).unwrap();
/// assert_eq!((n[0], r.n_total), (1.0, 1.0));
/// ```
///
/// # References
///
/// - Gordon, S. (1994), section 2.4; read: direct.
/// - Method: `docs/methods/equilibrium_newton.md#equilibrium_newton_tp`.
/// - Status: complete.
///
/// # See also
/// - [`equilibrium_newton_hp()`]: fixed enthalpy; finds `t`.
pub fn equilibrium_newton_tp<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    t: T,
    p_ratio: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Equilibrium<T>, Error> {
    solve(system, Mode::Tp, ("t", t), p_ratio, options, n, work)
}

/// Equilibrium at assigned enthalpy `h_r` (`H/R`, mol K) and `p_ratio`; finds `t`.
///
/// # Usage
/// `h_r`: finite, in the moles of `b`, for example from [`crate::mixture_h_r`].
/// `t_start`: K, a first guess in the common range (a guess within a factor 1.5 of the answer
/// is enough for the tested mixtures). `p_ratio`: pressure / data pressure, > 0.
/// `n` and `work` as [`equilibrium_newton_tp()`]. The result `t` is in K.
///
/// # Errors
/// As [`equilibrium_newton_tp()`], with `"h_r"` not finite as [`Error::InvalidInput`] and
/// `t_start` outside the range as for `t`.
///
/// # Examples
/// ```
/// use ricemath_combustion::equilibrium_newton::equilibrium_newton_hp;
/// use ricemath_combustion::{Nasa7, Options, System, mixture_h_r};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let system = System::new(&sp, &[2.0], &[2.0]).unwrap();
/// let h = mixture_h_r(&sp, &[1.0], 1800.0).unwrap();
/// let (mut n, mut work) = ([1.0], [0.0; 14]);
/// let r = equilibrium_newton_hp(&system, h, 1.0, 1200.0, &Options::default(), &mut n, &mut work).unwrap();
/// assert!((r.t - 1800.0).abs() < 1e-6);
/// ```
///
/// # References
///
/// - Gordon, S. (1994), section 2.4; read: direct.
/// - Method: `docs/methods/equilibrium_newton.md#equilibrium_newton_hp`.
/// - Status: complete.
///
/// # See also
/// - [`crate::equilibrium_hp`]: the root-search solver with the same result.
pub fn equilibrium_newton_hp<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    h_r: T,
    p_ratio: T,
    t_start: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Equilibrium<T>, Error> {
    check_finite("h_r", h_r)?;
    solve(
        system,
        Mode::Hp(h_r),
        ("t_start", t_start),
        p_ratio,
        options,
        n,
        work,
    )
}

/// Equilibrium at assigned entropy `s_r` (`S/R`, mol, with the mixing term) and `p_ratio`.
///
/// # Usage
/// `s_r`: finite, as from [`crate::mixture_s_r`]. Other arguments as
/// [`equilibrium_newton_hp()`]. The result `t` is in K.
///
/// # Errors
/// As [`equilibrium_newton_hp()`], with `"s_r"`.
///
/// # Examples
/// ```
/// use ricemath_combustion::equilibrium_newton::equilibrium_newton_sp;
/// use ricemath_combustion::{Nasa7, Options, System, mixture_s_r};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let system = System::new(&sp, &[2.0], &[2.0]).unwrap();
/// let s = mixture_s_r(&sp, &[1.0], 1800.0, 1.0).unwrap();
/// let (mut n, mut work) = ([1.0], [0.0; 14]);
/// let r = equilibrium_newton_sp(&system, s, 1.0, 1200.0, &Options::default(), &mut n, &mut work).unwrap();
/// assert!((r.t - 1800.0).abs() < 1e-6);
/// ```
///
/// # References
///
/// - Gordon, S. (1994), section 2.4; read: direct.
/// - Method: `docs/methods/equilibrium_newton.md#equilibrium_newton_sp`.
/// - Status: complete.
///
/// # See also
/// - [`crate::equilibrium_sp`]: the root-search solver with the same result.
pub fn equilibrium_newton_sp<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    s_r: T,
    p_ratio: T,
    t_start: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Equilibrium<T>, Error> {
    check_finite("s_r", s_r)?;
    solve(
        system,
        Mode::Sp(s_r),
        ("t_start", t_start),
        p_ratio,
        options,
        n,
        work,
    )
}

fn solve<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    mode: Mode<T>,
    start: (&'static str, T),
    p_ratio: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Equilibrium<T>, Error> {
    let (t_name, t0) = start;
    let range = common_range(system.thermo()).ok_or(Error::NoSolution {
        reason: "the temperature ranges of the species do not overlap",
    })?;
    check_temperature(t_name, t0, range)?;
    check_positive("p_ratio", p_ratio)?;
    options.validate()?;
    if n.len() != system.species() {
        return Err(invalid("n", "must have one value for each species"));
    }
    if work.len() < equilibrium_newton_work_len(system.elements(), system.species()) {
        return Err(invalid("work", "shorter than equilibrium_newton_work_len"));
    }
    let lnp = p_ratio.ln();
    let m = system.elements() + 2;
    let (matrix, rest) = work.split_at_mut(m * m);
    let (rhs, rest) = rest.split_at_mut(m);
    let (ln_n, _) = rest.split_at_mut(n.len());
    let mut ln_total = init_logs(n, ln_n);
    let mut t = t0;
    let mut finishing = false;
    for it in 1..=options.max_iter {
        assemble((system, mode, t, lnp), (ln_n, ln_total), matrix, rhs)?;
        crate::solve_dense(m, matrix, rhs)?;
        let dln = rhs.get(m - 2).copied().unwrap_or(T::ZERO);
        let dlt = rhs.get(m - 1).copied().unwrap_or(T::ZERO);
        for (j, (slot, sp)) in n.iter_mut().zip(system.thermo()).enumerate() {
            let sum = (0..m - 2).fold(T::ZERO, |acc, i| {
                acc + formula(system, i, j) * rhs.get(i).copied().unwrap_or(T::ZERO)
            });
            let mu = mu_of(sp, t, ln_n, ln_total, lnp, j)?;
            *slot = -mu + sum + dln + sp.h_rt(t)? * dlt;
        }
        let (lam, full) = step_factor(ln_n, ln_total, n, dln, dlt);
        for (slot, &dj) in ln_n.iter_mut().zip(n.iter()) {
            *slot = *slot + lam * dj;
        }
        ln_total = ln_total + lam * dln;
        let (lo, hi) = range;
        let next = t * (lam * dlt).exp();
        t = if next < lo {
            lo
        } else if next > hi {
            hi
        } else {
            next
        };
        if finishing {
            let mut total = T::ZERO;
            for (slot, &ln_j) in n.iter_mut().zip(ln_n.iter()) {
                *slot = ln_j.exp();
                total = total + *slot;
            }
            return Ok(Equilibrium::new(t, total, it));
        }
        let trace = T::from_f64(1e-8).ln();
        let start = if dln.abs() > dlt.abs() {
            dln.abs()
        } else {
            dlt.abs()
        };
        let size = ln_n.iter().zip(n.iter()).fold(start, |size, (&ln_j, &dj)| {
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

fn formula<T: Float, S: Thermo<T>>(system: &System<'_, T, S>, i: usize, j: usize) -> T {
    system
        .formula()
        .get(i * system.species() + j)
        .copied()
        .unwrap_or(T::ZERO)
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

fn mu_of<T: Float, S: Thermo<T>>(
    sp: &S,
    t: T,
    ln_n: &[T],
    ln_total: T,
    lnp: T,
    j: usize,
) -> Result<T, Error> {
    let ln_j = ln_n.get(j).copied().unwrap_or(T::ZERO);
    Ok(sp.g_rt(t)? + ln_j - ln_total + lnp)
}

/// Fills the `m x m` matrix and right side (`m = e + 2`); sums run in species order.
fn assemble<T: Float, S: Thermo<T>>(
    point: (&System<'_, T, S>, Mode<T>, T, T),
    logs: (&[T], T),
    matrix: &mut [T],
    rhs: &mut [T],
) -> Result<(), Error> {
    let (system, mode, t, lnp) = point;
    let (ln_n, ln_total) = logs;
    let e = system.elements();
    let m = e + 2;
    matrix.fill(T::ZERO);
    rhs.fill(T::ZERO);
    let total = ln_total.exp();
    let (mut enthalpy_sum, mut cp_f, mut entropy_sum) = (T::ZERO, T::ZERO, T::ZERO);
    for (j, sp) in system.thermo().iter().enumerate() {
        let nj = ln_n.get(j).copied().unwrap_or(T::ZERO).exp();
        let h = sp.h_rt(t)?;
        let mu = mu_of(sp, t, ln_n, ln_total, lnp, j)?;
        let state_s = h - mu;
        enthalpy_sum = enthalpy_sum + nj * h;
        entropy_sum = entropy_sum + nj * state_s;
        cp_f = cp_f + nj * sp.cp_r(t)?;
        // Row and column factors of species j: elements, the mole sum, the state.
        let factor = |k: usize| -> T {
            if k < e {
                formula(system, k, j)
            } else if k == e {
                T::ONE
            } else if k == e + 1 {
                h
            } else {
                T::ZERO
            }
        };
        for (k, (row, slot)) in matrix.chunks_exact_mut(m).zip(rhs.iter_mut()).enumerate() {
            if k > e {
                continue;
            }
            let c = factor(k);
            for (col, cell) in row.iter_mut().enumerate() {
                *cell = *cell + c * factor(col) * nj;
            }
            let base = match k.cmp(&e) {
                core::cmp::Ordering::Less => -(c * nj),
                core::cmp::Ordering::Equal => -nj,
                core::cmp::Ordering::Greater => T::ZERO,
            };
            *slot = *slot + base + c * nj * mu;
        }
    }
    for (k, (row, slot)) in matrix.chunks_exact_mut(m).zip(rhs.iter_mut()).enumerate() {
        match k.cmp(&e) {
            core::cmp::Ordering::Less => {
                *slot = *slot + system.b().get(k).copied().unwrap_or(T::ZERO);
            }
            core::cmp::Ordering::Equal => {
                *slot = *slot + total;
                if let Some(cell) = row.get_mut(e) {
                    *cell = *cell - total;
                }
            }
            core::cmp::Ordering::Greater => match mode {
                Mode::Tp => {
                    *slot = T::ZERO;
                    if let Some(cell) = row.get_mut(k) {
                        *cell = T::ONE;
                    }
                }
                Mode::Hp(h_r) => {
                    *slot = h_r / t - enthalpy_sum;
                }
                Mode::Sp(s_r) => {
                    *slot = s_r - entropy_sum;
                }
            },
        }
    }
    if !matches!(mode, Mode::Tp) {
        fill_state_row(point, logs, cp_f, matrix, rhs)?;
    }
    Ok(())
}

/// The state row needs its own pass: the row factor times the column factors.
fn fill_state_row<T: Float, S: Thermo<T>>(
    point: (&System<'_, T, S>, Mode<T>, T, T),
    logs: (&[T], T),
    cp_f: T,
    matrix: &mut [T],
    rhs: &mut [T],
) -> Result<(), Error> {
    let (system, mode, t, lnp) = point;
    let (ln_n, ln_total) = logs;
    let e = system.elements();
    let m = e + 2;
    let (_, last) = matrix.split_at_mut((m - 1) * m);
    let mut mu_sum = T::ZERO;
    for (j, sp) in system.thermo().iter().enumerate() {
        let nj = ln_n.get(j).copied().unwrap_or(T::ZERO).exp();
        let h = sp.h_rt(t)?;
        let mu = mu_of(sp, t, ln_n, ln_total, lnp, j)?;
        let c = match mode {
            Mode::Sp(_) => h - mu,
            _ => h,
        };
        for (col, cell) in last.iter_mut().enumerate() {
            let f = match col.cmp(&e) {
                core::cmp::Ordering::Less => formula(system, col, j),
                core::cmp::Ordering::Equal => T::ONE,
                core::cmp::Ordering::Greater => h,
            };
            *cell = *cell + c * f * nj;
        }
        mu_sum = mu_sum + c * nj * mu;
    }
    if let Some(cell) = last.get_mut(m - 1) {
        *cell = *cell + cp_f;
    }
    if let Some(slot) = rhs.get_mut(m - 1) {
        *slot = *slot + mu_sum;
    }
    Ok(())
}

/// The step factor `(lam, full)`; `full` is true when `lam` is exactly 1.
fn step_factor<T: Float>(ln_n: &[T], ln_total: T, steps: &[T], dln: T, dlt: T) -> (T, bool) {
    let five = T::TWO + T::TWO + T::ONE;
    let mut big = five * dln.abs();
    if five * dlt.abs() > big {
        big = five * dlt.abs();
    }
    let mut lam2 = T::ONE;
    let trace = T::from_f64(1e-8).ln();
    let floor = T::from_f64(9.210_340_4);
    for (&ln_j, &dj) in ln_n.iter().zip(steps.iter()) {
        let frac = ln_j - ln_total;
        if frac > trace {
            if dj.abs() > big {
                big = dj.abs();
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
#[path = "generated/equilibrium_newton.rs"]
mod forms;
pub use forms::*;
