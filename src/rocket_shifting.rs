//! Rocket performance with shifting equilibrium: the chamber at equilibrium at a fixed
//! enthalpy and pressure, and the isentropic expansion with the composition at equilibrium
//! at each pressure.
//!
//! Validated by `tests/rocket_shifting.rs`.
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

use crate::equilibrium_hs::{equilibrium_hp, equilibrium_sp};
use crate::equilibrium_tp::equilibrium_work_len;
use crate::error::{Error, check_finite, check_positive, invalid};
use crate::rocket_frozen::max_flux;
use crate::{Float, GAS_CONSTANT, Options, Rocket, System, Thermo, mixture_h_r, mixture_s_r};

/// Ideal shifting-equilibrium expansion from an HP equilibrium chamber through a throat
/// that maximizes mass flux. Each expansion state is at the chamber entropy and chemical
/// equilibrium; its velocity is `sqrt(2 R (H_c - H) / m)`.
///
/// `h_r` is reactant enthalpy divided by `R` in mol K, `pc_ratio` is chamber pressure
/// divided by the species reference pressure, and `pc_pe` is chamber pressure divided by
/// exit pressure. Each `molar_mass` is in kg/mol. Result temperatures are in K and
/// velocities (including vacuum specific impulse) in m/s. On success `n` holds the exit
/// moles. All equilibrium calls warm start from the preceding composition.
///
/// # Usage
///
/// Use this when the composition can re-equilibrate during nozzle expansion.
/// Supply one mole slot per species in `n` and at least [`equilibrium_work_len`]
/// entries in `work`. Set `pc_pe` so that the exit pressure lies below the throat.
/// Use [`crate::rocket_frozen()`] when the composition stays fixed instead.
///
/// # Errors
///
/// Checks in order: `"molar_mass"` must match the species count and contain finite positive
/// values; `"h_r"` must be finite; `"pc_ratio"` must be finite and positive; `"pc_pe"`
/// must be finite and greater than one; `options.validate()`; `"n"` must match the species
/// count; `"work"` must contain at least [`equilibrium_work_len`] entries.
/// The exit must be below the throat pressure (`InvalidInput "pc_pe"`).
/// Equilibrium and mixture errors propagate, including [`Error::NoSolution`] when the
/// chamber or an expansion state cannot be found in the common species temperature range.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::{Nasa7, Options, System};
/// use ricemath_combustion::equilibrium_tp::equilibrium_work_len;
/// use ricemath_combustion::rocket_shifting::rocket_shifting;
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let system = System::new(&species, &[1.0], &[1.0]).unwrap();
/// let mut n = [0.0];
/// let mut work = vec![0.0; equilibrium_work_len(1, 1)];
/// let r = rocket_shifting(&system, &[0.028], 10500.0, 1.0, 10.0,
///     &Options::default(), &mut n, &mut work).unwrap();
/// assert!((r.t_chamber - 3000.0).abs() < 1e-8);
/// assert!(r.velocity_exit > 1700.0 && r.velocity_exit < 1800.0);
/// ```
///
/// # References
///
/// - Sutton, G. P. (not checked), missing; read: none.
/// - Gordon, S. (1994), section 6.3, page 27; section 6.2.1, equation (6.3), page 26; read: direct.
/// - Method: `docs/methods/rocket_shifting.md#rocket_shifting`.
/// - Status: complete.
///
/// # See also
///
/// [`equilibrium_hp`] supplies the chamber state; [`equilibrium_sp`] supplies expansion
/// states; [`crate::rocket_frozen()`] expands a fixed composition.
pub fn rocket_shifting<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    molar_mass: &[T],
    h_r: T,
    pc_ratio: T,
    pc_pe: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Rocket<T>, Error> {
    if molar_mass.len() != system.species() {
        return Err(invalid(
            "molar_mass",
            "must have one value for each species",
        ));
    }
    for &mass in molar_mass {
        check_positive("molar_mass", mass)?;
    }
    check_finite("h_r", h_r)?;
    check_positive("pc_ratio", pc_ratio)?;
    if !(pc_pe.is_finite() && pc_pe > T::ONE) {
        return Err(invalid("pc_pe", "must be finite and greater than 1"));
    }
    options.validate()?;
    if n.len() != system.species() {
        return Err(invalid("n", "must have one value for each species"));
    }
    if work.len() < equilibrium_work_len(system.elements(), system.species()) {
        return Err(invalid("work", "shorter than equilibrium_work_len"));
    }
    let chamber = equilibrium_hp(system, h_r, pc_ratio, options, n, work)?;
    let hc = mixture_h_r(system.thermo(), n, chamber.t)?;
    let sc = mixture_s_r(system.thermo(), n, chamber.t, pc_ratio)?;
    let mass = n
        .iter()
        .zip(molar_mass)
        .fold(T::ZERO, |a, (&nj, &mj)| a + nj * mj);
    let gas = T::from_f64(GAS_CONSTANT);
    let mut state = |p| -> Result<(T, T, T), Error> {
        let r = equilibrium_sp(system, sc, pc_ratio * p, options, n, work)?;
        let h = mixture_h_r(system.thermo(), n, r.t)?;
        let u = (T::TWO * gas * (hc - h) / mass).sqrt();
        Ok((r.t, u, r.n_total))
    };
    let pt = max_flux(|p| {
        let (t, u, total) = state(p)?;
        Ok(p / (total * t) * u)
    })?;
    let pe = T::ONE / pc_pe;
    if pe >= pt {
        return Err(invalid(
            "pc_pe",
            "the exit pressure must be below the throat",
        ));
    }
    let (tt, ut, nt) = state(pt)?;
    let (te, ue, ne) = state(pe)?;
    let cstar = nt * gas * tt / (pt * mass * ut);
    let area_ratio = (pt * ut / (nt * tt)) / (pe * ue / (ne * te));
    let cf = ue / cstar;
    let isp_vacuum = ue + ne * gas * te / (mass * ue);
    Ok(Rocket::from_array([
        chamber.t, tt, pt, te, ue, area_ratio, cstar, cf, isp_vacuum,
    ]))
}

#[rustfmt::skip]
#[path = "generated/rocket_shifting.rs"]
mod forms;
pub use forms::*;
