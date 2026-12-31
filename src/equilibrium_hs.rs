//! Chemical equilibrium at a fixed enthalpy and pressure (the adiabatic flame temperature
//! with dissociation) and at a fixed entropy and pressure (an isentropic state).
//!
//! Validated by `tests/equilibrium_hs.rs`.
//!
//! Functions (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn equilibrium_hp<T: Float, S: Thermo<T>>(system: &System<'_, T, S>, h_r: T, p_ratio: T, options: &Options<T>, n: &mut [T], work: &mut [T]) -> Result<Equilibrium<T>, Error>
//! pub fn equilibrium_sp<T: Float, S: Thermo<T>>(system: &System<'_, T, S>, s_r: T, p_ratio: T, options: &Options<T>, n: &mut [T], work: &mut [T]) -> Result<Equilibrium<T>, Error>
//! ```
//!
//! `h_r` is the enthalpy `H/R` of the mixture (mol K, in the moles of `b`), for example the
//! enthalpy of the reactants from `crate::mixture_h_r`; `s_r` is `S/R` (mol) with the mixing
//! term of `crate::mixture_s_r`.
//!
//! Checks, in this order: `"h_r"` / `"s_r"` (`crate::error::check_finite`), `"p_ratio"`
//! (`check_positive`), `options.validate()`, `"n"` (`n.len()` is not the number of
//! species), `"work"` (`work.len()` less than `crate::equilibrium_tp::equilibrium_work_len`).
//!
//! The method (design point D12): the common temperature range of the species
//! (`crate::thermo::common_range`, `None` gives `NoSolution`) is the search range. The
//! function of `t` is `F(t) = mixture_h_r(thermo, n, t) - h_r` (or `mixture_s_r(thermo, n,
//! t, p_ratio) - s_r`) where `n` is first set by `equilibrium_tp(system, t, p_ratio,
//! internal_options, n, work)`; each call starts from the last converged `n` (warm start).
//! Internal options use `max(options.tol, 64 * EPSILON)` and twice the iteration limit
//! (saturating on overflow). Retry numerical failures once from zero moles (cold start).
//! Start at the midpoint; a failure there propagates. Walk toward the end selected by
//! the sign of F, halving the remaining distance, with the endpoint last. On a numerical
//! failure, refine between the last good point and the failing point for at most 30
//! halvings, or until their separation is below 1e-3 of the good temperature. Restore
//! the last good state after a failed evaluation by recovering positive moles from the
//! workspace logarithms and solving again at the last good temperature.
//! If the cold retry gives `NoConvergence`, restore the last good moles and retry once
//! with `max(options.tol, 64 * sqrt(EPSILON))` and twice the caller iteration limit.
//! This retry also applies in the root search and after the final caller-options solve.
//! A sign change gives the good pair to `crate::solver::root`; no sign change at the
//! refined edge or endpoint gives `NoSolution`. Other errors propagate unchanged.
//! After the root, call `equilibrium_tp` once more with the caller's options, so that
//! `n` belongs to the returned `t`. `iterations` is the sum of the iterations of all
//! `equilibrium_tp` calls.
//!
//! Fixture rows: `equilibrium_hp` and `equilibrium_sp` (index `t`, `n:<species>` and
//! `n_total`; error rows with `NoSolution` and `InvalidInput`).

use crate::equilibrium_tp::{equilibrium_tp, equilibrium_work_len};
use crate::error::{Error, check_finite, check_positive, invalid};
use crate::float::Float;
use crate::options::Options;
use crate::outcome::Equilibrium;
use crate::system::System;
use crate::thermo::{Thermo, common_range};
use crate::{mixture_h_r, mixture_s_r};

/// Which state function the root search matches.
#[derive(Clone, Copy)]
enum Target {
    /// `H/R` equals the value.
    Enthalpy,
    /// `S/R` equals the value.
    Entropy,
}

