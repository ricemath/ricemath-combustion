//! The NASA 9-term polynomial form of the thermodynamic functions of an ideal-gas species.
//!
//! Status: planned. Row `NASA9-POLYNOMIALS` writes this module and its test file
//! `tests/nasa9.rs`, and sets `status: implemented` in `spec/nasa9.yaml`. Nothing else is in
//! this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct Nasa9<T> { count: usize, bounds: [T; 4], coefficients: [[T; 9]; 3] }   (private fields)
//! impl<T: Float> Nasa9<T> {
//!     pub fn new(bounds: &[T], coefficients: &[[T; 9]]) -> Result<Self, Error>
//! }
//! impl<T: Float> Thermo<T> for Nasa9<T> { t_range, cp_r, h_rt, s_r, g_rt }
//! ```
//!
//! `new`: 1 to 3 intervals. Checks, in this order, each an `Error::InvalidInput`
//! (`crate::error::invalid`): `"t"` when `coefficients.len()` is not 1, 2 or 3, or
//! `bounds.len()` is not `coefficients.len() + 1`, or a bound is not finite, or the first
//! bound is not greater than 0, or the bounds do not rise strictly; `"a"` when a coefficient is
//! not finite. Unused intervals of the arrays hold zeros.
//!
//! The temperature check of each `Thermo` function: `crate::thermo::check_temperature("t", t,
//! (first bound, last bound))`. Interval `i` is the first interval with `t <= bounds[i + 1]`
//! (so a shared bound takes the lower interval, as in `src/nasa7.rs`). With the 9
//! coefficients `a1 .. a7, b1, b2` of the interval (method, design point D7; keep the
//! operation order; `c(x)` is `T::from_f64(x)`):
//!
//! ```text
//! cp/R    = a1/t^2 + a2/t + a3 + t (a4 + t (a5 + t (a6 + t a7)))
//! h/(R t) = -a1/t^2 + a2 ln(t)/t + a3 + t (a4/c(2) + t (a5/c(3) + t (a6/c(4) + t a7/c(5)))) + b1/t
//! s/R     = -a1/(c(2) t^2) - a2/t + a3 ln(t) + t (a4 + t (a5/c(2) + t (a6/c(3) + t a7/c(4)))) + b2
//! g/(R t) = -a1/(c(2) t^2) + a2 (1 + ln t)/t + a3 (1 - ln t)
//!           - t (a4/c(2) + t (a5/c(6) + t (a6/c(12) + t a7/c(20)))) + b1/t - b2
//! ```
//!
//! `t^2` is `t * t`. These forms follow from `cp/R` by `h = integral of cp dt` and
//! `s = integral of cp/t dt`; route S of the fixtures checks that relation by quadrature.
//! Fixture rows: `nasa9_cp_r`, `nasa9_h_rt`, `nasa9_s_r`, `nasa9_g_rt` (index `value`) and
//! `nasa9_new` (error rows; the column `variant` names the change of the input).
