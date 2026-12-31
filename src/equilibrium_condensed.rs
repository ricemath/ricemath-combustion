//! Pure condensed phases with an ideal gas at assigned temperature and pressure.
//!
//! NASA RP-1311 part 1, section 2.3 supplies the reduced Gibbs equations;
//! section 3.4, equation (3.7), supplies the phase inclusion test. Read directly.
//! Gas species come first. Condensed activities are unity, their volumes negligible.
//! A negative condensed amount removes that phase; the most negative
//! inactive reduced chemical potential adds one phase. Degenerate coexistence
//! can give `Singular`. No phase-transition temperatures or species data are built in.

use crate::error::{check_positive, invalid};
use crate::thermo::{check_temperature, common_range};
use crate::{Equilibrium, Error, Float, Options, System, Thermo};

/// Workspace bound in values, `(elements + species + 2)^2 + elements + species + 2 + 4 species`.
///
/// # Usage
/// Counts are dimensionless. Reserve this many values before solving. Counts must
/// be small enough that the expression fits `usize`; the function returns no error.
///
/// # Examples
/// ```
/// use ricemath_combustion::equilibrium_condensed::equilibrium_condensed_work_len;
/// assert_eq!(equilibrium_condensed_work_len(2, 3), 68);
/// ```
///
/// # References
///
/// - Method: `docs/methods/equilibrium_condensed.md#equilibrium_condensed_work_len`.
/// - Status: complete.
///
/// # See also
/// [`equilibrium_condensed_tp()`] borrows this memory.
#[must_use]
pub fn equilibrium_condensed_work_len(elements: usize, species: usize) -> usize {
    let m = elements.saturating_add(species).saturating_add(2);
    m.saturating_mul(m)
        .saturating_add(m)
        .saturating_add(species.saturating_mul(4))
}

/// Equilibrate gas and pure condensed species at `t` (K) and positive `p_ratio`.
///
/// # Usage
/// The first `gas_species` columns of `system` are gases; the rest are pure solids
/// or liquids. `1 <= gas_species <= species`. Formula columns must contain atoms.
/// `n` has one mol amount per species; finite positive gas amounts and nonnegative
/// solid amounts give a gas warm start, otherwise a cold start is used.
/// Phase selection always starts with no condensed phases. `n_total` is
/// gas moles only. `work` needs [`equilibrium_condensed_work_len`] values.
/// `t` must lie in the common data range. Pressure uses the data reference pressure.
/// Use the plain call below first; then adjust `Options::tol` or `max_iter` if needed.
///
/// # Errors
/// Checks gas count, atom-bearing columns, common range, `t`, `p_ratio`, options,
/// `n` length and `work` length in order. Invalid inputs return `InvalidInput`,
/// temperature outside the range returns `OutOfRange`, disjoint ranges return
/// `NoSolution`. Thermo errors propagate. Dependent phases give `Singular`;
/// iteration exhaustion or nonfinite iterates give `NoConvergence`.
/// On iteration failure the output and work slices may be changed.
///
/// # Examples
/// ```
/// use ricemath_combustion::{Nasa7, System, Options};
/// use ricemath_combustion::equilibrium_condensed::{equilibrium_condensed_tp,
///     equilibrium_condensed_work_len};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap(); 2];
/// let sys = System::new(&sp, &[1.0, 1.0], &[1.0]).unwrap();
/// let mut n = [0.0; 2];
/// let mut w = vec![0.0; equilibrium_condensed_work_len(1, 2)];
/// let result = equilibrium_condensed_tp(&sys, 2, 1200.0, 1.0,
///     &Options::default(), &mut n, &mut w).unwrap();
/// assert!((result.n_total - 1.0).abs() < 1e-7);
/// ```
///
/// # References
///
/// - Gordon, S. (1994), section 2.3; section 3.4, equation (3.7); read: direct.
/// - Method: `docs/methods/equilibrium_condensed.md#equilibrium_condensed_tp`.
/// - Status: complete.
///
/// # See also
/// [`crate::equilibrium_ions::equilibrium_ions_tp`] includes a charge conservation row.
pub fn equilibrium_condensed_tp<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    gas_species: usize,
    t: T,
    p_ratio: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Equilibrium<T>, Error> {
    if gas_species == 0 || gas_species > system.species() {
        return Err(invalid("gas_species", "must be in 1..=species"));
    }
    for j in 0..system.species() {
        if !(0..system.elements()).any(|i| atom(system, i, j) > T::ZERO) {
            return Err(invalid("formula", "every species must contain an element"));
        }
    }
    solve(system, (gas_species, None), t, p_ratio, options, n, work)
}

pub(crate) fn atom<T: Float, S: Thermo<T>>(system: &System<'_, T, S>, i: usize, j: usize) -> T {
    system
        .formula()
        .get(i * system.species() + j)
        .copied()
        .unwrap_or(T::ZERO)
}

