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
    /// # Usage
    ///
    /// Use it to build the input of [`equilibrium_tp`](crate::equilibrium_tp()) and the related
    /// solvers; a mixture of a fixed composition needs no system.
    /// `thermo`: one entry for each species (temperatures in K).
    /// `formula`: atoms (at least 0) of element `i` in species `j` at `i * species + j`.
    /// `b`: moles of atoms of each element (at least 0, sum greater than 0), in your mole unit.
    /// Common mistakes: a transposed `formula`, or moles of molecules in `b`.
    /// An element that is in no species is accepted here, but the equilibrium solve fails.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`], checked in this order: `"thermo"` (empty), `"b"` (empty, an
    /// entry not finite or less than 0, or a sum that is not finite and greater than 0),
    /// `"formula"` (a length other than `b.len() * thermo.len()`, or an entry not finite or
    /// less than 0).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_combustion::{Nasa7, System};
    /// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    /// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap(); 2];
    /// // Two species A2 and A of one element A; 2 moles of atoms.
    /// let s = System::new(&sp, &[2.0, 1.0], &[2.0]).unwrap();
    /// assert_eq!((s.elements(), s.species()), (1, 2));
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/system.md#systemnew`.
    /// - Status: complete.
    ///
    /// # See also
    ///
    /// - [`element_totals`](crate::element_totals): computes `b` from species moles.
    /// - [`equilibrium_tp`](crate::equilibrium_tp()): solves the system at fixed `(T, p)`.
    /// - [`equilibrium_hp`](crate::equilibrium_hp): solves it at fixed `(H, p)`.
    /// - [`rocket_shifting`](crate::rocket_shifting()): shifting-equilibrium rocket expansion.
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
    ///
    /// # Usage
    ///
    /// Use it to evaluate the species of a system; use [`System::species`] for the count only.
    /// It returns the slice given to [`System::new`], in the column order of the formula matrix.
    /// The species data take temperatures in K.
    /// A common mistake is to reorder these species apart from the formula columns.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_combustion::{Nasa7, System};
    /// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    /// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap(); 2];
    /// let system = System::new(&sp, &[2.0, 1.0], &[2.0]).unwrap();
    /// assert_eq!(system.thermo().len(), 2);
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/system.md#system-accessors`.
    /// - Status: complete.
    ///
    /// # See also
    ///
    /// - [`System::species`]: the length of this slice.
    /// - [`System::formula`]: the atoms in each of these species.
    /// - [`mixture_h_r`](crate::mixture_h_r): enthalpy of a mixture of species.
    #[must_use]
    pub fn thermo(&self) -> &'a [S] {
        self.thermo
    }

    /// The formula matrix, row by row (one row for each element).
    ///
    /// # Usage
    ///
    /// Use it to read the atoms in each species; use [`System::b`] for the element totals.
    /// The atoms of element `i` in species `j` are at `i * species + j` (each at least 0).
    /// A common mistake is to read it species by species (a transposed matrix).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_combustion::{Nasa7, System};
    /// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    /// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap(); 3];
    /// // Species A2, B2, AB: the row of element A, then the row of element B.
    /// let formula = [2.0, 0.0, 1.0, 0.0, 2.0, 1.0];
    /// let system = System::new(&sp, &formula, &[2.0, 4.0]).unwrap();
    /// // Atoms of element B (row 1) in species AB (column 2).
    /// assert_eq!(system.formula()[system.species() + 2], 1.0);
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/system.md#system-accessors`.
    /// - Status: complete.
    ///
    /// # See also
    ///
    /// - [`System::b`]: the element totals, one for each row.
    /// - [`System::species`]: the length of each row.
    /// - [`element_totals`](crate::element_totals): multiplies such a matrix by species moles.
    #[must_use]
    pub fn formula(&self) -> &'a [T] {
        self.formula
    }

    /// The element totals.
    ///
    /// # Usage
    ///
    /// Use it to read the moles of atoms of each element; for atoms in each species use
    /// [`System::formula`]. One value for each element, at least 0, with a sum greater than 0.
    /// The unit is the mole unit of the results.
    /// A common mistake is to read these values as moles of molecules.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_combustion::{Nasa7, System};
    /// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    /// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap(); 2];
    /// // Species A2 and A; 2 moles of atoms of A.
    /// let system = System::new(&sp, &[2.0, 1.0], &[2.0]).unwrap();
    /// assert_eq!(system.b(), &[2.0]);
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/system.md#system-accessors`.
    /// - Status: complete.
    ///
    /// # See also
    ///
    /// - [`element_totals`](crate::element_totals): computes these values from species moles.
    /// - [`System::elements`]: the length of this slice.
    /// - [`System::formula`]: the matrix with one row for each of these values.
    #[must_use]
    pub fn b(&self) -> &'a [T] {
        self.b
    }

    /// The number of elements.
    ///
    /// # Usage
    ///
    /// Use it to count the rows of the formula matrix; use [`System::species`] to size the
    /// mole buffer `n`. It is the length of `b` (a count, at least 1).
    /// A common mistake is to swap it with the species count in
    /// [`equilibrium_work_len`](crate::equilibrium_work_len).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_combustion::{Nasa7, System};
    /// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    /// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap(); 2];
    /// let system = System::new(&sp, &[2.0, 1.0], &[2.0]).unwrap();
    /// assert_eq!(system.elements(), 1);
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/system.md#system-accessors`.
    /// - Status: complete.
    ///
    /// # See also
    ///
    /// - [`System::species`]: the number of species (matrix columns).
    /// - [`System::b`]: the total of each element.
    /// - [`equilibrium_work_len`](crate::equilibrium_work_len): work length from both counts.
    #[must_use]
    pub fn elements(&self) -> usize {
        self.b.len()
    }

    /// The number of species.
    ///
    /// # Usage
    ///
    /// Use it to size the mole buffer `n` of a solver; use [`System::elements`] for the
    /// element count. It is the length of the species data (a count, at least 1).
    /// A common mistake is to size `n` by the element count: the solvers need one value for
    /// each species.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_combustion::{Nasa7, System};
    /// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
    /// let sp = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap(); 2];
    /// let system = System::new(&sp, &[2.0, 1.0], &[2.0]).unwrap();
    /// assert_eq!(system.species(), 2);
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/system.md#system-accessors`.
    /// - Status: complete.
    ///
    /// # See also
    ///
    /// - [`System::elements`]: the number of elements (matrix rows).
    /// - [`System::thermo`]: the data of these species.
    /// - [`equilibrium_work_len`](crate::equilibrium_work_len): work length from both counts.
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
