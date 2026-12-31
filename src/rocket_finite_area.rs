//! Equilibrium rocket performance with a constant-area combustor.
//!
//! NASA RP-1311 Part I, sections 6.1, 6.2 and 6.4 (read directly): zero injector
//! velocity, adiabatic complete combustion, equilibrium throughout, ideal gas,
//! and isentropic nozzle flow. Equations (6.1)-(6.5), (6.28) give continuity,
//! energy and `p_inj = p_c + rho_c u_c^2`. Equation (6.32) updates the fictitious
//! stagnation pressure. No empirical starting estimate or species data is used.
//! The subsonic chamber state satisfies `flux_c = flux_t / (Ac/At)`; the throat
//! maximizes flux. Existing infinite-area functions are called without changes.

use crate::error::{check_finite, check_positive, invalid};
use crate::rocket_frozen::max_flux;
use crate::{Error, Float, GAS_CONSTANT, Options, Rocket, System, Thermo};

/// Inputs to the equilibrium finite-area model. All values must be finite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FiniteAreaInput<T> {
    /// Reactant enthalpy divided by R, in mol K, for the system element totals.
    pub h_r: T,
    /// Injector-face pressure divided by the species reference pressure; positive.
    pub pinj_ratio: T,
    /// Injector-face pressure divided by exit pressure; greater than one.
    pub pinj_pe: T,
    /// Constant combustor area divided by throat area; at least one.
    pub ac_at: T,
}

/// A combustion station; its composition is in the corresponding caller slice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CombustorState<T> {
    /// Static temperature in K.
    pub t: T,
    /// Static pressure divided by the species reference pressure.
    pub p_ratio: T,
    /// Flow velocity in m/s; zero at the injector face.
    pub velocity: T,
    /// Total moles in the normalization of the system element totals.
    pub n_total: T,
}

/// Finite-area injector and combustor states, followed by nozzle performance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FiniteAreaRocket<T> {
    /// Equilibrium injector-face state at the specified pressure and enthalpy.
    pub injector: CombustorState<T>,
    /// Subsonic combustor-end state (sonic when Ac/At is one).
    pub combustor: CombustorState<T>,
    /// Fictitious stagnation pressure divided by species reference pressure.
    pub p_inf_ratio: T,
    /// Nozzle result. `t_chamber` is the fictitious stagnation temperature,
    /// `pt_pc` is throat/fictitious stagnation pressure, and `cstar` uses that
    /// pressure (NASA RP-1311 equation 6.11). `cf` is momentum-only as in the
    /// existing API. Temperatures are K; velocities and vacuum impulse are m/s.
    pub rocket: Rocket<T>,
}

/// Equilibrium finite-area combustor and nozzle with default [`Options`].
///
/// # Usage
/// Pass finite [`FiniteAreaInput`] values, kg/mol masses, and one mole slot per
/// species in each output slice. `work` needs [`crate::equilibrium_work_len`]
/// entries. Outputs hold injector, combustor-end and exit compositions respectively.
/// The exit must be below the throat pressure. Ac/At = 1 is supported.
///
/// # Errors
/// As [`rocket_finite_area_with_options`], using default equilibrium options.
///
/// # Examples
/// ```
/// use ricemath_combustion::{Nasa7, System};
/// use ricemath_combustion::rocket_finite_area::{FiniteAreaInput, rocket_finite_area};
/// let c = [3.5, 0., 0., 0., 0., 0., 0.];
/// let sp = [Nasa7::new(100.0_f64, 1000., 6000., c, c).unwrap()];
/// let sys = System::new(&sp, &[1.], &[1.]).unwrap();
/// let input = FiniteAreaInput { h_r: 10500., pinj_ratio: 10., pinj_pe: 10., ac_at: 2. };
/// let (mut inj, mut end, mut exit, mut work) = ([0.], [0.], [0.], [0.; 8]);
/// let r = rocket_finite_area(&sys, &[0.028], input,
///     &mut inj, &mut end, &mut exit, &mut work).unwrap();
/// assert!(r.combustor.p_ratio < r.injector.p_ratio);
/// ```
///
/// # References
///
/// - Gordon, S. (1994), sections 6.1, 6.2.1-6.2.8, 6.4; equations (6.1)-(6.5), (6.9), (6.11)-(6.14), (6.28), (6.32); read: direct.
/// - Method: `docs/methods/rocket_finite_area.md#rocket_finite_area`.
/// - Status: complete.
///
/// # See also
/// [`rocket_finite_area_with_options`], [`crate::rocket_shifting()`].
pub fn rocket_finite_area<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    molar_mass: &[T],
    input: FiniteAreaInput<T>,
    n_injector: &mut [T],
    n_combustor: &mut [T],
    n_exit: &mut [T],
    work: &mut [T],
) -> Result<FiniteAreaRocket<T>, Error> {
    rocket_finite_area_with_options(
        system,
        molar_mass,
        input,
        &Options::default(),
        n_injector,
        n_combustor,
        n_exit,
        work,
    )
}

