//! The result types of the equilibrium and rocket functions.
//!
//! Design point D6 (`PLAN.md`). The rows that write those functions fill these types; the
//! types are complete in the seed.

/// The result of an equilibrium solve. The moles of the species are written to the slice
/// `n` of the caller.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Equilibrium<T> {
    /// The temperature in K (the input temperature at fixed temperature).
    pub t: T,
    /// The total moles of the gas, the sum of `n`.
    pub n_total: T,
    /// The equilibrium iterations (the sum over all solves of a fixed-enthalpy or
    /// fixed-entropy problem).
    pub iterations: u32,
}

impl<T> Equilibrium<T> {
    /// A result from its fields (the functions of this crate make it; a caller reads it).
    ///
    /// # Usage
    /// Normally you get this from [`crate::equilibrium_tp()`]; call it only to build one, e.g. in a test.
    /// `t`: temperature in K; `n_total`: total gas moles; `iterations`: solver iterations.
    /// The values are stored as given: nothing is checked.
    /// Common mistake: swapping `t` and `n_total`, which have the same type.
    ///
    /// # Examples
    /// ```
    /// use ricemath_combustion::Equilibrium;
    /// let e = Equilibrium::new(3000.0_f64, 2.5, 7);
    /// assert_eq!((e.t, e.n_total, e.iterations), (3000.0, 2.5, 7));
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/outcome.md#equilibriumnew`.
    /// - Status: complete.
    ///
    /// # See also
    /// - [`crate::equilibrium_tp()`]: returns this type.
    /// - [`crate::equilibrium_hp`]: returns it with the solved temperature.
    /// - [`Rocket::from_array`]: the constructor of the rocket result.
    #[must_use]
    pub fn new(t: T, n_total: T, iterations: u32) -> Self {
        Self {
            t,
            n_total,
            iterations,
        }
    }
}

/// The ideal performance of a rocket expansion from a chamber at rest through a throat to an
/// exit pressure. Velocities are in m/s; temperatures in K.
///
/// `cstar` is `p_c A_t / mdot`; `cf` is `velocity_exit / cstar` (the thrust coefficient at the
/// exit pressure, ambient pressure equal to the exit pressure); `isp_vacuum` is the vacuum
/// specific impulse as a velocity, `velocity_exit + p_e A_e / mdot`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Rocket<T> {
    /// The chamber temperature.
    pub t_chamber: T,
    /// The throat temperature.
    pub t_throat: T,
    /// The throat pressure divided by the chamber pressure.
    pub pt_pc: T,
    /// The exit temperature.
    pub t_exit: T,
    /// The exit velocity.
    pub velocity_exit: T,
    /// The exit area divided by the throat area.
    pub area_ratio: T,
    /// The characteristic velocity.
    pub cstar: T,
    /// The thrust coefficient at the exit pressure.
    pub cf: T,
    /// The vacuum specific impulse as a velocity.
    pub isp_vacuum: T,
}

impl<T: Copy> Rocket<T> {
    /// A result from its fields in the order of the struct (the functions of this crate make
    /// it; a caller reads it).
    ///
    /// # Usage
    /// Normally you get this from [`crate::rocket_frozen()`] or [`crate::rocket_shifting()`].
    /// Order: `t_chamber`, `t_throat`, `pt_pc`, `t_exit`, `velocity_exit`, `area_ratio`, `cstar`,
    /// `cf`, `isp_vacuum`. Temperatures in K, velocities in m/s, the others are ratios.
    /// The values are stored as given: nothing is checked.
    /// Common mistake: a wrong order; `isp_vacuum` is a velocity, not a time in seconds.
    ///
    /// # Examples
    /// ```
    /// use ricemath_combustion::Rocket;
    /// let r = Rocket::from_array([1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]);
    /// assert_eq!((r.t_chamber, r.pt_pc, r.isp_vacuum), (1.0, 3.0, 9.0));
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/outcome.md#rocketfrom_array`.
    /// - Status: complete.
    ///
    /// # See also
    /// - [`crate::rocket_frozen()`]: performance at frozen composition.
    /// - [`crate::rocket_shifting()`]: performance at shifting equilibrium.
    /// - [`Equilibrium::new`]: the constructor of the equilibrium result.
    #[must_use]
    pub fn from_array(v: [T; 9]) -> Self {
        let [
            t_chamber,
            t_throat,
            pt_pc,
            t_exit,
            velocity_exit,
            area_ratio,
            cstar,
            cf,
            isp_vacuum,
        ] = v;
        Self {
            t_chamber,
            t_throat,
            pt_pc,
            t_exit,
            velocity_exit,
            area_ratio,
            cstar,
            cf,
            isp_vacuum,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Equilibrium, Rocket};

    #[test]
    fn constructors() {
        let e = Equilibrium::new(3000.0_f64, 2.5, 7);
        assert_eq!((e.t, e.n_total, e.iterations), (3000.0, 2.5, 7));
        let r = Rocket::from_array([1.0_f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]);
        assert_eq!((r.t_chamber, r.pt_pc, r.isp_vacuum), (1.0, 3.0, 9.0));
        assert_eq!((r.t_throat, r.t_exit, r.velocity_exit), (2.0, 4.0, 5.0));
        assert_eq!((r.area_ratio, r.cstar, r.cf), (6.0, 7.0, 8.0));
    }
}
