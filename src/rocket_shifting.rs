//! Rocket performance with shifting equilibrium: the chamber at equilibrium at a fixed
//! enthalpy and pressure, and the isentropic expansion with the composition at equilibrium
//! at each pressure.
//!
//! Status: planned. Row `ROCKET-SHIFTING-EQUILIBRIUM` writes this module and its test file
//! `tests/rocket_shifting.rs`, and sets `status: implemented` in `spec/rocket_shifting.yaml`.
//! Nothing else is in this file yet. The row needs `crate::equilibrium_hs` (row
//! `EQUILIBRIUM-HP-SP`) and `crate::rocket_frozen::max_flux` (row `ROCKET-FROZEN`).
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn rocket_shifting<T: Float, S: Thermo<T>>(system: &System<'_, T, S>, molar_mass: &[T], h_r: T, pc_ratio: T, pc_pe: T, options: &Options<T>, n: &mut [T], work: &mut [T]) -> Result<Rocket<T>, Error>
//! ```
//!
//! `h_r`: the enthalpy `H/R` of the reactants (mol K, in the moles of the element totals of
//! `system`); `pc_ratio`: the chamber pressure divided by the reference pressure;
//! `molar_mass` in kg/mol for each species; velocities in m/s; `R = crate::GAS_CONSTANT`.
//! Checks, in this order: `"molar_mass"` (a length other than the species, a value not finite
//! or not greater than 0), `"h_r"` (finite), `"pc_ratio"` (`check_positive`), `"pc_pe"`
//! (finite and greater than 1), `options.validate()`, `"n"`, `"work"` (as in
//! `equilibrium_tp`).
//!
//! The method (design point D16; pressures as `p = p / p_c`):
//!
//! ```text
//! chamber: equilibrium_hp(system, h_r, pc_ratio, ..) -> t_c, n_c
//!          H_c = mixture_h_r(n_c, t_c);  S_c = mixture_s_r(n_c, t_c, pc_ratio);  m = sum n_c,j M_j
//! state(p): equilibrium_sp(system, S_c, pc_ratio p, ..) -> T(p), n(p);  H(p) = mixture_h_r(n(p), T(p))
//!           u(p) = sqrt(2 R (H_c - H(p)) / m);  flux(p) = p / (N(p) T(p)) u(p),  N(p) = sum n(p)
//! throat: p_t = crate::rocket_frozen::max_flux(flux)
//! 1 / pc_pe >= p_t: Err(InvalidInput { name: "pc_pe", .. })
//! exit: p_e = 1 / pc_pe, state(p_e)
//! cstar = N_t R T_t / (p_t m u_t);  area_ratio = (p_t u_t / (N_t T_t)) / (p_e u_e / (N_e T_e))
//! cf = u_e / cstar;  isp_vacuum = u_e + N_e R T_e / (m u_e)
//! Rocket::from_array([t_c, T_t, p_t, T_e, u_e, area_ratio, cstar, cf, isp_vacuum])
//! ```
//!
//! Each equilibrium call starts from the moles of the call before (warm start). At the end
//! `n` holds the exit composition. Fixture rows: `rocket_shifting` (one row for each field of
//! `Rocket`; `t_throat` and `pt_pc` with the wider tolerance of the fixture header).
