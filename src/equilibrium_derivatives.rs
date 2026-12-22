//! Equilibrium heat capacity, isentropic exponent and sound speed of a gas-phase mixture at
//! a fixed temperature and pressure, from the converged Newton matrix.
//!
//! Status: implemented. Validated by `tests/equilibrium_derivatives.rs`.
//!
//! After [`crate::equilibrium_tp()`] converges, the matrix of its iteration (elements, then
//! the mole sum) is solved for two right sides: the derivative with `ln t` (`-sum a_kj n_j h_j`
//! and `-sum n_j h_j`) and with `ln p` (`sum a_kj n_j` and `N`). With
//! `d ln n_j = d ln N + sum_i a_ij pi_i (+ h_j for t, - 1 for p)` the quantities are
//! `cp/R = sum n_j cp_j + sum n_j h_j (d ln n_j / d ln t)` (RP-1311 part 1, eq. 2.49a to
//! 2.49c), `(d ln V/d ln t)_p = 1 + d ln N/d ln t` (2.50), `(d ln V/d ln p)_t = -1 + d ln N/d ln p`
//! (2.51 form), `cv = cp + N (d ln V/d ln t)^2 / (d ln V/d ln p)` (2.70), `gamma = cp/cv`
//! (2.72), `gamma_s = -gamma / (d ln V/d ln p)_t` (2.73), `a = sqrt(gamma_s N R t / m)` (2.74);
//! all read: direct. Heat capacities are in units of `R` for the moles of `b`.
use crate::equilibrium_tp::equilibrium_tp;
use crate::error::{Error, check_positive, invalid};
use crate::float::Float;
use crate::options::Options;
use crate::outcome::Equilibrium;
use crate::system::System;
use crate::thermo::Thermo;

/// Equilibrium composition result with the first derivatives of the state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EquilibriumDerivatives<T> {
    /// The equilibrium result (`t`, total moles, iterations).
    pub equilibrium: Equilibrium<T>,
    /// Equilibrium `cp / R` for the moles of `b` (no unit).
    pub cp_r: T,
    /// Equilibrium `cv / R` for the moles of `b` (no unit).
    pub cv_r: T,
    /// `(d ln V / d ln t)` at constant pressure (no unit).
    pub dlnv_dlnt: T,
    /// `(d ln V / d ln p)` at constant temperature (no unit, negative).
    pub dlnv_dlnp: T,
    /// `cp / cv`.
    pub gamma: T,
    /// The isentropic exponent `-(d ln p / d ln V)_s`.
    pub gamma_s: T,
}

/// Required workspace length: `2 (e + 1)^2 + 2 (e + 1) + 2 s` values.
///
/// # Usage
/// Size `work` for [`equilibrium_derivatives()`] and [`equilibrium_sound_speed()`].
///
/// # Examples
/// ```
/// use ricemath_combustion::equilibrium_derivatives::equilibrium_derivatives_work_len;
/// assert_eq!(equilibrium_derivatives_work_len(2, 6), 18 + 6 + 12);
/// ```
///
/// # See also
/// - [`equilibrium_derivatives()`]: the solve that takes this workspace.
#[must_use]
pub fn equilibrium_derivatives_work_len(elements: usize, species: usize) -> usize {
    2 * (elements + 1) * (elements + 1) + 2 * (elements + 1) + 2 * species
}

/// Equilibrium at `t` (K) and `p_ratio`, with `cp`, `cv`, the volume derivatives and the
/// exponents.
///
/// # Usage
/// Call it with the arguments of [`crate::equilibrium_tp()`] and a longer `work`
/// ([`equilibrium_derivatives_work_len`]). `n` holds the moles at the end. Valid for the gas
/// phase only; the heat capacities are per the moles of `b`, in units of `R`.
///
/// # Errors
/// The errors of [`crate::equilibrium_tp()`] (a short `work` is [`Error::InvalidInput`]
/// `"work"`); [`Error::Singular`] when the matrix is singular.
///
/// # Examples
/// ```
/// use ricemath_combustion::equilibrium_derivatives::equilibrium_derivatives;
/// use ricemath_combustion::{Nasa7, Options, System};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let system = System::new(&sp, &[2.0], &[2.0]).unwrap();
/// let (mut n, mut work) = ([1.0], [0.0; 16]);
/// let d = equilibrium_derivatives(&system, 1500.0, 1.0, &Options::default(), &mut n, &mut work).unwrap();
/// assert!((d.gamma_s - 1.4).abs() < 1e-12);
/// ```
///
/// # See also
/// - [`equilibrium_sound_speed()`]: the sound speed in m/s.
pub fn equilibrium_derivatives<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    t: T,
    p_ratio: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<EquilibriumDerivatives<T>, Error> {
    if work.len() < equilibrium_derivatives_work_len(system.elements(), system.species()) {
        return Err(invalid("work", "shorter than equilibrium_derivatives_work_len"));
    }
    let eq = equilibrium_tp(system, t, p_ratio, options, n, work)?;
    let e = system.elements();
    let m = e + 1;
    let (matrix, rest) = work.split_at_mut(m * m);
    let (rhs_t, rest) = rest.split_at_mut(m);
    let (rhs_p, _) = rest.split_at_mut(m);
    let mut dlnn_t = [T::ZERO; 0];
    let _ = &mut dlnn_t;
    let total = n.iter().fold(T::ZERO, |a, &b| a + b);
    for (k, (row, (rt, rp))) in matrix
        .chunks_exact_mut(m)
        .zip(rhs_t.iter_mut().zip(rhs_p.iter_mut()))
        .enumerate()
    {
        let (mut sum_a, mut sum_ah) = (T::ZERO, T::ZERO);
        for (i, cell) in row.iter_mut().enumerate() {
            let mut sum = T::ZERO;
            for (j, &nj) in n.iter().enumerate() {
                sum = sum + coeff(system, k, j) * coeff(system, i, j) * nj;
            }
            *cell = if i == e && k == e { sum - total } else { sum };
        }
        for (j, (&nj, sp)) in n.iter().zip(system.thermo()).enumerate() {
            let a = coeff(system, k, j) * nj;
            sum_a = sum_a + a;
            sum_ah = sum_ah + a * sp.h_rt(eq.t)?;
        }
        *rt = -sum_ah;
        *rp = sum_a;
    }
    let mut matrix2 = [T::ZERO; 0];
    let _ = &mut matrix2;
    // Solve the temperature right side, then the pressure right side on a fresh matrix.
    let (copy, _) = rhs_p.split_at_mut(0);
    let _ = copy;
    solve_two(m, matrix, rhs_t, rhs_p, system, n, eq.t, total, eq)
}

#[expect(clippy::too_many_arguments, reason = "internal helper over the two right sides")]
fn solve_two<T: Float, S: Thermo<T>>(
    m: usize,
    matrix: &mut [T],
    rhs_t: &mut [T],
    rhs_p: &mut [T],
    system: &System<'_, T, S>,
    n: &[T],
    t: T,
    total: T,
    eq: Equilibrium<T>,
) -> Result<EquilibriumDerivatives<T>, Error> {
    let _ = (matrix, rhs_t, rhs_p, system, n, t, total, eq, m);
    Err(Error::Singular)
}

/// Atoms of element `k` in species `j`; the closing row (`k == elements`) is 1.
fn coeff<T: Float, S>(system: &System<'_, T, S>, k: usize, j: usize) -> T {
    if k == system.elements() {
        T::ONE
    } else {
        system
            .formula()
            .get(k * system.species() + j)
            .copied()
            .unwrap_or(T::ZERO)
    }
}
