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
///
/// # Usage
/// For a constant-volume energy balance; use [`crate::mixture_h_r`] at constant pressure.
/// `n`: one finite value >= 0 per species, positive finite sum. `t`: K, within every species range.
/// The result is `U/R` in mol K (for moles in mol): multiply by [`crate::GAS_CONSTANT`] for energy.
/// Common mistakes: `t` in degrees Celsius; moles in a different order from `thermo`.
///
/// # Errors
/// Those of [`crate::mixture_h_r`]: [`Error::InvalidInput`] for `"n"`, then for `"t"`;
/// [`Error::OutOfRange`] for `t` outside a species range.
///
/// # Examples
/// ```
/// use ricemath_combustion::{Nasa7, mixture_u_r};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// assert_eq!(mixture_u_r(&sp, &[2.0], 400.0).unwrap(), 2000.0);
/// ```
///
/// # See also
/// - [`crate::mixture_h_r`]: enthalpy `H/R` of the same mixture.
/// - [`flame_temperature_uv`]: the temperature from a `U` balance.
pub fn mixture_u_r<T: Float, S: Thermo<T>>(thermo: &[S], n: &[T], t: T) -> Result<T, Error> {
    let h = mixture_h_r(thermo, n, t)?;
    let total = n.iter().fold(T::ZERO, |sum, &v| sum + v);
    Ok(h - total * t)
}

/// Constant-pressure flame temperature in K, with given products:
/// `H_products(t) = H_reactants(t_reactants)`.
///
/// # Usage
/// For a constant-pressure flame with known products; use [`flame_temperature_uv`] for constant volume.
/// For dissociating products use [`crate::equilibrium_hp`]; this function keeps `products` fixed.
/// `reactants`, `products`: moles of the species in `thermo`, each finite and >= 0, positive sum.
/// `t_reactants`: K, within the common species range; the result is searched in that range.
/// Common mistakes: unbalanced elements (not checked); `t_reactants` in degrees Celsius.
///
/// # Errors
/// In order: [`Error::InvalidInput`] for `"reactants"`; [`Error::NoSolution`] for disjoint species
/// ranges; [`Error::InvalidInput`] or [`Error::OutOfRange`] for `"t_reactants"`;
/// [`Error::InvalidInput`] for `"products"`. Then [`Error::NoSolution`] if the enthalpy target is not
/// reached in the range, and [`Error::NoConvergence`] after 200 iterations.
///
/// # Examples
/// ```
/// use ricemath_combustion::{Nasa7, flame_temperature_hp};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let t = flame_temperature_hp(&sp, &[1.0], 400.0, &[1.0]).unwrap();
/// assert!((t - 400.0).abs() < 1e-9);
/// ```
///
/// # See also
/// - [`flame_temperature_uv`]: the same balance at constant volume.
/// - [`crate::equilibrium_hp`]: finds the product composition too.
/// - [`explosion_pressure_ratio`]: pressure rise in a closed vessel.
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
///
/// # Usage
/// For a constant-volume flame with known products; use [`flame_temperature_hp`] for constant pressure.
/// This function keeps `products` fixed: no dissociation is computed.
/// `reactants`, `products`: moles of the species in `thermo`, each finite and >= 0, positive sum.
/// `t_reactants`: K, within the common species range; the result is searched in that range.
/// Common mistakes: unbalanced elements (not checked); `t_reactants` in degrees Celsius.
///
/// # Errors
/// In order: [`Error::InvalidInput`] for `"reactants"`; [`Error::NoSolution`] for disjoint species
/// ranges; [`Error::InvalidInput`] or [`Error::OutOfRange`] for `"t_reactants"`;
/// [`Error::InvalidInput`] for `"products"`. Then [`Error::NoSolution`] if the internal energy target is not
/// reached in the range, and [`Error::NoConvergence`] after 200 iterations.
///
/// # Examples
/// ```
/// use ricemath_combustion::{Nasa7, flame_temperature_uv};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let t = flame_temperature_uv(&sp, &[1.0], 400.0, &[1.0]).unwrap();
/// assert!((t - 400.0).abs() < 1e-9);
/// ```
///
/// # See also
/// - [`flame_temperature_hp`]: the same balance at constant pressure.
/// - [`mixture_u_r`]: the internal energy that this function balances.
/// - [`explosion_pressure_ratio`]: pressure rise in a closed vessel.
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
///
/// # Usage
/// For the pressure rise at constant volume; get `t_products` from [`flame_temperature_uv`].
/// `reactants`, `products`: moles, equal lengths, each finite and >= 0, positive finite sum.
/// `t_reactants`, `t_products`: K, finite and > 0; no species data or range is used.
/// The result is `p2/p1`, not a pressure: multiply by the initial pressure.
/// Common mistakes: temperatures in degrees Celsius; a constant-pressure `t_products`.
///
/// # Errors
/// [`Error::InvalidInput`] for invalid `"reactants"`, `"t_reactants"`, `"products"` (also a length
/// other than that of `reactants`), or `"t_products"`, checked in that order.
///
/// # Examples
/// ```
/// use ricemath_combustion::explosion_pressure_ratio;
/// let ratio = explosion_pressure_ratio(&[2.0], 300.0_f64, &[1.0], 1800.0).unwrap();
/// assert_eq!(ratio, 3.0);
/// ```
///
/// # See also
/// - [`flame_temperature_uv`]: the constant-volume product temperature.
/// - [`flame_temperature_hp`]: the constant-pressure counterpart.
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

