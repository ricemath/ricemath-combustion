//! Element totals, the stoichiometric oxidizer-to-fuel ratio and the equivalence ratio by
//! element valences, and the enthalpy and equilibrium constant of a reaction.
//!
//! Implemented by row `REACTION-AND-STOICHIOMETRY`, with replay and property tests in
//! `tests/reaction.rs` and the public contract in `spec/reaction.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn element_totals<T: Float>(formula: &[T], n: &[T], b: &mut [T]) -> Result<(), Error>
//! pub fn stoichiometric_ratio<T: Float>(valence: &[T], fuel: &[T], oxidizer: &[T]) -> Result<T, Error>
//! pub fn equivalence_ratio<T: Float>(valence: &[T], fuel: &[T], oxidizer: &[T], ratio: T) -> Result<T, Error>
//! pub fn reaction_h_r<T: Float, S: Thermo<T>>(thermo: &[S], nu: &[T], t: T) -> Result<T, Error>
//! pub fn reaction_ln_kp<T: Float, S: Thermo<T>>(thermo: &[S], nu: &[T], t: T) -> Result<T, Error>
//! ```
//!
//! `element_totals`: `b[i] = sum_j formula[i * s + j] n[j]`, `s = n.len()`, the sum over `j`
//! in order. Checks, in this order (`Error::InvalidInput`): `"b"` when `b` is empty; `"n"`
//! when a value is not finite or less than 0, or `n.len() * b.len()` is not `formula.len()`;
//! `"formula"` when an entry is not finite. Fixture index `b:<element>`.
//!
//! `stoichiometric_ratio`: the element vectors `fuel` and `oxidizer` (moles of atoms of each
//! element per unit of fuel and of oxidizer, in one basis: mole or mass) and the valence of
//! each element (for example +1, -2, 0). `vf = sum valence_i fuel_i`,
//! `vo = sum valence_i oxidizer_i` (sums in order); the result is `-vf / vo`, the units of
//! oxidizer for one unit of fuel at the stoichiometric point. Checks: `"fuel"` and then
//! `"oxidizer"` when the length is not `valence.len()`; `"valence"`, `"fuel"`, `"oxidizer"`
//! when an entry is not finite; then `Error::NoSolution` when `vf <= 0` or `vo >= 0`.
//! `equivalence_ratio`: the same checks, then `"ratio"` (not finite or not greater than 0);
//! the result is `stoichiometric_ratio / ratio` (`ratio`: the units of oxidizer for one unit
//! of fuel of the mixture).
//!
//! `reaction_h_r`: `t * sum_j nu_j h_rt_j(t)` (K; `nu` negative for a reactant);
//! `reaction_ln_kp`: `-sum_j nu_j g_rt_j(t)`, the natural logarithm of the equilibrium
//! constant in pressures relative to the reference pressure. Checks: `"nu"` (a length other
//! than `thermo.len()`, an entry not finite), then each species function at `t` in order (it
//! gives `InvalidInput` / `OutOfRange` with the name `"t"`), also for `nu_j = 0`.
//! Fixture index `value`.

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::thermo::Thermo;

/// Writes `b_i = sum_j formula_ij n_j`, in moles of atoms when `n` is in moles.
/// The formula is stored by element rows, with one column per species.
///
/// # Errors
/// Rejects empty `b`, then nonfinite or negative `n` or incompatible dimensions,
/// then nonfinite formula entries, with those argument names.
///
/// # Example
/// ```
/// let mut b = [0.0];
/// ricemath_combustion::reaction::element_totals(&[2.0, 1.0], &[1.0, 3.0], &mut b)?;
/// assert_eq!(b, [5.0]);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
pub fn element_totals<T: Float>(formula: &[T], n: &[T], b: &mut [T]) -> Result<(), Error> {
    if b.is_empty() {
        return Err(invalid("b", "must not be empty"));
    }
    if n.iter().any(|&v| !v.is_finite() || v < T::ZERO)
        || n.len().checked_mul(b.len()) != Some(formula.len())
    {
        return Err(invalid("n", "invalid moles or formula dimensions"));
    }
    finite("formula", formula)?;
    b.fill(T::ZERO);
    if !n.is_empty() {
        for (out, row) in b.iter_mut().zip(formula.chunks_exact(n.len())) {
            for (&a, &moles) in row.iter().zip(n) {
                *out = *out + a * moles;
            }
        }
    }
    Ok(())
}