/// Equilibrium finite-area combustor and nozzle with caller equilibrium options.
///
/// # Usage
/// Units, ranges and output slices are as in [`rocket_finite_area`]. Masses must
/// conserve mass under the system's reactions. `options.max_iter` also limits
/// the outer pressure iteration. The momentum residual tolerance is
/// `64 * EPSILON`; equilibrium solves use the supplied options. No allocation.
/// Outputs after an error are unspecified. All species must cover every state.
///
/// # Errors
/// Checks in order: `molar_mass` length and finite positive entries; finite `h_r`;
/// positive finite `pinj_ratio`; finite `pinj_pe > 1`; finite `ac_at >= 1`;
/// options; lengths of `n_injector`, `n_combustor`, `n_exit`; then `work` length.
/// Invalid inputs give [`Error::InvalidInput`] naming that argument. An exit at
/// or above the throat also gives `InvalidInput` for `pinj_pe`. Equilibrium,
/// species and temperature-range errors propagate. Nonfinite derived states or
/// inconsistent mass give [`Error::NoSolution`]; exhausted pressure iterations
/// give [`Error::NoConvergence`]. Only gas-phase equilibrium is supported.
///
/// # Examples
/// ```
/// use ricemath_combustion::{Nasa7, Options, System};
/// use ricemath_combustion::rocket_finite_area::{FiniteAreaInput, rocket_finite_area_with_options};
/// let c = [3.5, 0., 0., 0., 0., 0., 0.];
/// let sp = [Nasa7::new(100.0_f64, 1000., 6000., c, c).unwrap()];
/// let sys = System::new(&sp, &[1.], &[1.]).unwrap();
/// let input = FiniteAreaInput { h_r: 10500., pinj_ratio: 10., pinj_pe: 10., ac_at: 2. };
/// let (mut inj, mut end, mut exit, mut work) = ([0.], [0.], [0.], [0.; 8]);
/// let options = Options::default();
/// let r = rocket_finite_area_with_options(&sys, &[0.028], input, &options,
///     &mut inj, &mut end, &mut exit, &mut work).unwrap();
/// assert!(r.rocket.velocity_exit > r.combustor.velocity);
/// ```
///
/// # References
///
/// - Gordon, S. (1994), sections 6.1, 6.2.1-6.2.8, 6.4; equations (6.1)-(6.5), (6.9), (6.11)-(6.14), (6.28), (6.32); read: direct.
/// - Method: `docs/methods/rocket_finite_area.md#rocket_finite_area_with_options`.
/// - Status: complete.
///
/// # See also
/// [`rocket_finite_area`], [`crate::equilibrium_hp`], [`crate::equilibrium_sp`].
pub fn rocket_finite_area_with_options<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    molar_mass: &[T],
    input: FiniteAreaInput<T>,
    options: &Options<T>,
    n_injector: &mut [T],
    n_combustor: &mut [T],
    n_exit: &mut [T],
    work: &mut [T],
) -> Result<FiniteAreaRocket<T>, Error> {
    validate(system, molar_mass, input, options)?;
    validate_buffers(system, n_injector, n_combustor, n_exit, work)?;
    let inj = crate::equilibrium_hp(
        system,
        input.h_r,
        input.pinj_ratio,
        options,
        n_injector,
        work,
    )?;
    let injector = CombustorState {
        t: inj.t,
        p_ratio: input.pinj_ratio,
        velocity: T::ZERO,
        n_total: inj.n_total,
    };
    let mass = n_injector
        .iter()
        .zip(molar_mass)
        .fold(T::ZERO, |a, (&n, &m)| a + n * m);
    check_derived(mass)?;
    let mut pinf = input.pinj_ratio;
    for _ in 0..options.max_iter {
        let inf = crate::equilibrium_hp(system, input.h_r, pinf, options, n_exit, work)?;
        let flow = Flow {
            system,
            options,
            pinf,
            mass,
            tinf: inf.t,
            h0: crate::mixture_h_r(system.thermo(), n_exit, inf.t)?,
            entropy: crate::mixture_s_r(system.thermo(), n_exit, inf.t, pinf)?,
        };
        let pt = max_flux(|q| Ok(flux(flow.state(q, n_exit, work)?)))?;
        let throat = flow.state(pt, n_exit, work)?;
        let target = flux(throat) / input.ac_at;
        check_derived(target)?;
        let qc = if input.ac_at == T::ONE {
            pt
        } else {
            crate::solver::root(
                |q| Ok(flux(flow.state(q, n_exit, work)?) - target),
                pt,
                T::ONE,
            )?
        };
        n_combustor.copy_from_slice(n_exit);
        let mut combustor = flow.state(qc, n_combustor, work)?;
        // Continuity avoids cancellation of kinetic energy for very large Ac/At.
        combustor.velocity = target * combustor.n_total * combustor.t / combustor.p_ratio;
        let predicted = combustor.p_ratio
            + pinf * combustor.velocity / (input.ac_at * characteristic(&flow, throat));
        check_derived(predicted)?;
        if (predicted / input.pinj_ratio - T::ONE).abs() <= T::from_f64(64.0) * T::EPSILON {
            let exit = flow.state(
                T::ONE / input.pinj_pe * input.pinj_ratio / pinf,
                n_exit,
                work,
            )?;
            if exit.p_ratio >= throat.p_ratio {
                return Err(invalid(
                    "pinj_pe",
                    "the exit pressure must be below the throat",
                ));
            }
            check_mass(n_combustor, molar_mass, mass)?;
            check_mass(n_exit, molar_mass, mass)?;
            return Ok(FiniteAreaRocket {
                injector,
                combustor,
                p_inf_ratio: pinf,
                rocket: nozzle(&flow, throat, exit)?,
            });
        }
        pinf = pinf * (input.pinj_ratio / predicted);
        check_derived(pinf)?;
    }
    Err(Error::NoConvergence {
        iterations: options.max_iter,
    })
}

