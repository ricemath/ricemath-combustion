//! Adiabatic flame temperatures with a given product composition (no dissociation): at a
//! constant pressure and at a constant volume, and the pressure ratio of a closed vessel.
//!
//! Status: implemented; validated by `tests/flame.rs` and `spec/flame.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn mixture_u_r<T: Float, S: Thermo<T>>(thermo: &[S], n: &[T], t: T) -> Result<T, Error>
//! pub fn flame_temperature_hp<T: Float, S: Thermo<T>>(thermo: &[S], reactants: &[T], t_reactants: T, products: &[T]) -> Result<T, Error>
//! pub fn flame_temperature_uv<T: Float, S: Thermo<T>>(thermo: &[S], reactants: &[T], t_reactants: T, products: &[T]) -> Result<T, Error>
//! pub fn explosion_pressure_ratio<T: Float>(reactants: &[T], t_reactants: T, products: &[T], t_products: T) -> Result<T, Error>
//! ```
//!
//! `mixture_u_r`: the internal energy `U/R = mixture_h_r(thermo, n, t) - (sum n_j) t` (mol K;
//! errors of `mixture_h_r`).
//!
//! `flame_temperature_hp`: the temperature at which the products have the enthalpy of the
//! reactants at `t_reactants`: `mixture_h_r(products, T) = mixture_h_r(reactants,
//! t_reactants)`. `flame_temperature_uv`: the same with `mixture_u_r` (a closed vessel).
//! The reactants and the products are moles of the same species list `thermo` (the caller
//! keeps the element balance). Checks, in this order: `"reactants"` (as
//! `crate::error::check_moles`), `"t_reactants"` (`check_temperature("t_reactants", ..)` on
//! the common range of the species, so a temperature outside it is `OutOfRange
//! { name: "t_reactants" }`), `"products"` (`check_moles`). The method (design point D13):
//! the target from the reactants, then `crate::solver::root` on `mixture_h_r(thermo,
//! products, t) - target` (or the `U` form) over the common range (`NoSolution` outside).
//!
//! `explosion_pressure_ratio`: `p2 / p1 = (sum products) t_products / ((sum reactants)
//! t_reactants)` for an ideal gas in a closed vessel. Checks: `"reactants"`
//! (`check_moles` with the length of `reactants`), `"t_reactants"` (`check_positive`),
//! `"products"`, `"t_products"`.
//!
//! Fixture rows: `mixture_u_r`, `flame_temperature_hp`, `flame_temperature_uv` (index `t`)
//! and `explosion_pressure_ratio` (index `value`).

use crate::error::{Error, check_moles, check_positive};
use crate::float::Float;
use crate::mixture_h_r;
use crate::solver::root;
use crate::thermo::{Thermo, check_temperature, common_range};

/// Internal energy divided by `R`: `U/R = H/R - (sum n_j) t`, in mol K.
/// The moles have one finite, nonnegative entry per species and a positive finite sum;
/// `t` is in K and must be within every species range.
///
/// # Errors
///
/// Errors of [`crate::mixture_h_r`]: invalid `"n"`, then invalid or out-of-range `"t"`.
///
/// # Example
///
/// ```
/// use ricemath_combustion::{Nasa7, flame::mixture_u_r};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// assert_eq!(mixture_u_r(&sp, &[2.0], 400.0).unwrap(), 2000.0);
/// ```
pub fn mixture_u_r<T: Float, S: Thermo<T>>(thermo: &[S], n: &[T], t: T) -> Result<T, Error> {
    let h = mixture_h_r(thermo, n, t)?;
    let total = n.iter().fold(T::ZERO, |sum, &v| sum + v);
    Ok(h - total * t)
}

