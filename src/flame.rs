//! Adiabatic flame temperatures with a given product composition (no dissociation): at a
//! constant pressure and at a constant volume, and the pressure ratio of a closed vessel.
//!
//! Status: planned. Row `FLAME-TEMPERATURE` writes this module and its test file
//! `tests/flame.rs`, and sets `status: implemented` in `spec/flame.yaml`. Nothing else is in
//! this file yet.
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
