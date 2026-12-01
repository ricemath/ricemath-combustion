//! Chemical equilibrium at a fixed enthalpy and pressure (the adiabatic flame temperature
//! with dissociation) and at a fixed entropy and pressure (an isentropic state).
//!
//! Status: planned. Row `EQUILIBRIUM-HP-SP` writes this module and its test file
//! `tests/equilibrium_hs.rs`, and sets `status: implemented` in `spec/equilibrium_hs.yaml`.
//! Nothing else is in this file yet. The row needs `crate::equilibrium_tp` (row
//! `EQUILIBRIUM-TP`).
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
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
//! options, n, work)`; each call starts from the `n` of the call before (warm start). The
//! root comes from the private solver `crate::solver::root(F, lo, hi)` (target outside the
//! range: `NoSolution`). After the root, call `equilibrium_tp` once more at the root, so that
//! `n` belongs to the returned `t`. `iterations` is the sum of the iterations of all
//! `equilibrium_tp` calls.
//!
//! Fixture rows: `equilibrium_hp` and `equilibrium_sp` (index `t`, `n:<species>` and
//! `n_total`; error rows with `NoSolution` and `InvalidInput`).
