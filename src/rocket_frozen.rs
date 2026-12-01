//! Rocket performance with a frozen composition (variable heat capacity): the frozen ratio of
//! heat capacities, the frozen speed of sound, and the ideal expansion from a chamber through
//! the throat to an exit pressure.
//!
//! Status: planned. Row `ROCKET-FROZEN` writes this module and its test file
//! `tests/rocket_frozen.rs`, and sets `status: implemented` in `spec/rocket_frozen.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn frozen_gamma<T: Float, S: Thermo<T>>(thermo: &[S], n: &[T], t: T) -> Result<T, Error>
//! pub fn frozen_sound_speed<T: Float, S: Thermo<T>>(thermo: &[S], n: &[T], molar_mass: &[T], t: T) -> Result<T, Error>
//! pub fn rocket_frozen<T: Float, S: Thermo<T>>(thermo: &[S], n: &[T], molar_mass: &[T], t_c: T, pc_pe: T) -> Result<Rocket<T>, Error>
//! pub(crate) fn max_flux<T: Float, F: FnMut(T) -> Result<T, Error>>(flux: F) -> Result<T, Error>
//! ```
//!
//! Units: `molar_mass` in kg/mol (one value for each species), temperatures in K, velocities
//! in m/s; `R = crate::GAS_CONSTANT`. `N = sum n_j`, `m = sum n_j M_j`.
//! `frozen_gamma = Cp / (Cp - N)` with `Cp = crate::mixture_cp_r(thermo, n, t)`;
//! `frozen_sound_speed = sqrt(frozen_gamma N R t / m)`. Checks: the errors of
//! `mixture_cp_r` (`"n"`, `"t"`), then `"molar_mass"` (a length other than the species, a
//! value not finite or not greater than 0).
//!
//! `rocket_frozen` checks, in this order: `"n"` (`check_moles`), `"molar_mass"`, `"t_c"`
//! (`check_temperature("t_c", ..)` on the common range: outside is `OutOfRange { name: "t_c"
//! }`), `"pc_pe"` (finite and greater than 1). The method (design point D15; pressures as
//! `p = p / p_c`):
//!
//! ```text
//! H_c = mixture_h_r(n, t_c);  S_c = mixture_s_r(n, t_c, 1)
//! state(p): T(p) = temperature_from_entropy(n, S_c, p);  H(p) = mixture_h_r(n, T(p))
//!           u(p) = sqrt(2 R (H_c - H(p)) / m);  flux(p) = p / (N T(p)) u(p)
//! throat: p_t = max_flux(flux)   (the maximum of the mass flux; for a frozen flow it is the sonic point)
//! 1 / pc_pe >= p_t: Err(InvalidInput { name: "pc_pe", .. })  (the exit must be below the throat)
//! exit: p_e = 1 / pc_pe, state(p_e)
//! cstar = N R T_t / (p_t m u_t);  area_ratio = (p_t u_t / T_t) / (p_e u_e / T_e)
//! cf = u_e / cstar;  isp_vacuum = u_e + N R T_e / (m u_e)
//! Rocket::from_array([t_c, T_t, p_t, T_e, u_e, area_ratio, cstar, cf, isp_vacuum])
//! ```
//!
//! `max_flux`: golden-section search for the maximum of `flux` on `[0.25, 0.95]`:
//! `g = 0.381_966_011_250_105_1`, `x1 = lo + g (hi - lo)`, `x2 = hi - g (hi - lo)`; keep the
//! part with the larger value (`f1 >= f2`: `hi = x2`, else `lo = x1`); stop when
//! `hi - lo <= sqrt(eps) hi`; return `(lo + hi) / 2`. An error of `flux` passes through. The
//! row `ROCKET-SHIFTING-EQUILIBRIUM` calls it too.
//!
//! Fixture rows: `frozen_gamma`, `frozen_sound_speed` (index `value`) and `rocket_frozen`
//! (one row for each field of `Rocket`; the throat fields `t_throat` and `pt_pc` have the
//! wider tolerance of the fixture header, because the maximum of the flux is flat).