/// Returns `-sum(valence * fuel) / sum(valence * oxidizer)` in oxidizer units
/// per fuel unit. Element vectors use the same mole or mass basis; valences are signed.
///
/// # Errors
/// Checks fuel and oxidizer lengths, then finite valences, fuel and oxidizer entries.
/// Returns [`Error::NoSolution`] unless the fuel sum is positive and oxidizer sum negative.
///
/// # Example
/// ```
/// let r = ricemath_combustion::reaction::stoichiometric_ratio(
///     &[1.0, -2.0], &[2.0, 0.0], &[0.0, 2.0])?;
/// assert_eq!(r, 0.5);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
pub fn stoichiometric_ratio<T: Float>(
    valence: &[T],
    fuel: &[T],
    oxidizer: &[T],
) -> Result<T, Error> {
    if fuel.len() != valence.len() {
        return Err(invalid("fuel", "must have one value per element"));
    }
    if oxidizer.len() != valence.len() {
        return Err(invalid("oxidizer", "must have one value per element"));
    }
    finite("valence", valence)?;
    finite("fuel", fuel)?;
    finite("oxidizer", oxidizer)?;
    let (mut vf, mut vo) = (T::ZERO, T::ZERO);
    for ((&v, &f), &o) in valence.iter().zip(fuel).zip(oxidizer) {
        vf = vf + v * f;
        vo = vo + v * o;
    }
    if vf <= T::ZERO || vo >= T::ZERO {
        return Err(Error::NoSolution {
            reason: "fuel sum must be positive and oxidizer sum negative",
        });
    }
    Ok(-vf / vo)
}

/// Returns the dimensionless equivalence ratio `stoichiometric_ratio / ratio`.
/// `ratio` is oxidizer units per fuel unit, in the same basis as the element vectors.
///
/// # Errors
/// Applies all checks of [`stoichiometric_ratio`] first, then rejects a nonfinite
/// or nonpositive `ratio` with [`Error::InvalidInput`].
///
/// # Example
/// ```
/// let phi = ricemath_combustion::reaction::equivalence_ratio(
///     &[1.0, -2.0], &[2.0, 0.0], &[0.0, 2.0], 0.25)?;
/// assert_eq!(phi, 2.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
pub fn equivalence_ratio<T: Float>(
    valence: &[T],
    fuel: &[T],
    oxidizer: &[T],
    ratio: T,
) -> Result<T, Error> {
    let stoich = stoichiometric_ratio(valence, fuel, oxidizer)?;
    crate::error::check_positive("ratio", ratio)?;
    Ok(stoich / ratio)
}

/// Returns the reaction enthalpy divided by `R`: `t * sum_j nu_j h_rt_j(t)`
/// in K, with negative reactant and positive product coefficients and `t` in K.
///
/// # Errors
/// Rejects a `nu` length different from the species count or nonfinite coefficients.
/// Then propagates each species temperature error, including for zero coefficients.
///
/// # Example
/// ```
/// use ricemath_combustion::Nasa7;
/// let s = Nasa7::new(200.0, 1000.0, 6000.0, [1.0; 7], [1.0; 7])?;
/// let h = ricemath_combustion::reaction::reaction_h_r(&[s, s], &[-1.0, 1.0], 500.0)?;
/// assert_eq!(h, 0.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
pub fn reaction_h_r<T: Float, S: Thermo<T>>(thermo: &[S], nu: &[T], t: T) -> Result<T, Error> {
    check_nu(thermo.len(), nu)?;
    let mut sum = T::ZERO;
    for (s, &v) in thermo.iter().zip(nu) {
        sum = sum + v * s.h_rt(t)?;
    }
    Ok(t * sum)
}

/// Returns `ln Kp = -sum_j nu_j g_rt_j(t)`, dimensionless, at `t` in K.
/// Pressures are relative to the reference pressure; reactant coefficients are negative.
///
/// # Errors
/// Rejects a `nu` length different from the species count or nonfinite coefficients.
/// Then propagates each species temperature error, including for zero coefficients.
///
/// # Example
/// ```
/// use ricemath_combustion::Nasa7;
/// let s = Nasa7::new(200.0, 1000.0, 6000.0, [1.0; 7], [1.0; 7])?;
/// let ln_kp = ricemath_combustion::reaction::reaction_ln_kp(&[s, s], &[-1.0, 1.0], 500.0)?;
/// assert_eq!(ln_kp, 0.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
pub fn reaction_ln_kp<T: Float, S: Thermo<T>>(thermo: &[S], nu: &[T], t: T) -> Result<T, Error> {
    check_nu(thermo.len(), nu)?;
    let mut sum = T::ZERO;
    for (s, &v) in thermo.iter().zip(nu) {
        sum = sum + v * s.g_rt(t)?;
    }
    Ok(-sum)
}

/// Checks finite entries without changing their order.
fn finite<T: Float>(name: &'static str, values: &[T]) -> Result<(), Error> {
    if values.iter().any(|v| !v.is_finite()) {
        return Err(invalid(name, "each value must be finite"));
    }
    Ok(())
}

/// Checks reaction coefficient dimensions before their entries.
fn check_nu<T: Float>(species: usize, nu: &[T]) -> Result<(), Error> {
    if nu.len() != species {
        return Err(invalid("nu", "must have one value per species"));
    }
    finite("nu", nu)
}
