//! Equilibrium heat capacity, isentropic exponent and sound speed of a gas-phase mixture at
//! a fixed temperature and pressure, from the converged Newton matrix.
//!
//! Validated by `tests/equilibrium_derivatives.rs`.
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
/// # References
///
/// - Method: `docs/methods/equilibrium_derivatives.md#equilibrium_derivatives_work_len`.
/// - Status: complete.
///
/// # See also
/// - [`equilibrium_derivatives()`]: the solve that takes this workspace.
#[must_use]
pub fn equilibrium_derivatives_work_len(elements: usize, species: usize) -> usize {
    let e1 = elements.saturating_add(1);
    e1.saturating_mul(e1)
        .saturating_mul(2)
        .saturating_add(e1.saturating_mul(2))
        .saturating_add(species.saturating_mul(2))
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
/// # References
///
/// - Gordon, S. (1994), equations 2.49a to 2.49c, 2.50, 2.70 to 2.74; read: direct.
/// - Method: `docs/methods/equilibrium_derivatives.md#equilibrium_derivatives`.
/// - Status: complete.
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
        return Err(invalid(
            "work",
            "shorter than equilibrium_derivatives_work_len",
        ));
    }
    let eq = equilibrium_tp(system, t, p_ratio, options, n, work)?;
    let e = system.elements();
    let m = e + 1;
    let (matrix, rest) = work.split_at_mut(m * m);
    let (copy, rest) = rest.split_at_mut(m * m);
    let (rhs_t, rest) = rest.split_at_mut(m);
    let (rhs_p, _) = rest.split_at_mut(m);
    let total = n.iter().fold(T::ZERO, |a, &b| a + b);
    let mut cp_frozen = T::ZERO;
    for (sp, &nj) in system.thermo().iter().zip(n.iter()) {
        cp_frozen = cp_frozen + nj * sp.cp_r(eq.t)?;
    }
    let rows = matrix
        .chunks_exact_mut(m)
        .zip(rhs_t.iter_mut().zip(rhs_p.iter_mut()));
    for (k, (row, (rt, rp))) in rows.enumerate() {
        let (mut sum_a, mut sum_ah) = (T::ZERO, T::ZERO);
        for (i, cell) in row.iter_mut().enumerate() {
            let sum = n.iter().enumerate().fold(T::ZERO, |acc, (j, &nj)| {
                acc + coeff(system, k, j) * coeff(system, i, j) * nj
            });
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
    for (dst, src) in copy.iter_mut().zip(matrix.iter()) {
        *dst = *src;
    }
    crate::solve_dense(m, matrix, rhs_t)?;
    crate::solve_dense(m, copy, rhs_p)?;
    let dlnn_t = rhs_t.last().copied().unwrap_or(T::ZERO);
    let dlnn_p = rhs_p.last().copied().unwrap_or(T::ZERO);
    let mut reaction = T::ZERO;
    for (j, (&nj, sp)) in n.iter().zip(system.thermo()).enumerate() {
        let sum = (0..e).fold(T::ZERO, |acc, i| {
            acc + coeff(system, i, j) * rhs_t.get(i).copied().unwrap_or(T::ZERO)
        });
        let h = sp.h_rt(eq.t)?;
        reaction = reaction + nj * h * (dlnn_t + sum + h);
    }
    let heat_capacity = cp_frozen + reaction;
    let thermal_expansion = T::ONE + dlnn_t;
    let pressure_response = dlnn_p - T::ONE;
    let isochoric_capacity =
        heat_capacity + total * thermal_expansion * thermal_expansion / pressure_response;
    let gamma = heat_capacity / isochoric_capacity;
    Ok(EquilibriumDerivatives {
        equilibrium: eq,
        cp_r: heat_capacity,
        cv_r: isochoric_capacity,
        dlnv_dlnt: thermal_expansion,
        dlnv_dlnp: pressure_response,
        gamma,
        gamma_s: -gamma / pressure_response,
    })
}

/// Equilibrium sound speed in m/s: `sqrt(gamma_s N R t / m)`.
///
/// # Usage
/// As [`equilibrium_derivatives()`], with `molar_mass` in kg/mol, one finite positive value
/// per species. `t` in K. The speed is for the equilibrium composition at `t` and `p_ratio`.
///
/// # Errors
/// As [`equilibrium_derivatives()`]; [`Error::InvalidInput`] `"molar_mass"` for a wrong length
/// or a value not finite or not greater than 0 (checked first).
///
/// # Examples
/// ```
/// use ricemath_combustion::equilibrium_derivatives::equilibrium_sound_speed;
/// use ricemath_combustion::{Nasa7, Options, System};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let system = System::new(&sp, &[2.0], &[2.0]).unwrap();
/// let (mut n, mut work) = ([1.0], [0.0; 16]);
/// let a = equilibrium_sound_speed(&system, 1200.0, 1.0, &[0.028], &Options::default(), &mut n, &mut work).unwrap();
/// let expected = (1.4 * ricemath_combustion::GAS_CONSTANT * 1200.0 / 0.028).sqrt();
/// assert!((a - expected).abs() <= 1e-9 * expected);
/// ```
///
/// # References
///
/// - Gordon, S. (1994), equation 2.74; read: direct.
/// - Method: `docs/methods/equilibrium_derivatives.md#equilibrium_sound_speed`.
/// - Status: complete.
///
/// # See also
/// - [`crate::frozen_sound_speed`]: the same speed at fixed composition.
pub fn equilibrium_sound_speed<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    t: T,
    p_ratio: T,
    molar_mass: &[T],
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<T, Error> {
    if molar_mass.len() != system.species() {
        return Err(invalid(
            "molar_mass",
            "must have one value for each species",
        ));
    }
    for &mass in molar_mass {
        check_positive("molar_mass", mass)?;
    }
    let d = equilibrium_derivatives(system, t, p_ratio, options, n, work)?;
    let mass = n
        .iter()
        .zip(molar_mass)
        .fold(T::ZERO, |acc, (&nj, &mj)| acc + nj * mj);
    let gas = T::from_f64(crate::GAS_CONSTANT);
    Ok((d.gamma_s * d.equilibrium.n_total * gas * d.equilibrium.t / mass).sqrt())
}

/// Atoms of element `k` in species `j`; the closing row (`k == elements`) is 1.
fn coeff<T: Float, S: Thermo<T>>(system: &System<'_, T, S>, k: usize, j: usize) -> T {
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

#[rustfmt::skip]
#[path = "generated/equilibrium_derivatives.rs"]
mod forms;
pub use forms::*;