/// Brackets from the inside, refining an edge where equilibrium cannot be solved.
fn temperature_root<T: Float>(
    mut f: impl FnMut(T) -> Result<T, Error>,
    lo: T,
    hi: T,
) -> Result<T, Error> {
    let mut good = (lo + hi) * T::HALF;
    let mut fg = f(good)?;
    let end = if fg > T::ZERO { lo } else { hi };
    let relative = T::from_f64(1e-3);
    loop {
        if fg == T::ZERO {
            return Ok(good);
        }
        let mut trial = if (end - good).abs() <= relative * good.abs() {
            end
        } else {
            good + (end - good) * T::HALF
        };
        let refining = match f(trial) {
            Ok(ft) => {
                if ft == T::ZERO || (ft > T::ZERO) != (fg > T::ZERO) {
                    return crate::solver::root(f, trial, good);
                }
                good = trial;
                fg = ft;
                false
            }
            Err(Error::NoConvergence { .. } | Error::Singular) => true,
            Err(e) => return Err(e),
        };
        if refining {
            let mut bad = trial;
            for _ in 0..30 {
                if (bad - good).abs() < relative * good.abs() {
                    break;
                }
                trial = good + (bad - good) * T::HALF;
                match f(trial) {
                    Ok(ft) => {
                        if ft == T::ZERO || (ft > T::ZERO) != (fg > T::ZERO) {
                            return crate::solver::root(f, trial, good);
                        }
                        good = trial;
                        fg = ft;
                    }
                    Err(Error::NoConvergence { .. } | Error::Singular) => bad = trial,
                    Err(e) => return Err(e),
                }
            }
        }
        if refining || good == end {
            return Err(Error::NoSolution {
                reason: "the target is outside the solvable temperature range",
            });
        }
    }
}

/// Recovers positive moles from TP's logarithms after a failed iteration.
fn recover_moles<T: Float>(elements: usize, n: &mut [T], work: &[T]) {
    let offset = (elements + 1) * (elements + 2);
    for (nj, ln_nj) in n.iter_mut().zip(work.iter().skip(offset)) {
        *nj = ln_nj.exp();
    }
}

/// Solves a point, with cold restart and a relaxed retry from the last good state.
fn equilibrate<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    t: T,
    p_ratio: T,
    options: (&Options<T>, &Options<T>),
    previous: Option<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Equilibrium<T>, Error> {
    let (primary, relaxed) = options;
    let mut result = equilibrium_tp(system, t, p_ratio, primary, n, work);
    if matches!(result, Err(Error::NoConvergence { .. } | Error::Singular)) {
        n.fill(T::ZERO);
        result = equilibrium_tp(system, t, p_ratio, primary, n, work);
    }
    if let Some(previous) = previous {
        if matches!(result, Err(Error::NoConvergence { .. })) {
            recover_moles(system.elements(), n, work);
            let restored = equilibrium_tp(system, previous, p_ratio, relaxed, n, work)?;
            result = equilibrium_tp(system, t, p_ratio, relaxed, n, work);
            if let Ok(r) = &mut result {
                r.iterations = r.iterations.saturating_add(restored.iterations);
            }
        }
        if matches!(result, Err(Error::NoConvergence { .. } | Error::Singular)) {
            recover_moles(system.elements(), n, work);
            equilibrium_tp(system, previous, p_ratio, relaxed, n, work)?;
        }
    }
    result
}

/// Checks, then the root in `t` of the state function minus the target.
fn solve<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    target: Target,
    value: T,
    p_ratio: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Equilibrium<T>, Error> {
    let name = match target {
        Target::Enthalpy => "h_r",
        Target::Entropy => "s_r",
    };
    check_finite(name, value)?;
    check_positive("p_ratio", p_ratio)?;
    options.validate()?;
    if n.len() != system.species() {
        return Err(invalid("n", "must have one value for each species"));
    }
    if work.len() < equilibrium_work_len(system.elements(), system.species()) {
        return Err(invalid("work", "shorter than equilibrium_work_len"));
    }
    let (lo, hi) = common_range(system.thermo()).ok_or(Error::NoSolution {
        reason: "the temperature ranges of the species do not overlap",
    })?;
    let mut iterations = 0_u32;
    let internal_options = Options {
        tol: if options.tol > T::from_f64(64.0) * T::EPSILON {
            options.tol
        } else {
            T::from_f64(64.0) * T::EPSILON
        },
        max_iter: options.max_iter.saturating_mul(2),
    };
    let relaxed = Options {
        tol: if options.tol > T::from_f64(64.0) * T::EPSILON.sqrt() {
            options.tol
        } else {
            T::from_f64(64.0) * T::EPSILON.sqrt()
        },
        max_iter: options.max_iter.saturating_mul(2),
    };
    let mut last_good = None;
    let t = temperature_root(
        |t| {
            let r = equilibrate(
                system,
                t,
                p_ratio,
                (&internal_options, &relaxed),
                last_good,
                n,
                work,
            )?;
            iterations = iterations.saturating_add(r.iterations);
            last_good = Some(t);
            let f = match target {
                Target::Enthalpy => mixture_h_r(system.thermo(), n, t)?,
                Target::Entropy => mixture_s_r(system.thermo(), n, t, p_ratio)?,
            };
            Ok(f - value)
        },
        lo,
        hi,
    )?;
    let last = equilibrate(system, t, p_ratio, (options, &relaxed), last_good, n, work)?;
    Ok(Equilibrium::new(
        t,
        last.n_total,
        iterations.saturating_add(last.iterations),
    ))
}