fn validate_buffers<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    ni: &[T],
    nc: &[T],
    ne: &[T],
    work: &[T],
) -> Result<(), Error> {
    for (name, len) in [
        ("n_injector", ni.len()),
        ("n_combustor", nc.len()),
        ("n_exit", ne.len()),
    ] {
        if len != system.species() {
            return Err(invalid(name, "must have one value for each species"));
        }
    }
    if work.len() < crate::equilibrium_work_len(system.elements(), system.species()) {
        return Err(invalid("work", "shorter than equilibrium_work_len"));
    }
    Ok(())
}

fn validate<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    masses: &[T],
    input: FiniteAreaInput<T>,
    options: &Options<T>,
) -> Result<(), Error> {
    if masses.len() != system.species() {
        return Err(invalid(
            "molar_mass",
            "must have one value for each species",
        ));
    }
    for &m in masses {
        check_positive("molar_mass", m)?;
    }
    check_finite("h_r", input.h_r)?;
    check_positive("pinj_ratio", input.pinj_ratio)?;
    if !(input.pinj_pe.is_finite() && input.pinj_pe > T::ONE) {
        return Err(invalid("pinj_pe", "must be finite and greater than one"));
    }
    if !(input.ac_at.is_finite() && input.ac_at >= T::ONE) {
        return Err(invalid("ac_at", "must be finite and at least one"));
    }
    options.validate()
}

