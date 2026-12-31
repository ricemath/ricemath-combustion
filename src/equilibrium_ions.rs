//! Ideal-gas ions with an explicit electron and exact charge conservation.
//!
//! The extra signed constraint is NASA RP-1311 part 1, section 3.7,
//! equation (3.12), read directly. Charges here use the usual positive-cation
//! convention (the opposite of the report's electron-excess convention).
//! Coulomb corrections, dense plasmas and automatic species data are excluded.

use crate::equilibrium_condensed::{atom, solve};
use crate::error::invalid;
use crate::{Equilibrium, Error, Float, Options, System, Thermo};

/// Workspace bound in float values, identical to the condensed solver bound.
///
/// # Usage
/// Counts are dimensionless; use sizes that fit the `usize` expression in
/// [`crate::equilibrium_condensed::equilibrium_condensed_work_len`]. No errors are returned.
///
/// # Examples
/// ```
/// use ricemath_combustion::equilibrium_ions::equilibrium_ions_work_len;
/// assert_eq!(equilibrium_ions_work_len(1, 3), 54);
/// ```
///
/// # References
///
/// - Method: `docs/methods/equilibrium_ions.md#equilibrium_ions_work_len`.
/// - Status: complete.
///
/// # See also
/// [`equilibrium_ions_tp()`] uses this caller-owned workspace.
#[must_use]
pub fn equilibrium_ions_work_len(elements: usize, species: usize) -> usize {
    crate::equilibrium_condensed::equilibrium_condensed_work_len(elements, species)
}

/// Equilibrium of ideal-gas ions at `t` in K and positive reference-pressure ratio.
///
/// # Usage
/// `charges` contains one finite integer charge per species, in elementary-charge
/// units; at least one cation is required. `electron` is the index of the unique
/// atomless species, with charge -1. Its thermodynamic data are caller supplied.
/// All other species contain atoms. `System` supplies nonnegative atom counts and
/// mol element totals; charge total is zero. `n` receives mol amounts, `n_total`
/// includes electrons. `t` lies in the common data range. Finite positive `n`
/// supplies a warm start; other starts are reset. `work` uses the bound above.
/// Start with the plain call; then adjust `Options::tol` and `max_iter` as needed.
///
/// # Errors
/// Checks charge length, finiteness, integer values and presence of a cation,
/// electron index/charge/atomlessness, then other formula columns. Shared solver
/// checks common temperature range, `t`, `p_ratio`, options, `n` and `work` lengths.
/// Returns `InvalidInput`, `OutOfRange`, `NoSolution`, `Singular`, `NoConvergence`
/// or a propagated thermo error. Outputs may be changed on iteration failure.
///
/// # Examples
/// ```
/// use ricemath_combustion::{Nasa7, Options, System};
/// use ricemath_combustion::equilibrium_ions::{equilibrium_ions_tp, equilibrium_ions_work_len};
/// let c = [2.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap(); 3];
/// let sys = System::new(&sp, &[1.0, 1.0, 0.0], &[1.0]).unwrap();
/// let mut n = [0.0; 3];
/// let mut w = vec![0.0; equilibrium_ions_work_len(1, 3)];
/// equilibrium_ions_tp(&sys, &[0.0, 1.0, -1.0], 2, 1500.0, 1.0,
///     &Options::default(), &mut n, &mut w).unwrap();
/// assert!((n[1] - n[2]).abs() < 1e-7);
/// ```
///
/// # References
///
/// - Gordon, S. (1994), section 2.3; section 3.7, equation (3.12); read: direct.
/// - Method: `docs/methods/equilibrium_ions.md#equilibrium_ions_tp`.
/// - Status: complete.
///
/// # See also
/// [`crate::equilibrium_newton::equilibrium_newton_tp`] handles neutral gases.
pub fn equilibrium_ions_tp<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    charges: &[T],
    electron: usize,
    t: T,
    p_ratio: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Equilibrium<T>, Error> {
    if charges.len() != system.species()
        || !charges
            .iter()
            .all(|v| v.is_finite() && (libm::floor(v.to_f64()) - v.to_f64()).abs() <= 0.0)
        || !charges.iter().any(|v| *v > T::ZERO)
    {
        return Err(invalid(
            "charges",
            "one finite integer per species and at least one cation required",
        ));
    }
    if charges.get(electron).copied() != Some(-T::ONE)
        || (0..system.elements()).any(|i| atom(system, i, electron) != T::ZERO)
    {
        return Err(invalid(
            "electron",
            "must index an atomless species of charge -1",
        ));
    }
    for j in 0..system.species() {
        if j != electron && !(0..system.elements()).any(|i| atom(system, i, j) > T::ZERO) {
            return Err(invalid("formula", "only the electron may be atomless"));
        }
    }
    solve(
        system,
        (system.species(), Some(charges)),
        t,
        p_ratio,
        options,
        n,
        work,
    )
}

#[rustfmt::skip]
#[path = "generated/equilibrium_ions.rs"]
mod forms;
pub use forms::*;