/// Equilibrium at the enthalpy `h_r` (`H/R`, mol K, in the moles of `b`) and the pressure
/// ratio `p_ratio`: the root in `t` of `H(n_eq(t), t) - h_r` over the common temperature
/// range, with `n_eq` from `equilibrium_tp` and a warm start. `n` holds the moles at the
/// returned temperature; `work` is as for `equilibrium_tp`.
///
/// # Usage
///
/// Use this to find temperature and composition at fixed enthalpy and pressure.
/// Supply one mole slot per species in `n` and at least
/// [`crate::equilibrium_work_len`] entries in `work`; positive initial moles give a warm start.
/// The target enthalpy uses the element totals of `system`, rather than a per-mole basis.
///
/// Input rules: `h_r` finite, `p_ratio` finite and greater than 0, valid `options`.
///
/// # Errors
/// [`Error::InvalidInput`] for `"h_r"`, `"p_ratio"`, the options, `"n"` or `"work"`;
/// [`Error::NoSolution`] when `h_r` is outside the range; errors of `equilibrium_tp`.
///
/// # Examples
/// ```
/// use ricemath_combustion::{Nasa7, Options, System};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let system = System::new(&sp, &[2.0], &[2.0]).unwrap();
/// let h = ricemath_combustion::mixture_h_r(&sp, &[1.0], 2500.0).unwrap();
/// let (mut n, mut work) = ([1.0], [0.0; 8]);
/// let r = ricemath_combustion::equilibrium_hs::equilibrium_hp(
///     &system, h, 1.0, &Options::default(), &mut n, &mut work).unwrap();
/// assert!((r.t - 2500.0).abs() < 1e-6);
/// ```
///
/// # References
///
/// - Gordon, S. (1994), section 2.3, equations (2.13a), (2.13b), (2.14), pages 5-6; section 2.3.1, equations (2.18) to (2.22), pages 6-7; section 3.1, page 13; read: direct.
/// - Method: `docs/methods/equilibrium_hs.md#equilibrium_hp`.
/// - Status: complete.
///
/// # See also
///
/// [`equilibrium_sp`] fixes entropy; [`crate::equilibrium_tp()`] fixes temperature;
/// [`crate::mixture_h_r`] computes the target enthalpy for a given composition.
pub fn equilibrium_hp<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    h_r: T,
    p_ratio: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Equilibrium<T>, Error> {
    solve(system, Target::Enthalpy, h_r, p_ratio, options, n, work)
}

/// Equilibrium at the entropy `s_r` (`S/R`, mol, with the mixing term of `mixture_s_r`) and
/// the pressure ratio `p_ratio`: the root in `t` of `S(n_eq(t), t) - s_r` over the common
/// temperature range, with a warm start. `n` holds the moles at the returned temperature.
///
/// # Usage
///
/// Use this for an isentropic equilibrium state at a specified pressure.
/// Supply one mole slot per species in `n` and at least
/// [`crate::equilibrium_work_len`] entries in `work`; positive initial moles give a warm start.
/// Include the mixing term in the target entropy, using the element totals of `system`.
///
/// Input rules: `s_r` finite, `p_ratio` finite and greater than 0, valid `options`.
///
/// # Errors
/// [`Error::InvalidInput`] for `"s_r"`, `"p_ratio"`, the options, `"n"` or `"work"`;
/// [`Error::NoSolution`] when `s_r` is outside the range; errors of `equilibrium_tp`.
///
/// # Examples
/// ```
/// use ricemath_combustion::{Nasa7, Options, System};
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
/// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
/// let system = System::new(&sp, &[2.0], &[2.0]).unwrap();
/// let s = ricemath_combustion::mixture_s_r(&sp, &[1.0], 2500.0, 1.0).unwrap();
/// let (mut n, mut work) = ([1.0], [0.0; 8]);
/// let r = ricemath_combustion::equilibrium_hs::equilibrium_sp(
///     &system, s, 1.0, &Options::default(), &mut n, &mut work).unwrap();
/// assert!((r.t - 2500.0).abs() < 1e-6);
/// ```
///
/// # References
///
/// - Gordon, S. (1994), section 2.3, equations (2.15a), (2.15b), (2.16), (2.17), page 6; section 2.3.1, equations (2.18) to (2.22), pages 6-7; read: direct.
/// - Method: `docs/methods/equilibrium_hs.md#equilibrium_sp`.
/// - Status: complete.
///
/// # See also
///
/// [`equilibrium_hp`] fixes enthalpy; [`crate::equilibrium_tp()`] fixes temperature;
/// [`crate::mixture_s_r`] computes the target entropy including mixing.
pub fn equilibrium_sp<T: Float, S: Thermo<T>>(
    system: &System<'_, T, S>,
    s_r: T,
    p_ratio: T,
    options: &Options<T>,
    n: &mut [T],
    work: &mut [T],
) -> Result<Equilibrium<T>, Error> {
    solve(system, Target::Entropy, s_r, p_ratio, options, n, work)
}