/// Constant-pressure flame temperature in K, with given products:
/// `H_products(t) = H_reactants(t_reactants)`.
/// Both mole slices have one finite, nonnegative entry per species and a positive finite
/// sum. The caller keeps element balance. Temperatures stay in the common species range.
///
/// # Errors
///
/// Checks `"reactants"`, then `"t_reactants"` (finite, positive, within the common range),
/// then `"products"`. Invalid moles or temperatures give [`Error::InvalidInput`]; a
/// temperature outside the range gives [`Error::OutOfRange`]. Disjoint ranges or an
/// unbracketed target give [`Error::NoSolution`]; iteration exhaustion gives
/// [`Error::NoConvergence`]. Species evaluation errors propagate.
///
/// # Example
///
/// ```
/// use ricemath_combustion::{Nasa7, flame::flame_temperature_hp};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let t = flame_temperature_hp(&sp, &[1.0], 400.0, &[1.0]).unwrap();
/// assert!((t - 400.0).abs() < 1e-9);
/// ```
pub fn flame_temperature_hp<T: Float, S: Thermo<T>>(
    thermo: &[S],
    reactants: &[T],
    t_reactants: T,
    products: &[T],
) -> Result<T, Error> {
    check_moles("reactants", thermo.len(), reactants)?;
    let (lo, hi) = common_range(thermo).ok_or(Error::NoSolution {
        reason: "the temperature ranges of the species do not overlap",
    })?;
    check_temperature("t_reactants", t_reactants, (lo, hi))?;
    check_moles("products", thermo.len(), products)?;
    let target = mixture_h_r(thermo, reactants, t_reactants)?;
    root(|t| Ok(mixture_h_r(thermo, products, t)? - target), lo, hi)
}

/// Constant-volume flame temperature in K, with given products:
/// `U_products(t) = U_reactants(t_reactants)`, with `U/R = H/R - (sum n_j) t`.
/// Both mole slices follow the input rules of [`flame_temperature_hp`], including caller
/// element balance and temperatures within the common species range.
///
/// # Errors
///
/// As [`flame_temperature_hp`], in the same input order, using internal energy for the
/// target and bracket instead of enthalpy.
///
/// # Example
///
/// ```
/// use ricemath_combustion::{Nasa7, flame::flame_temperature_uv};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let t = flame_temperature_uv(&sp, &[1.0], 400.0, &[1.0]).unwrap();
/// assert!((t - 400.0).abs() < 1e-9);
/// ```
pub fn flame_temperature_uv<T: Float, S: Thermo<T>>(
    thermo: &[S],
    reactants: &[T],
    t_reactants: T,
    products: &[T],
) -> Result<T, Error> {
    check_moles("reactants", thermo.len(), reactants)?;
    let (lo, hi) = common_range(thermo).ok_or(Error::NoSolution {
        reason: "the temperature ranges of the species do not overlap",
    })?;
    check_temperature("t_reactants", t_reactants, (lo, hi))?;
    check_moles("products", thermo.len(), products)?;
    let target = mixture_u_r(thermo, reactants, t_reactants)?;
    root(|t| Ok(mixture_u_r(thermo, products, t)? - target), lo, hi)
}

/// Dimensionless pressure ratio in a closed ideal-gas vessel:
/// `p2/p1 = (sum products) t_products / ((sum reactants) t_reactants)`.
/// Mole slices describe the same species list, with finite nonnegative entries and a
/// positive finite sum. Temperatures are finite and positive, in K.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid `"reactants"`, `"t_reactants"`, `"products"`, or
/// `"t_products"`, checked in that order.
///
/// # Example
///
/// ```
/// use ricemath_combustion::flame::explosion_pressure_ratio;
/// assert_eq!(explosion_pressure_ratio(&[2.0], 300.0_f64, &[1.0], 1800.0).unwrap(), 3.0);
/// ```
pub fn explosion_pressure_ratio<T: Float>(
    reactants: &[T],
    t_reactants: T,
    products: &[T],
    t_products: T,
) -> Result<T, Error> {
    let n_reactants = check_moles("reactants", reactants.len(), reactants)?;
    check_positive("t_reactants", t_reactants)?;
    let n_products = check_moles("products", reactants.len(), products)?;
    check_positive("t_products", t_products)?;
    Ok(n_products * t_products / (n_reactants * t_reactants))
}