/// Constant-pressure flame temperature in K with heat loss:
/// `H_products(t)/R = H_reactants(t_reactants)/R - heat_loss_r`.
///
/// # Usage
/// `reactants`, `products`: moles in species order, finite and >= 0 with positive finite sums.
/// `t_reactants`: K in the common species range. `heat_loss_r`: finite heat removed divided
/// by `R`, in mol K; a negative value adds heat. Products stay fixed; balance elements externally.
/// The root is searched over the common species range, using the same method as
/// [`flame_temperature_hp`]. Zero loss gives its result bit for bit.
///
/// # Errors
/// Checks in order: `"reactants"`, common range, `"t_reactants"`, `"products"`, `"heat_loss_r"`.
/// Invalid moles or nonfinite loss give [`Error::InvalidInput`]; temperature outside the range
/// gives [`Error::OutOfRange`]. Disjoint ranges or an unreachable target give [`Error::NoSolution`];
/// the root solver may return [`Error::NoConvergence`] after 200 iterations.
///
/// # Examples
/// ```
/// use ricemath_combustion::{Nasa7, flame::flame_temperature_hp_loss};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let t = flame_temperature_hp_loss(&sp, &[1.0], 400.0, &[1.0], 350.0).unwrap();
/// assert!((t - 300.0).abs() < 1e-9);
/// ```
///
/// # See also
/// - [`preheat_temperature_hp`]: solve for the reactant temperature instead.
pub fn flame_temperature_hp_loss<T: Float, S: Thermo<T>>(
    thermo: &[S],
    reactants: &[T],
    t_reactants: T,
    products: &[T],
    heat_loss_r: T,
) -> Result<T, Error> {
    check_moles("reactants", thermo.len(), reactants)?;
    let (lo, hi) = common_range(thermo).ok_or(Error::NoSolution {
        reason: "the temperature ranges of the species do not overlap",
    })?;
    check_temperature("t_reactants", t_reactants, (lo, hi))?;
    check_moles("products", thermo.len(), products)?;
    crate::error::check_finite("heat_loss_r", heat_loss_r)?;
    let target = mixture_h_r(thermo, reactants, t_reactants)? - heat_loss_r;
    root(|t| Ok(mixture_h_r(thermo, products, t)? - target), lo, hi)
}

/// Reactant preheat temperature in K for a wanted constant-pressure flame temperature:
/// `H_reactants(t) = H_products(t_flame)`.
///
/// # Usage
/// `reactants`, `products`: moles in species order, finite and >= 0 with positive finite sums.
/// `t_flame`: K in every species range. Compositions stay fixed; balance elements externally.
/// The target is the product enthalpy, then the root solver searches the common range for the
/// reactant temperature. Use [`flame_temperature_hp`] to recover the wanted flame temperature.
///
/// # Errors
/// Checks in order: `"reactants"`, `"products"`, common range, `"t_flame"`.
/// Invalid moles or temperature give [`Error::InvalidInput`]; temperature outside the range gives
/// [`Error::OutOfRange`]. Disjoint ranges or an unreachable target give [`Error::NoSolution`];
/// the root solver may return [`Error::NoConvergence`] after 200 iterations.
///
/// # Examples
/// ```
/// use ricemath_combustion::{Nasa7, flame::preheat_temperature_hp};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let t = preheat_temperature_hp(&sp, &[1.0], &[1.0], 400.0).unwrap();
/// assert!((t - 400.0).abs() < 1e-9);
/// ```
///
/// # See also
/// - [`flame_temperature_hp_loss`]: include heat removal.
pub fn preheat_temperature_hp<T: Float, S: Thermo<T>>(
    thermo: &[S],
    reactants: &[T],
    products: &[T],
    t_flame: T,
) -> Result<T, Error> {
    check_moles("reactants", thermo.len(), reactants)?;
    check_moles("products", thermo.len(), products)?;
    let (lo, hi) = common_range(thermo).ok_or(Error::NoSolution {
        reason: "the temperature ranges of the species do not overlap",
    })?;
    check_temperature("t_flame", t_flame, (lo, hi))?;
    let target = mixture_h_r(thermo, products, t_flame)?;
    root(|t| Ok(mixture_h_r(thermo, reactants, t)? - target), lo, hi)
}