struct Problem<'a, 'b, T, S> {
    system: &'a System<'b, T, S>,
    gas: usize,
    charges: Option<&'a [T]>,
    g: &'a [T],
    lnp: T,
}

impl<T: Float, S: Thermo<T>> Problem<'_, '_, T, S> {
    fn constraints(&self) -> usize {
        self.system.elements() + usize::from(self.charges.is_some())
    }
    fn a(&self, i: usize, j: usize) -> T {
        if i < self.system.elements() {
            atom(self.system, i, j)
        } else {
            self.charges
                .and_then(|q| q.get(j))
                .copied()
                .unwrap_or(T::ZERO)
        }
    }
    fn target(&self, i: usize) -> T {
        self.system.b().get(i).copied().unwrap_or(T::ZERO)
    }
    fn mu(&self, j: usize, logs: &[T], total: T) -> T {
        self.g.get(j).copied().unwrap_or(T::ZERO) + logs.get(j).copied().unwrap_or(T::ZERO) - total
            + self.lnp
    }
    fn potential(&self, j: usize, rhs: &[T]) -> T {
        (0..self.constraints()).fold(T::ZERO, |v, i| {
            v + self.a(i, j) * rhs.get(i).copied().unwrap_or(T::ZERO)
        })
    }

    fn assemble(
        &self,
        n: &[T],
        logs: &[T],
        total: T,
        active: &[T],
        matrix: &mut [T],
        rhs: &mut [T],
    ) {
        let e = self.constraints();
        let m = e + 1 + n.len() - self.gas;
        matrix.fill(T::ZERO);
        rhs.fill(T::ZERO);
        for (k, row) in matrix.chunks_exact_mut(m).enumerate() {
            if k <= e {
                let mut residual = if k < e { self.target(k) } else { total.exp() };
                for (j, &nj) in n.iter().enumerate() {
                    let ak = if k < e {
                        self.a(k, j)
                    } else if j < self.gas {
                        T::ONE
                    } else {
                        T::ZERO
                    };
                    residual = residual - ak * nj;
                    if j < self.gas {
                        residual = residual + ak * nj * self.mu(j, logs, total);
                        for (i, cell) in row.iter_mut().take(e + 1).enumerate() {
                            let ai = if i < e { self.a(i, j) } else { T::ONE };
                            *cell = *cell + ak * nj * ai;
                        }
                    } else if active.get(j).copied() == Some(T::ONE) {
                        if let Some(cell) = row.get_mut(e + 1 + j - self.gas) {
                            *cell = ak;
                        }
                    }
                }
                if k == e {
                    if let Some(cell) = row.get_mut(e) {
                        *cell = *cell - total.exp();
                    }
                }
                if let Some(v) = rhs.get_mut(k) {
                    *v = residual;
                }
            } else {
                let j = self.gas + k - e - 1;
                if active.get(j).copied() == Some(T::ONE) {
                    for (i, cell) in row.iter_mut().take(e).enumerate() {
                        *cell = self.a(i, j);
                    }
                    if let Some(v) = rhs.get_mut(k) {
                        *v = self.g.get(j).copied().unwrap_or(T::ZERO);
                    }
                } else if let Some(cell) = row.get_mut(k) {
                    *cell = T::ONE;
                }
            }
        }
    }

    fn balanced(&self, n: &[T], tol: T) -> bool {
        (0..self.constraints()).all(|i| {
            let (sum, scale) = n
                .iter()
                .enumerate()
                .fold((T::ZERO, T::ZERO), |(v, s), (j, &nj)| {
                    let term = self.a(i, j) * nj;
                    (v + term, s + term.abs())
                });
            (sum - self.target(i)).abs() <= tol * (scale + self.target(i).abs())
        })
    }
}

