//! A chemical system: the species data, the formula matrix and the element totals.
//!
//! Design point D4 (`PLAN.md`). The equilibrium and shifting-rocket rows take a [`System`].

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::thermo::Thermo;

/// The species of a chemical system and its element totals.
///
/// `formula` holds the atoms of element `i` in species `j` at `formula[i * species + j]`
/// (row by row, one row for each element); `b` holds the moles of the atoms of each element
/// (the element totals, for example from [`element_totals`](crate::reaction) of the reactants).
/// The units of `b` are the units of the moles of the results.
#[derive(Clone, Copy, Debug)]
pub struct System<'a, T, S> {
    thermo: &'a [S],
    formula: &'a [T],
    b: &'a [T],
}

impl<'a, T: Float, S: Thermo<T>> System<'a, T, S> {
    /// Makes a system.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`], checked in this order: `"thermo"` (empty), `"b"` (empty, an
    /// entry not finite or less than 0, or a sum that is not greater than 0), `"formula"`
    /// (a length other than `b.len() * thermo.len()`, or an entry not finite or less than 0).
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_combustion::{Nasa7, System};
    /// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    /// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap(); 2];
    /// // Two species A2 and A of one element A; 2 moles of atoms.
    /// let s = System::new(&sp, &[2.0, 1.0], &[2.0]).unwrap();
    /// assert_eq!((s.elements(), s.species()), (1, 2));
    /// ```
    pub fn new(thermo: &'a [S], formula: &'a [T], b: &'a [T]) -> Result<Self, Error> {
        if thermo.is_empty() {
            return Err(invalid("thermo", "must hold at least one species"));
        }
        let mut total = T::ZERO;
        for &v in b {
            if !(v.is_finite() && v >= T::ZERO) {
                return Err(invalid("b", "each value must be finite and at least 0"));
            }
            total = total + v;
        }
        if b.is_empty() || !(total > T::ZERO && total.is_finite()) {
            return Err(invalid(
                "b",
                "must not be empty; the sum must be greater than 0",
            ));
        }
        if formula.len() != b.len() * thermo.len()
            || !formula.iter().all(|v| v.is_finite() && *v >= T::ZERO)
        {
            return Err(invalid(
                "formula",
                "must hold elements * species finite values of at least 0",
            ));
        }
        Ok(Self { thermo, formula, b })
    }

    /// The species data.
    #[must_use]
    pub fn thermo(&self) -> &'a [S] {
        self.thermo
    }

    /// The formula matrix, row by row (one row for each element).
    #[must_use]
    pub fn formula(&self) -> &'a [T] {
        self.formula
    }

    /// The element totals.
    #[must_use]
    pub fn b(&self) -> &'a [T] {
        self.b
    }

    /// The number of elements.
    #[must_use]
    pub fn elements(&self) -> usize {
        self.b.len()
    }

    /// The number of species.
    #[must_use]
    pub fn species(&self) -> usize {
        self.thermo.len()
    }
}

#[cfg(test)]
mod tests {
    use super::System;
    use crate::error::Error;
    use crate::nasa7::Nasa7;

    #[test]
    fn checks_in_order() {
        let c = [2.5_f64, 0.0, 0.0, 0.0, 0.0, 0.0, 5.0];
        let sp = [Nasa7::new(200.0, 1000.0, 6000.0, c, c).unwrap(); 2];
        let none: [Nasa7<f64>; 0] = [];
        let name = |r: Result<System<'_, f64, Nasa7<f64>>, Error>| match r {
            Err(Error::InvalidInput { name, .. }) => name,
            _ => "ok",
        };
        assert_eq!(name(System::new(&none, &[], &[1.0])), "thermo");
        assert_eq!(name(System::new(&sp, &[1.0, 2.0], &[])), "b");
        assert_eq!(name(System::new(&sp, &[1.0, 2.0], &[-1.0])), "b");
        assert_eq!(name(System::new(&sp, &[1.0, 2.0], &[0.0])), "b");
        assert_eq!(name(System::new(&sp, &[1.0], &[1.0])), "formula");
        assert_eq!(name(System::new(&sp, &[1.0, -2.0], &[1.0])), "formula");
        let s = System::new(&sp, &[1.0, 2.0], &[1.0]).unwrap();
        assert_eq!((s.elements(), s.species()), (1, 2));
        assert_eq!(
            (s.formula(), s.b(), s.thermo().len()),
            (&[1.0, 2.0][..], &[1.0][..], 2)
        );
    }
}
