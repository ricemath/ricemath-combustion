//! Adiabatic flame temperatures with a given product composition (no dissociation): at a
//! constant pressure and at a constant volume, and the pressure ratio of a closed vessel.
//!
//! Validated by `tests/flame.rs` and `spec/flame.yaml`.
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
//! `cj_detonation` (the specification is in `spec/cjdetonation.yaml` and the tests are in `tests/cjdetonation.rs`):
//! `pub fn cj_detonation<T: Float>(gamma: T, q_rt: T) -> Result<[T; 4], Error>` gives
//! `[M_cj, p2/p1, rho2/rho1, T2/T1]` of a Chapman-Jouguet detonation of a perfect gas with one
//! constant `gamma` and the heat release `q_rt = q / (R_specific T1)`. Checks: `"gamma"` finite
//! and > 1, `"q_rt"` finite and >= 0; a nonfinite result is `NoSolution`. Operation order:
//! `h = (gamma^2 - 1) q_rt / (2 gamma)`, `M = sqrt(1 + h) + sqrt(h)` (the root > 1 of the
//! quadratic `M^4 - 2 (1 + 2h) M^2 + 1 = 0` from the conservation laws with `M2 = 1`, written
//! without cancellation), `m2 = M M`, `p = (1 + gamma m2) / (gamma + 1)`,
//! `rho = (gamma + 1) m2 / (1 + gamma m2)`, `T = p (1 + gamma m2) / ((gamma + 1) m2)`.
//!
//! Fixture rows: `mixture_u_r`, `flame_temperature_hp`, `flame_temperature_uv` (index `t`)
//! and `explosion_pressure_ratio` (index `value`).

use crate::error::{Error, check_moles, check_positive, invalid};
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
/// # References
///
/// - Method: `docs/methods/flame.md#mixture_u_r`.
/// - Status: complete.
///
/// # See also
/// - [`crate::mixture_h_r`]: enthalpy `H/R` of the same mixture.
/// - [`flame_temperature_uv`]: the temperature from a `U` balance.
pub fn mixture_u_r<T: Float, S: Thermo<T>>(thermo: &[S], n: &[T], t: T) -> Result<T, Error> {
    let h = mixture_h_r(thermo, n, t)?;
    let total = n.iter().fold(T::ZERO, |sum, &v| sum + v);
    let u = h - total * t;
    crate::error::check_finite("result", u)?;
    Ok(u)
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
/// # References
///
/// - Method: `docs/methods/flame.md#flame_temperature_hp`.
/// - Status: complete.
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
/// # References
///
/// - Method: `docs/methods/flame.md#flame_temperature_uv`.
/// - Status: complete.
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
/// # References
///
/// - Method: `docs/methods/flame.md#explosion_pressure_ratio`.
/// - Status: complete.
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
    crate::error::finite_result(n_products * t_products / (n_reactants * t_reactants))
}

/// Constant-pressure flame temperature in K with heat loss:
/// `H_products(t)/R = H_reactants(t_reactants)/R - heat_loss_r`.
///
/// # Usage
/// `reactants`, `products`: moles in species order, finite and >= 0 with positive finite sums.
/// `t_reactants`: K in the common species range. `heat_loss_r`: finite heat removed divided
/// by `R`, in mol K; a negative value adds heat. Products stay fixed; balance elements externally.
/// Uses the common-range root solver; zero loss agrees with [`flame_temperature_hp`] bit for bit.
///
/// # Errors
/// Checks in order: `"reactants"`, common range, `"t_reactants"`, `"products"`, `"heat_loss_r"`.
/// Invalid inputs give [`Error::InvalidInput`], out-of-range temperature [`Error::OutOfRange`].
/// Disjoint ranges/unreachable targets: [`Error::NoSolution`]; 200 iterations: [`Error::NoConvergence`].
///
/// # Examples
/// ```
/// use ricemath_combustion::{Nasa7, flame::flame_temperature_hp_loss};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// assert!(flame_temperature_hp_loss(&sp, &[1.0], 400.0, &[1.0], 350.0).unwrap() < 400.0);
/// ```
///
/// # References
///
/// - Method: `docs/methods/flame.md#flame_temperature_hp_loss`.
/// - Status: complete.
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
/// Computes product enthalpy, then searches the common range for the reactant temperature.
///
/// # Errors
/// Checks in order: `"reactants"`, `"products"`, common range, `"t_flame"`.
/// Invalid inputs give [`Error::InvalidInput`], out-of-range temperature [`Error::OutOfRange`].
/// Disjoint ranges/unreachable targets: [`Error::NoSolution`]; 200 iterations: [`Error::NoConvergence`].
///
/// # Examples
/// ```
/// use ricemath_combustion::{Nasa7, flame::preheat_temperature_hp};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// assert!((preheat_temperature_hp(&sp, &[1.0], &[1.0], 400.0).unwrap() - 400.0).abs() < 1e-9);
/// ```
///
/// # References
///
/// - Method: `docs/methods/flame.md#preheat_temperature_hp`.
/// - Status: complete.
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

/// Chapman-Jouguet detonation of a perfect gas with one constant `gamma` and a heat release:
/// `[M_cj, p2/p1, rho2/rho1, T2/T1]`.
///
/// # Usage
/// For the closed-form detonation speed and jump ratios with the same `gamma` on both sides.
/// `gamma`: finite, > 1. `q_rt = q / (R_specific T1)`: heat release per unit mass over `R T1`,
/// finite, >= 0 (no unit). `q_rt = 0` gives `[1, 1, 1, 1]`. `M_cj` is the wave Mach number
/// relative to the unburned gas; the burned gas leaves at its sound speed.
/// Common mistakes: `q` in J/kmol with a specific `R`; `gamma` of the products used for `T1`.
///
/// # Errors
/// [`Error::InvalidInput`] for `"gamma"`, then `"q_rt"`; [`Error::NoSolution`] for a nonfinite result.
///
/// # Examples
/// ```
/// use ricemath_combustion::flame::cj_detonation;
/// assert_eq!(cj_detonation(1.4_f64, 0.0).unwrap(), [1.0, 1.0, 1.0, 1.0]);
/// ```
///
/// # References
///
/// - Method: `docs/methods/flame.md#cj_detonation`.
/// - Status: gap. no source read; derivation of the quadratic not written.
///
/// # See also
/// - [`explosion_pressure_ratio`]: the closed-vessel pressure rise.
pub fn cj_detonation<T: Float>(gamma: T, q_rt: T) -> Result<[T; 4], Error> {
    let one = T::ONE;
    let two = one + one;
    if !(gamma.is_finite() && gamma > one) {
        return Err(invalid("gamma", "must be finite and > 1"));
    }
    if !(q_rt.is_finite() && q_rt >= T::ZERO) {
        return Err(invalid("q_rt", "must be finite and >= 0"));
    }
    let h = (gamma * gamma - one) * q_rt / (two * gamma);
    let mach = (one + h).sqrt() + h.sqrt();
    let m2 = mach * mach;
    let d = one + gamma * m2;
    let p = d / (gamma + one);
    let rho = (gamma + one) * m2 / d;
    let t = p * d / ((gamma + one) * m2);
    let out = [mach, p, rho, t];
    if out.iter().all(|v| v.is_finite()) {
        Ok(out)
    } else {
        Err(Error::NoSolution {
            reason: "the detonation state is not finite",
        })
    }
}

pub use crate::uncertain::shocks::{cj_detonation_propagate, cj_detonation_u};

#[rustfmt::skip]
#[path = "generated/flame.rs"]
mod forms;
pub use forms::*;
