//! Element totals, the stoichiometric oxidizer-to-fuel ratio and the equivalence ratio by
//! element valences, and the enthalpy and equilibrium constant of a reaction.
//!
//! Status: planned. Row `REACTION-AND-STOICHIOMETRY` writes this module and its test file
//! `tests/reaction.rs`, and sets `status: implemented` in `spec/reaction.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn element_totals<T: Float>(formula: &[T], n: &[T], b: &mut [T]) -> Result<(), Error>
//! pub fn stoichiometric_ratio<T: Float>(valence: &[T], fuel: &[T], oxidizer: &[T]) -> Result<T, Error>
//! pub fn equivalence_ratio<T: Float>(valence: &[T], fuel: &[T], oxidizer: &[T], ratio: T) -> Result<T, Error>
//! pub fn reaction_h_r<T: Float, S: Thermo<T>>(thermo: &[S], nu: &[T], t: T) -> Result<T, Error>
//! pub fn reaction_ln_kp<T: Float, S: Thermo<T>>(thermo: &[S], nu: &[T], t: T) -> Result<T, Error>
//! ```
//!
//! `element_totals`: `b[i] = sum_j formula[i * s + j] n[j]`, `s = n.len()`, the sum over `j`
//! in order. Checks, in this order (`Error::InvalidInput`): `"b"` when `b` is empty; `"n"`
//! when a value is not finite or less than 0, or `n.len() * b.len()` is not `formula.len()`;
//! `"formula"` when an entry is not finite. Fixture index `b:<element>`.
//!
//! `stoichiometric_ratio`: the element vectors `fuel` and `oxidizer` (moles of atoms of each
//! element per unit of fuel and of oxidizer, in one basis: mole or mass) and the valence of
//! each element (for example +1, -2, 0). `vf = sum valence_i fuel_i`,
//! `vo = sum valence_i oxidizer_i` (sums in order); the result is `-vf / vo`, the units of
//! oxidizer for one unit of fuel at the stoichiometric point. Checks: `"fuel"` and then
//! `"oxidizer"` when the length is not `valence.len()`; `"valence"`, `"fuel"`, `"oxidizer"`
//! when an entry is not finite; then `Error::NoSolution` when `vf <= 0` or `vo >= 0`.
//! `equivalence_ratio`: the same checks, then `"ratio"` (not finite or not greater than 0);
//! the result is `stoichiometric_ratio / ratio` (`ratio`: the units of oxidizer for one unit
//! of fuel of the mixture).
//!
//! `reaction_h_r`: `t * sum_j nu_j h_rt_j(t)` (K; `nu` negative for a reactant);
//! `reaction_ln_kp`: `-sum_j nu_j g_rt_j(t)`, the natural logarithm of the equilibrium
//! constant in pressures relative to the reference pressure. Checks: `"nu"` (a length other
//! than `thermo.len()`, an entry not finite), then each species function at `t` in order (it
//! gives `InvalidInput` / `OutOfRange` with the name `"t"`), also for `nu_j = 0`.
//! Fixture index `value`.
