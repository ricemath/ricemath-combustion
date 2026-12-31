//! Combustion thermochemistry for `f32` and `f64`: ideal-gas species data in the NASA
//! polynomial forms, mixture properties, chemical equilibrium by Gibbs-energy minimization
//! (the Gordon-McBride iteration), adiabatic flame temperatures, and ideal rocket
//! performance (constant gamma, frozen and shifting equilibrium).
//!
//! The crate holds no species data: the caller gives the coefficients of each species (for
//! example from a thermodynamic data file whose terms the caller has checked), the formula
//! matrix and the element totals. All functions are generic over the sealed trait
//! [`Float`]. Temperatures are in K; enthalpies and entropies are divided by the gas constant
//! `R` (so they are in K and dimensionless per mole); pressures are ratios to the reference
//! pressure of the species data; velocities are in m/s with molar masses in kg/mol.
//!
//! All modules are implemented, and their public functions and types are available at the
//! crate root and through their module paths. `PLAN.md` describes the release scope.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing: the
//! caller gives the work memory as slices. The Rust crate has two dependencies: `libm` for
//! elementary functions and `ricemath-core` for shared measured-number types and the numeric trait
//! used by [`Float`]. All transcendental math goes through `libm`, so results
//! are the same bits on every platform.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_combustion::{Nasa7, mixture_h_r, temperature_from_enthalpy};
//! // One species with cp/R = 3.5 + 0.0005 t on both intervals.
//! let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
//! let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap()];
//! let h = mixture_h_r(&sp, &[1.0], 1800.0).unwrap();
//! let t = temperature_from_enthalpy(&sp, &[1.0], h).unwrap();
//! assert!((t - 1800.0).abs() < 1e-9);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
// Without the feature `simd` the crate has `#![forbid(unsafe_code)]`. With it, only the module
// `simd/x86_64.rs` and `simd/aarch64.rs` may use unsafe code.
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

mod error;
mod float;
mod number;
mod options;
mod outcome;
mod solver;
mod system;
mod thermo;

#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
#[path = "simd/x86_64.rs"]
mod simd_x86;

#[cfg(all(feature = "simd", feature = "std", target_arch = "aarch64"))]
#[path = "simd/aarch64.rs"]
mod simd_neon;

pub mod batch;
pub mod equilibrium_condensed;
pub mod equilibrium_derivatives;
pub mod equilibrium_hs;
pub mod equilibrium_ions;
pub mod equilibrium_newton;
pub mod equilibrium_tp;
pub mod falloff;
pub mod flame;
pub mod linalg;
pub mod mixture;
pub mod nasa7;
pub mod nasa9;
pub mod reaction;
pub mod reflected_shock;
pub mod rocket_finite_area;
pub mod rocket_frozen;
pub mod rocket_gamma;
pub mod rocket_shifting;
pub mod uncertain;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use options::Options;
pub use outcome::{Equilibrium, Rocket};
pub use system::System;
pub use thermo::{GAS_CONSTANT, Thermo};

// Root-level re-exports of all implemented function modules.
pub use linalg::solve_dense;
pub use mixture::{
    mixture_cp_r, mixture_h_r, mixture_s_r, temperature_from_enthalpy, temperature_from_entropy,
};
pub use nasa7::Nasa7;

pub use equilibrium_hs::{equilibrium_hp, equilibrium_sp};
pub use equilibrium_tp::{equilibrium_tp, equilibrium_work_len};
pub use flame::{
    explosion_pressure_ratio, flame_temperature_hp, flame_temperature_uv, mixture_u_r,
};
pub use nasa9::Nasa9;
pub use reaction::{
    element_totals, equivalence_ratio, reaction_h_r, reaction_ln_kp, stoichiometric_ratio,
};
pub use rocket_frozen::{frozen_gamma, frozen_sound_speed, rocket_frozen};
pub use rocket_gamma::{
    area_ratio_from_mach, characteristic_velocity, exhaust_velocity, mach_from_area_ratio,
    pressure_ratio_from_mach, thrust_coefficient,
};
pub use rocket_shifting::rocket_shifting;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}

// Generated forms follow the existing root exports.
pub use flame::{
    explosion_pressure_ratio_ratio,
    cj_detonation_ratio
};

// Generated forms follow the existing root exports.
pub use reaction::{
    element_totals_ratio,
    stoichiometric_ratio_ratio,
    equivalence_ratio_ratio,
    arrhenius_rate_ratio,
    reverse_rate_constant_ratio,
    rate_of_progress_ratio
};

// Generated forms follow the existing root exports.
pub use rocket_gamma::{
    characteristic_velocity_ratio,
    thrust_coefficient_ratio,
    exhaust_velocity_ratio,
    area_ratio_from_mach_ratio,
    pressure_ratio_from_mach_ratio,
    mach_from_area_ratio_ratio,
    normal_shock_ratio,
    mach_from_shock_pressure_ratio_ratio
};