#[rustfmt::skip]
#[path = "generated/equilibrium_hs.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::temperature_root;
    use crate::Error;

    #[test]
    fn midpoint_zero_stops_after_one_evaluation() {
        let mut calls = 0;
        let result = temperature_root(
            |t: f64| {
                calls += 1;
                assert_eq!(t.to_bits(), 5.0_f64.to_bits());
                Ok(0.0)
            },
            1.0,
            9.0,
        );
        assert_eq!(result, Ok(5.0));
        assert_eq!(calls, 1);
    }

    #[test]
    fn endpoint_walk_halves_distance_in_both_directions() {
        for (sign, points) in [(1.0, [5.0_f64, 3.0, 2.0]), (-1.0, [5.0_f64, 7.0, 8.0])] {
            let mut expected = points.into_iter();
            let result = temperature_root(
                |t: f64| {
                    assert_eq!(Some(t), expected.next());
                    Err(
                        if t.to_bits() == 2.0_f64.to_bits() || t.to_bits() == 8.0_f64.to_bits() {
                            Error::OutOfRange { name: "sentinel" }
                        } else {
                            return Ok(sign);
                        },
                    )
                },
                1.0,
                9.0,
            );
            assert_eq!(result, Err(Error::OutOfRange { name: "sentinel" }));
            assert_eq!(expected.next(), None);
        }
    }

    #[test]
    fn refinement_stops_strictly_below_relative_limit() {
        // Midpoint 1000, failing endpoint 1001: separation equals 1e-3 * good.
        let mut expected = [1000.0_f64, 1001.0, 1000.5].into_iter();
        let result = temperature_root(
            |t: f64| {
                assert_eq!(Some(t), expected.next());
                if t.to_bits() == 1000.0_f64.to_bits() {
                    Ok(-1.0)
                } else {
                    Err(Error::Singular)
                }
            },
            999.0,
            1001.0,
        );
        assert!(matches!(result, Err(Error::NoSolution { .. })));
        assert_eq!(expected.next(), None);
    }

    #[test]
    fn refinement_keeps_same_sign_point_before_root() {
        let mut expected = [5.0_f64, 7.0, 6.0, 6.5, 6.5, 6.0].into_iter();
        let result = temperature_root(
            |t: f64| {
                assert_eq!(Some(t), expected.next());
                if t.to_bits() == 7.0_f64.to_bits() {
                    Err(Error::Singular)
                } else {
                    Ok(t - 6.5)
                }
            },
            1.0,
            9.0,
        );
        assert_eq!(result, Ok(6.5));
        assert_eq!(expected.next(), None);
    }

    #[test]
    fn refined_root_and_sign_change_in_both_directions() {
        for target in [4.0_f64, 6.0] {
            for zero in [false, true] {
                let mut calls = 0;
                let result = temperature_root(
                    |t: f64| {
                        calls += 1;
                        assert!(calls <= 15);
                        if t.to_bits() == 3.0_f64.to_bits() || t.to_bits() == 7.0_f64.to_bits() {
                            return Err(Error::NoConvergence { iterations: 1 });
                        }
                        if zero {
                            Ok(t - target)
                        } else if t.to_bits() == target.to_bits() {
                            Ok(if target < 5.0 { -1.0 } else { 1.0 })
                        } else {
                            Ok(t - target - if target < 5.0 { 0.5 } else { -0.5 })
                        }
                    },
                    1.0,
                    9.0,
                );
                if zero {
                    assert_eq!(result, Ok(target));
                } else {
                    assert!(result.is_ok(), "{result:?}");
                }
            }
        }
    }
}