pub(crate) fn solve<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    phases: (usize, Option<&[T]>),
    t: T,
    p: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Equilibrium<T>, Error> {
    let range = common_range(system.thermo()).ok_or(Error::NoSolution {
        reason: "species ranges do not overlap",
    })?;
    check_temperature("t", t, range)?;
    check_positive("p_ratio", p)?;
    options.validate()?;
    if n.len() != system.species() {
        return Err(invalid("n", "must have one value per species"));
    }
    if work.len() < equilibrium_condensed_work_len(system.elements(), system.species()) {
        return Err(invalid(
            "work",
            "shorter than equilibrium_condensed_work_len",
        ));
    }
    let (gas, charges) = phases;
    let e = system.elements() + usize::from(charges.is_some());
    let m = e + 1 + n.len() - gas;
    let (matrix, rest) = work.split_at_mut(m * m);
    let (rhs, rest) = rest.split_at_mut(m);
    let (g, rest) = rest.split_at_mut(n.len());
    let (logs, rest) = rest.split_at_mut(n.len());
    let (steps, active) = rest.split_at_mut(n.len());
    for (v, sp) in g.iter_mut().zip(system.thermo()) {
        *v = sp.g_rt(t)?;
        if !v.is_finite() {
            return Err(invalid("thermo", "chemical potentials must be finite"));
        }
    }
    let problem = Problem {
        system,
        gas,
        charges,
        g,
        lnp: p.ln(),
    };
    let warm = n
        .iter()
        .enumerate()
        .all(|(j, &v)| v.is_finite() && if j < gas { v > T::ZERO } else { v >= T::ZERO });
    let start = system.b().iter().copied().fold(T::ZERO, |s, v| s + v) / T::from_f64(2.0);
    let mut total = T::ZERO;
    active.fill(T::ZERO);
    for (j, (nj, log)) in n.iter_mut().zip(logs.iter_mut()).enumerate() {
        if j < gas {
            if !warm {
                *nj = start;
            }
            *log = nj.ln();
            total = total + *nj;
        } else {
            *nj = T::ZERO;
        }
    }
    total = total.ln();
    iterate(
        &problem,
        t,
        options,
        n,
        Buffers {
            matrix,
            rhs,
            logs,
            steps,
            active,
        },
        total,
    )
}

struct Buffers<'a, T> {
    matrix: &'a mut [T],
    rhs: &'a mut [T],
    logs: &'a mut [T],
    steps: &'a mut [T],
    active: &'a mut [T],
}

fn iterate<T: Float, S: Thermo<T>>(
    problem: &Problem<'_, '_, T, S>,
    t: T,
    options: &Options<T>,
    n: &mut [T],
    buffers: Buffers<'_, T>,
    mut total: T,
) -> Result<Equilibrium<T>, Error> {
    let gas = problem.gas;
    let e = problem.constraints();
    let m = e + 1 + n.len() - gas;
    let Buffers {
        matrix,
        rhs,
        logs,
        steps,
        active,
    } = buffers;
    for it in 1..=options.max_iter {
        problem.assemble(n, logs, total, active, matrix, rhs);
        crate::solve_dense(m, matrix, rhs)?;
        let dn = rhs.get(e).copied().unwrap_or(T::ZERO);
        let mut size = dn.abs();
        for (j, step) in steps.iter_mut().enumerate() {
            *step = if j < gas {
                -problem.mu(j, logs, total) + problem.potential(j, rhs) + dn
            } else {
                rhs.get(e + 1 + j - gas).copied().unwrap_or(T::ZERO)
            };
            if j < gas && step.abs() > size {
                size = step.abs();
            }
        }
        if !size.is_finite() {
            break;
        }
        let lam = if size > T::TWO { T::TWO / size } else { T::ONE };
        total = total + lam * dn;
        let mut solid_size = T::ZERO;
        let mut removed = false;
        for (j, ((nj, log), &step)) in n
            .iter_mut()
            .zip(logs.iter_mut())
            .zip(steps.iter())
            .enumerate()
        {
            if j < gas {
                *log = *log + lam * step;
                *nj = log.exp();
            } else {
                *nj = *nj + lam * step;
                if *nj < T::ZERO {
                    *nj = T::ZERO;
                    if let Some(flag) = active.get_mut(j) {
                        *flag = T::ZERO;
                    }
                    removed = true;
                }
                let relative = step.abs() / total.exp();
                if relative > solid_size {
                    solid_size = relative;
                }
            }
        }
        if !n.iter().all(|v| v.is_finite()) {
            break;
        }
        if removed {
            continue;
        }
        if size <= options.tol && solid_size <= options.tol && problem.balanced(n, options.tol) {
            if update_phases(problem, n, active, rhs, options.tol) {
                continue;
            }
            let gas_total = n.iter().take(gas).copied().fold(T::ZERO, |s, v| s + v);
            return Ok(Equilibrium::new(t, gas_total, it));
        }
    }
    Err(Error::NoConvergence {
        iterations: options.max_iter,
    })
}

fn update_phases<T: Float, S: Thermo<T>>(
    problem: &Problem<'_, '_, T, S>,
    n: &mut [T],
    active: &mut [T],
    rhs: &[T],
    tol: T,
) -> bool {
    let mut worst = -tol;
    let mut add = None;
    for (j, flag) in active.iter().enumerate().take(n.len()).skip(problem.gas) {
        if *flag == T::ZERO {
            let reduced = problem.g.get(j).copied().unwrap_or(T::ZERO) - problem.potential(j, rhs);
            if reduced < worst {
                worst = reduced;
                add = Some(j);
            }
        }
    }
    if let Some(j) = add {
        if let Some(v) = active.get_mut(j) {
            *v = T::ONE;
        }
        true
    } else {
        false
    }
}

#[rustfmt::skip]
#[path = "generated/equilibrium_condensed.rs"]
mod forms;
pub use forms::*;
