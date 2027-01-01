//! Normal shock reflected from a closed end, for a calorically perfect gas.
//!
//! Regions 1, 2 and 3 are the undisturbed gas, incident-shocked gas and
//! reflected-shocked gas. Regions 1 and 3 are at rest in the wall frame.
//! All inputs and outputs are dimensionless; gamma is unchanged in all regions.
//!
//! # Derivation
//!
//! Let the incident speed be `M a1`. Mass, momentum and energy jumps give
//! `p2/p1 = (2 gamma M^2 - (gamma-1))/(gamma+1)` and
//! `rho2/rho1 = (gamma+1) M^2 / ((gamma-1) M^2 + 2)`.
//! Thus `u2 = M a1 (1 - rho1/rho2)` and `a2/a1 = sqrt(T2/T1)` give
//! `v = u2/a2 = 2 (M^2-1) / sqrt((2 gamma M^2-gamma+1)((gamma-1)M^2+2))`.
//!
//! If the reflected front moves toward region 1 at speed `s a2`, its upstream
//! Mach number is `Mr = v+s`. Region 3 at rest implies, by mass conservation,
//! `v = Mr (1 - rho2/rho3)`. Eliminating the density jump gives
//! `Mr - 1/Mr = (gamma+1) v/2 = A`; the compressive root is
//! `Mr = (A + sqrt(A^2+4))/2`. Apply the same normal jumps at `Mr` for the
//! reflected ratios and use `T3/T2 = (p3/p2)/(rho3/rho2)`.
//!
//! Operation order: check gamma, then incident Mach; form `q=1/M`,
//! `b=1/gamma`, `h=(gamma-1)/gamma`, and
//! `A=(1+b)((M-1)/M)(1+q)/sqrt((2-h q^2)(h+2 b q^2))`.
//! Solve for `Mr`, then compute pressure, density and temperature jumps.
//! These normalized forms avoid squaring a large incident Mach or gamma.
//! Every numerical constant follows from the jump conditions; no fit is used.
//!
//! Oblique shocks are covered by `ricemath-fluid-compressible`; this module
//! treats only an incident normal shock reflected from a stationary closed end.

use crate::error::invalid;
use crate::{Error, Float};

/// Returns `[Mr, p3/p2, rho3/rho2, T3/T2]` for a closed-end reflection.
///
/// # Usage
///
/// Call with dimensionless finite `gamma > 1` and incident `mach >= 1`.
/// The incident shock travels into stationary gas; `Mr` is relative to the
/// moving gas behind that shock. The ratios compare the final wall state
/// (region 3) with the incident-shocked state (region 2), not region 1.
/// Mach 1 is the zero-strength limit and returns four ones.
/// No options or work memory are needed. Both `f32` and `f64` are supported.
///
/// # Errors
///
/// [`Error::InvalidInput`] for `"gamma"` nonfinite or at most 1, then
/// `"mach"` nonfinite or less than 1. Checks follow argument order.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::reflected_shock::reflected_shock;
/// let [mr, pressure, density, temperature] = reflected_shock(1.4_f64, 2.0)?;
/// assert!(mr > 1.0 && pressure > 1.0 && density > 1.0 && temperature > 1.0);
/// assert_eq!(reflected_shock(1.4_f32, 1.0)?, [1.0; 4]);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # References
///
/// - Method: `docs/methods/reflected_shock.md#reflected_shock`.
/// - Status: complete.
///
/// # See also
///
/// [`crate::rocket_gamma::normal_shock`] gives the incident-shock jumps.
pub fn reflected_shock<T: Float>(gamma: T, mach: T) -> Result<[T; 4], Error> {
    if !(gamma.is_finite() && gamma > T::ONE) {
        return Err(invalid("gamma", "must be finite and greater than 1"));
    }
    if !(mach.is_finite() && mach >= T::ONE) {
        return Err(invalid("mach", "must be finite and at least 1"));
    }
    let q = T::ONE / mach;
    let b = T::ONE / gamma;
    let h = (gamma - T::ONE) / gamma;
    let d = ((mach - T::ONE) / mach) * (T::ONE + q);
    let a = (T::ONE + b) * d / ((T::TWO - h * q * q) * (h + T::TWO * b * q * q)).sqrt();
    let mr = (a + (a * a + T::TWO * T::TWO).sqrt()) / T::TWO;
    let jump = (mr - T::ONE) * (mr + T::ONE);
    let pressure = T::ONE + (T::TWO / (T::ONE + b)) * jump;
    let r = T::ONE / mr;
    let density = T::ONE + (T::TWO * b) * (T::ONE - r * r) / (h + T::TWO * b * r * r);
    Ok([mr, pressure, density, pressure / density])
}

pub use crate::uncertain::shocks::{reflected_shock_propagate, reflected_shock_u};

#[rustfmt::skip]
#[path = "generated/reflected_shock.rs"]
mod forms;
pub use forms::*;