struct Flow<'a, 'b, T, S> {
    system: &'a System<'b, T, S>,
    options: &'a Options<T>,
    pinf: T,
    mass: T,
    tinf: T,
    h0: T,
    entropy: T,
}
impl<T: Float, S: Thermo<T>> Flow<'_, '_, T, S> {
    fn state(&self, q: T, n: &mut [T], work: &mut [T]) -> Result<CombustorState<T>, Error> {
        check_derived(q)?;
        if q > T::ONE {
            return Err(invalid(
                "pinj_pe",
                "the exit pressure must be below the throat",
            ));
        }
        if q == T::ONE {
            let r =
                crate::equilibrium_tp(self.system, self.tinf, self.pinf, self.options, n, work)?;
            return Ok(CombustorState {
                t: self.tinf,
                p_ratio: self.pinf,
                velocity: T::ZERO,
                n_total: r.n_total,
            });
        }
        let r = crate::equilibrium_sp(
            self.system,
            self.entropy,
            self.pinf * q,
            self.options,
            n,
            work,
        )?;
        let h = crate::mixture_h_r(self.system.thermo(), n, r.t)?;
        let dh = self.h0 - h;
        // HP/SP inversions and equilibrium sums contribute rounding independently.
        // A near-stagnation negative difference within that budget represents zero.

        if !dh.is_finite() || dh < -T::from_f64(256.0) * T::EPSILON * (self.h0.abs() + h.abs()) {
            return Err(Error::NoSolution {
                reason: "negative or nonfinite kinetic energy",
            });
        }
        let velocity = if dh < T::ZERO {
            T::ZERO
        } else {
            (T::TWO * T::from_f64(GAS_CONSTANT) * dh / self.mass).sqrt()
        };
        if !velocity.is_finite() {
            return Err(Error::NoSolution {
                reason: "nonfinite flow velocity",
            });
        }
        Ok(CombustorState {
            t: r.t,
            p_ratio: self.pinf * q,
            velocity,
            n_total: r.n_total,
        })
    }
}
fn flux<T: Float>(s: CombustorState<T>) -> T {
    s.p_ratio * s.velocity / (s.n_total * s.t)
}
fn characteristic<T: Float, S>(f: &Flow<'_, '_, T, S>, t: CombustorState<T>) -> T {
    f.pinf * t.n_total * T::from_f64(GAS_CONSTANT) * t.t / (t.p_ratio * f.mass * t.velocity)
}
fn nozzle<T: Float, S>(
    f: &Flow<'_, '_, T, S>,
    t: CombustorState<T>,
    e: CombustorState<T>,
) -> Result<Rocket<T>, Error> {
    let cstar =
        f.pinf * t.n_total * T::from_f64(GAS_CONSTANT) * t.t / (t.p_ratio * f.mass * t.velocity);
    let values = [
        f.tinf,
        t.t,
        t.p_ratio / f.pinf,
        e.t,
        e.velocity,
        flux(t) / flux(e),
        cstar,
        e.velocity / cstar,
        e.velocity + e.n_total * T::from_f64(GAS_CONSTANT) * e.t / (f.mass * e.velocity),
    ];
    for value in values {
        check_derived(value)?;
    }
    Ok(Rocket::from_array(values))
}
fn check_derived<T: Float>(value: T) -> Result<(), Error> {
    if value.is_finite() && value > T::ZERO {
        Ok(())
    } else {
        Err(Error::NoSolution {
            reason: "nonfinite or nonpositive derived flow state",
        })
    }
}
fn check_mass<T: Float>(n: &[T], masses: &[T], expected: T) -> Result<(), Error> {
    let actual = n.iter().zip(masses).fold(T::ZERO, |a, (&n, &m)| a + n * m);
    if (actual / expected - T::ONE).abs() > T::from_f64(256.0) * T::EPSILON {
        return Err(Error::NoSolution {
            reason: "molar masses do not conserve reaction mass",
        });
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/rocket_finite_area.rs"]
mod forms;
pub use forms::*;
