//! Element totals, the stoichiometric oxidizer-to-fuel ratio and the equivalence ratio by
//! element valences, and the enthalpy and equilibrium constant of a reaction.
//!
//! Implemented by row `REACTION-AND-STOICHIOMETRY`, with replay and property tests in
//! `tests/reaction.rs` and the public contract in `spec/reaction.yaml`.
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

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::thermo::Thermo;

/// Writes `b_i = sum_j formula_ij n_j`, in moles of atoms when `n` is in moles.
/// The formula is stored by element rows, with one column per species.
///
/// # Usage
///
/// Use this to turn species amounts into element totals before constructing an
/// equilibrium system; use [`stoichiometric_ratio`] for the oxidizer demand instead.
/// `formula` has one row per element and one column per species; `b` is nonempty.
/// `n` contains finite, nonnegative moles; formula entries must be finite.
/// Keep species columns in the same order as `n`; do not transpose the matrix.
///
/// # Errors
///
/// [`Error::InvalidInput`]: empty `b`; then nonfinite or negative `n`, or
/// `formula.len() != n.len() * b.len()` (name `"n"`); then nonfinite `formula` entries.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::element_totals;
/// let mut b = [0.0];
/// element_totals(&[2.0, 1.0], &[1.0, 3.0], &mut b)?;
/// assert_eq!(b, [5.0]);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # See also
///
/// [`stoichiometric_ratio`] computes oxidizer demand; [`crate::System::new`] accepts element totals.
pub fn element_totals<T: Float>(formula: &[T], n: &[T], b: &mut [T]) -> Result<(), Error> {
    if b.is_empty() {
        return Err(invalid("b", "must not be empty"));
    }
    if n.iter().any(|&v| !v.is_finite() || v < T::ZERO)
        || n.len().checked_mul(b.len()) != Some(formula.len())
    {
        return Err(invalid("n", "invalid moles or formula dimensions"));
    }
    finite("formula", formula)?;
    b.fill(T::ZERO);
    if !n.is_empty() {
        for (out, row) in b.iter_mut().zip(formula.chunks_exact(n.len())) {
            for (&a, &moles) in row.iter().zip(n) {
                *out = *out + a * moles;
            }
        }
    }
    Ok(())
}

/// Returns `-sum(valence * fuel) / sum(valence * oxidizer)` in oxidizer units
/// per fuel unit. Element vectors use the same mole or mass basis; valences are signed.
///
/// # Usage
///
/// Use this to find the oxidizer units needed per fuel unit for complete combustion;
/// use [`equivalence_ratio`] to compare a supplied mixture ratio with that value.
/// Each finite element vector has `valence.len()` entries. Fuel and oxidizer contain
/// moles of atoms per unit of fuel or oxidizer on the same mole or mass basis.
/// Signed valence sums must be positive for fuel and negative for oxidizer.
/// Do not mix mass and mole bases or reverse the oxidizer-to-fuel ratio.
///
/// # Errors
///
/// [`Error::InvalidInput`]: fuel or oxidizer length differs from `valence.len()`;
/// then nonfinite entries in `valence`, `fuel`, or `oxidizer`, in that order.
/// [`Error::NoSolution`]: fuel valence sum is not positive or oxidizer sum is not negative.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::stoichiometric_ratio;
/// let r = stoichiometric_ratio(
///     &[1.0, -2.0], &[2.0, 0.0], &[0.0, 2.0])?;
/// assert_eq!(r, 0.5);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # See also
///
/// [`equivalence_ratio`] compares a mixture with stoichiometry; [`element_totals`] builds element vectors.
pub fn stoichiometric_ratio<T: Float>(
    valence: &[T],
    fuel: &[T],
    oxidizer: &[T],
) -> Result<T, Error> {
    if fuel.len() != valence.len() {
        return Err(invalid("fuel", "must have one value per element"));
    }
    if oxidizer.len() != valence.len() {
        return Err(invalid("oxidizer", "must have one value per element"));
    }
    finite("valence", valence)?;
    finite("fuel", fuel)?;
    finite("oxidizer", oxidizer)?;
    let (mut vf, mut vo) = (T::ZERO, T::ZERO);
    for ((&v, &f), &o) in valence.iter().zip(fuel).zip(oxidizer) {
        vf = vf + v * f;
        vo = vo + v * o;
    }
    if vf <= T::ZERO || vo >= T::ZERO {
        return Err(Error::NoSolution {
            reason: "fuel sum must be positive and oxidizer sum negative",
        });
    }
    Ok(-vf / vo)
}

/// Returns the dimensionless equivalence ratio `stoichiometric_ratio / ratio`.
/// `ratio` is oxidizer units per fuel unit, in the same basis as the element vectors.
///
/// # Usage
///
/// Use this to classify a mixture relative to stoichiometry; use
/// [`stoichiometric_ratio`] when you need the required oxidizer-to-fuel ratio itself.
/// Finite element vectors match `valence.len()` and use one mole or mass basis;
/// their signed valence sums are positive for fuel and negative for oxidizer.
/// `ratio` is finite and positive, in oxidizer units per fuel unit on that basis.
/// Do not supply fuel per oxidizer: that reverses the intended ratio.
///
/// # Errors
///
/// [`Error::InvalidInput`]: mismatched fuel or oxidizer lengths, then nonfinite
/// `valence`, `fuel`, or `oxidizer` entries; [`Error::NoSolution`]: fuel sum is not
/// positive or oxidizer sum is not negative. After those checks, a nonfinite or
/// nonpositive `ratio` returns [`Error::InvalidInput`] with name `"ratio"`.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::equivalence_ratio;
/// let phi = equivalence_ratio(
///     &[1.0, -2.0], &[2.0, 0.0], &[0.0, 2.0], 0.25)?;
/// assert_eq!(phi, 2.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # See also
///
/// [`stoichiometric_ratio`] gives the stoichiometric demand; [`element_totals`] computes element amounts.
pub fn equivalence_ratio<T: Float>(
    valence: &[T],
    fuel: &[T],
    oxidizer: &[T],
    ratio: T,
) -> Result<T, Error> {
    let stoich = stoichiometric_ratio(valence, fuel, oxidizer)?;
    crate::error::check_positive("ratio", ratio)?;
    Ok(stoich / ratio)
}

/// Returns the reaction enthalpy divided by `R`: `t * sum_j nu_j h_rt_j(t)`
/// in K, with negative reactant and positive product coefficients and `t` in K.
///
/// # Usage
///
/// Use this for the enthalpy change of a specified reaction; use [`reaction_ln_kp`]
/// for its equilibrium constant, or [`crate::mixture_h_r`] for a mixture total.
/// `nu` has one finite coefficient per species, negative for reactants and positive
/// for products. `t` is finite, positive and within every species range, in K.
/// The result is enthalpy divided by the molar gas constant, in K for molar
/// reaction coefficients. Do not treat it as J/mol; zero coefficients still check `t`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"nu"`: length differs from `thermo.len()` or a coefficient
/// is nonfinite. Then species errors propagate in order, including for zero coefficients:
/// [`Error::InvalidInput`] `"t"` for nonfinite or nonpositive temperature, and
/// [`Error::OutOfRange`] `"t"` outside any species range. Custom [`Thermo`]
/// implementations can propagate their own errors.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::reaction_h_r;
/// use ricemath_combustion::Nasa7;
/// // Synthetic species with constant cp/R, used for an identity reaction.
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let s = Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?;
/// let h = reaction_h_r(&[s, s], &[-1.0, 1.0], 500.0)?;
/// assert_eq!(h, 0.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # See also
///
/// [`reaction_ln_kp`] gives the equilibrium constant; [`crate::mixture_h_r`] sums mixture enthalpy.
pub fn reaction_h_r<T: Float, S: Thermo<T>>(thermo: &[S], nu: &[T], t: T) -> Result<T, Error> {
    check_nu(thermo.len(), nu)?;
    let mut sum = T::ZERO;
    for (s, &v) in thermo.iter().zip(nu) {
        sum = sum + v * s.h_rt(t)?;
    }
    Ok(t * sum)
}

/// Returns `ln Kp = -sum_j nu_j g_rt_j(t)`, dimensionless, at `t` in K.
/// Pressures are relative to the reference pressure; reactant coefficients are negative.
///
/// # Usage
///
/// Use this for a specified reaction's pressure equilibrium constant; use
/// [`reaction_h_r`] for its enthalpy or [`crate::equilibrium_tp()`] for equilibrium moles.
/// `nu` has one finite coefficient per species, negative for reactants and positive
/// for products. `t` is finite, positive and within every species range, in K.
/// The result is dimensionless `ln Kp`, not `Kp`; pressures in the reaction quotient
/// must be divided by the species reference pressure. Zero coefficients still check `t`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"nu"`: length differs from `thermo.len()` or a coefficient
/// is nonfinite. Then species errors propagate in order, including for zero coefficients:
/// [`Error::InvalidInput`] `"t"` for nonfinite or nonpositive temperature, and
/// [`Error::OutOfRange`] `"t"` outside any species range. Custom [`Thermo`]
/// implementations can propagate their own errors.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::reaction_ln_kp;
/// use ricemath_combustion::Nasa7;
/// // Synthetic species with constant cp/R, used for an identity reaction.
/// let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// let s = Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?;
/// let ln_kp = reaction_ln_kp(&[s, s], &[-1.0, 1.0], 500.0)?;
/// assert_eq!(ln_kp, 0.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # See also
///
/// [`reaction_h_r`] gives reaction enthalpy; [`crate::equilibrium_tp()`] solves for equilibrium composition.
pub fn reaction_ln_kp<T: Float, S: Thermo<T>>(thermo: &[S], nu: &[T], t: T) -> Result<T, Error> {
    check_nu(thermo.len(), nu)?;
    let mut sum = T::ZERO;
    for (s, &v) in thermo.iter().zip(nu) {
        sum = sum + v * s.g_rt(t)?;
    }
    Ok(-sum)
}

/// Checks finite entries without changing their order.
fn finite<T: Float>(name: &'static str, values: &[T]) -> Result<(), Error> {
    if values.iter().any(|v| !v.is_finite()) {
        return Err(invalid(name, "each value must be finite"));
    }
    Ok(())
}

/// Checks reaction coefficient dimensions before their entries.
fn check_nu<T: Float>(species: usize, nu: &[T]) -> Result<(), Error> {
    if nu.len() != species {
        return Err(invalid("nu", "must have one value per species"));
    }
    finite("nu", nu)
}

/// Returns reaction entropy divided by `R`: `sum_j nu_j s_r_j(t)`.
/// # Usage
/// Signed coefficients match species; reactants are negative. Every species checks `t` in K.
/// # Errors
/// Checks `InvalidInput` `"nu"` (length, finiteness), then species errors in order at `t`.
/// # Examples
/// ```
/// use ricemath_combustion::{reaction::reaction_s_r, Nasa7};
/// assert_eq!(reaction_s_r::<f64, Nasa7<f64>>(&[], &[], 1000.0).unwrap(), 0.0);
/// ```
/// # See also
/// [`reaction_h_r`], [`reaction_cp_r`], and [`reaction_ln_kp`].
pub fn reaction_s_r<T: Float, S: Thermo<T>>(thermo: &[S], nu: &[T], t: T) -> Result<T, Error> {
    check_nu(thermo.len(), nu)?;
    let mut sum = T::ZERO;
    for (s, &v) in thermo.iter().zip(nu) {
        sum = sum + v * s.s_r(t)?;
    }
    Ok(sum)
}
/// Returns reaction heat capacity divided by `R`: `sum_j nu_j cp_r_j(t)`.
/// # Usage
/// Signed coefficients match species; reactants are negative. Every species checks `t` in K.
/// # Errors
/// Checks `InvalidInput` `"nu"` (length, finiteness), then species errors in order at `t`.
/// # Examples
/// ```
/// use ricemath_combustion::{reaction::reaction_cp_r, Nasa7};
/// assert_eq!(reaction_cp_r::<f64, Nasa7<f64>>(&[], &[], 1000.0).unwrap(), 0.0);
/// ```
/// # See also
/// [`reaction_h_r`] and [`reaction_s_r`].
pub fn reaction_cp_r<T: Float, S: Thermo<T>>(thermo: &[S], nu: &[T], t: T) -> Result<T, Error> {
    check_nu(thermo.len(), nu)?;
    let mut sum = T::ZERO;
    for (s, &v) in thermo.iter().zip(nu) {
        sum = sum + v * s.cp_r(t)?;
    }
    Ok(sum)
}
/// Returns `ln Kc = ln Kp - dn ln(R t / p_ref)`, where `dn = sum_j nu_j`.
/// # Usage
/// Finite signed coefficients match species; reactants are negative. `t` is in K.
/// Finite positive `p_ref` is the species reference pressure in Pa; `Kc` units are `(mol/m³)^dn`.
/// The result is the natural logarithm of its numerical value in those units.
/// # Errors
/// Checks `InvalidInput` `"nu"` for length and finite entries, then `"p_ref"` for
/// finite positive pressure, then species errors at `t` in order, even for zero coefficients.
/// # Examples
/// ```
/// use ricemath_combustion::{reaction::reaction_ln_kc, Nasa7};
/// assert_eq!(reaction_ln_kc::<f64, Nasa7<f64>>(&[], &[], 1000.0, 1e5).unwrap(), 0.0);
/// ```
/// # See also
/// [`reaction_ln_kp`] and [`reaction_s_r`].
pub fn reaction_ln_kc<T: Float, S: Thermo<T>>(
    thermo: &[S],
    nu: &[T],
    t: T,
    p_ref: T,
) -> Result<T, Error> {
    check_nu(thermo.len(), nu)?;
    crate::error::check_positive("p_ref", p_ref)?;
    let kp = reaction_ln_kp(thermo, nu, t)?;
    let dn = nu.iter().fold(T::ZERO, |sum, &v| sum + v);
    Ok(kp - dn * (T::from_f64(crate::thermo::GAS_CONSTANT) * t / p_ref).ln())
}

/// Computes an Arrhenius rate constant in logarithmic form.
///
/// # Usage
/// `a` is positive, `b` is the temperature exponent, `ea_r` is activation energy divided by
/// the gas constant in K, and `t` is temperature in K.
///
/// # Errors
/// Checks `a`, `b`, `ea_r`, and `t` in that order. A nonfinite result returns `InvalidInput`.
///
/// # Examples
/// ```
/// use ricemath_combustion::reaction::arrhenius_rate;
/// assert_eq!(arrhenius_rate(2.0_f64, 0.0, 0.0, 300.0)?, 2.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # See also
/// [`reverse_rate_constant`] and [`rate_of_progress`].
pub fn arrhenius_rate<T: Float>(a: T, b: T, ea_r: T, t: T) -> Result<T, Error> {
    crate::error::check_positive("a", a)?;
    crate::error::check_finite("b", b)?;
    crate::error::check_finite("ea_r", ea_r)?;
    crate::error::check_positive("t", t)?;
    let value = (a.ln() + b * t.ln() - ea_r / t).exp();
    if value.is_finite() {
        Ok(value)
    } else {
        Err(invalid("result", "must be finite"))
    }
}

/// Computes the reverse rate constant `kf / Kc` from `ln Kc`.
///
/// # Usage
/// `kf` is a nonnegative forward rate constant and `ln_kc` is the natural logarithm of the
/// concentration equilibrium constant.
///
/// # Errors
/// Checks nonnegative finite `kf`, then finite `ln_kc`; a nonfinite result returns `InvalidInput`.
///
/// # Examples
/// ```
/// use ricemath_combustion::reaction::reverse_rate_constant;
/// assert_eq!(reverse_rate_constant(2.0_f64, 0.0)?, 2.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # See also
/// [`arrhenius_rate`] and [`rate_of_progress`].
pub fn reverse_rate_constant<T: Float>(kf: T, ln_kc: T) -> Result<T, Error> {
    if !kf.is_finite() || kf < T::ZERO {
        return Err(invalid("kf", "must be finite and nonnegative"));
    }
    crate::error::check_finite("ln_kc", ln_kc)?;
    let value = kf * (-ln_kc).exp();
    if value.is_finite() {
        Ok(value)
    } else {
        Err(invalid("result", "must be finite"))
    }
}

/// Checks `k0`, `kinf` and `m`; returns `None` at `m = 0`, else `(kl, lg)`: the Lindemann rate
/// constant and `log10` of the reduced pressure `k0 m / kinf`.
fn falloff_base<T: Float>(k0: T, kinf: T, m: T) -> Result<Option<(T, T)>, Error> {
    crate::error::check_positive("k0", k0)?;
    crate::error::check_positive("kinf", kinf)?;
    if !m.is_finite() || m < T::ZERO {
        return Err(invalid("m", "must be finite and nonnegative"));
    }
    if m <= T::ZERO {
        return Ok(None);
    }
    // Logarithms, so that `k0 * m` cannot overflow.
    let ln_pr = k0.ln() + m.ln() - kinf.ln();
    let kl = kinf / (T::ONE + (-ln_pr).exp());
    Ok(Some((kl, ln_pr / T::from_f64(core::f64::consts::LN_10))))
}

fn finite_result<T: Float>(value: T) -> Result<T, Error> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(invalid("result", "must be finite"))
    }
}

/// Computes a falloff rate constant by the Lindemann form, `kinf Pr / (1 + Pr)`.
///
/// # Usage
/// `Pr = k0 m / kinf`. `kinf` is the high-pressure limit rate constant, in any unit `u`; `k0`
/// is the low-pressure limit rate constant in `u m³/mol`; `m` is the third-body concentration
/// in mol/m³. The result is in `u`. Valid for finite `k0 > 0`, `kinf > 0` and `m >= 0`; `m = 0`
/// gives 0. Evaluate `k0` and `kinf` at the temperature first, for example with
/// [`arrhenius_rate`]. There is no broadening factor: use [`falloff_rate_troe`] or
/// [`falloff_rate_sri`] when the parameters of one of those fits are known.
///
/// Citation: F. A. Lindemann (1922), Transactions of the Faraday Society (no source text was
/// read).
///
/// # Errors
/// Checks `k0`, `kinf`, `m` in that order ([`Error::InvalidInput`]); a nonfinite result is
/// `InvalidInput` `"result"`.
///
/// # Examples
/// ```
/// use ricemath_combustion::reaction::falloff_rate_lindemann;
/// assert_eq!(falloff_rate_lindemann(2.0_f64, 4.0, 2.0)?, 2.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # See also
/// [`falloff_rate_troe`] and [`falloff_rate_sri`].
pub fn falloff_rate_lindemann<T: Float>(k0: T, kinf: T, m: T) -> Result<T, Error> {
    match falloff_base(k0, kinf, m)? {
        Some((kl, _)) => finite_result(kl),
        None => Ok(T::ZERO),
    }
}

/// Computes a falloff rate constant with the Troe broadening factor.
///
/// # Usage
/// `k0`, `kinf`, `m` and the result are as in [`falloff_rate_lindemann`]; `t` is in K.
/// `p` is `[a, t3, t1]` (`a` dimensionless, `t3` and `t1` in K) and `t2` (K) is the optional
/// fourth parameter. Valid for finite `t`, `t3`, `t1 > 0`, finite `a` and `t2`, and a positive
/// center factor `f_cent = (1 - a) exp(-t/t3) + a exp(-t/t1) + exp(-t2/t)` (the last term only
/// with `t2`). With `x = log10 Pr + c`, `c = -0.4 - 0.67 log10 f_cent` and
/// `n = 0.75 - 1.27 log10 f_cent`:
/// `log10 F = log10 f_cent / (1 + (x / (n - 0.14 x))²)`, and the result is the Lindemann value
/// times `F`. The fit holds only in the range of the data behind the parameters.
///
/// Citation: R. G. Gilbert, K. Luther and J. Troe (1983), Berichte der Bunsengesellschaft für
/// physikalische Chemie (no source text was read).
///
/// # Errors
/// Checks `k0`, `kinf`, `m`, `t`, `a`, `t3`, `t1`, `t2` in that order, then `"f_cent"`
/// ([`Error::InvalidInput`]); a nonfinite result is `InvalidInput` `"result"`. With `m = 0`
/// the result is 0 after these checks.
///
/// # Examples
/// ```
/// use ricemath_combustion::reaction::falloff_rate_troe;
/// let k = falloff_rate_troe(1.5e3_f64, 2.0e6, 40.0, 1000.0, [0.6, 100.0, 2000.0], None)?;
/// assert!(k > 0.0 && k < 2.0e6);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # See also
/// [`falloff_rate_lindemann`] and [`falloff_rate_sri`].
pub fn falloff_rate_troe<T: Float>(
    k0: T,
    kinf: T,
    m: T,
    t: T,
    p: [T; 3],
    t2: Option<T>,
) -> Result<T, Error> {
    let base = falloff_base(k0, kinf, m)?;
    let [a, t3, t1] = p;
    crate::error::check_positive("t", t)?;
    crate::error::check_finite("a", a)?;
    crate::error::check_positive("t3", t3)?;
    crate::error::check_positive("t1", t1)?;
    let mut f_cent = (T::ONE - a) * (-t / t3).exp() + a * (-t / t1).exp();
    if let Some(t2) = t2 {
        crate::error::check_finite("t2", t2)?;
        f_cent = f_cent + (-t2 / t).exp();
    }
    if !f_cent.is_finite() || f_cent <= T::ZERO {
        return Err(invalid("f_cent", "must be finite and greater than 0"));
    }
    let Some((kl, lg_pr)) = base else {
        return Ok(T::ZERO);
    };
    let ln_10 = T::from_f64(core::f64::consts::LN_10);
    let lg_fc = f_cent.ln() / ln_10;
    let x = lg_pr - T::from_f64(0.4) - T::from_f64(0.67) * lg_fc;
    let n = T::from_f64(0.75) - T::from_f64(1.27) * lg_fc;
    let f1 = x / (n - T::from_f64(0.14) * x);
    finite_result(kl * (f_cent.ln() / (T::ONE + f1 * f1)).exp())
}

/// Computes a falloff rate constant with the SRI broadening factor.
///
/// # Usage
/// `k0`, `kinf`, `m` and the result are as in [`falloff_rate_lindemann`]; `t` is in K.
/// `p` is `[a, b, c, d, e]`: `a` dimensionless, `b` and `c` in K, `d` and `e` dimensionless
/// fit constants (use `d = 1`, `e = 0` for the three-parameter form). Valid for finite
/// `t`, `c`, `d > 0`, finite `a`, `b`, `e`, and a positive `base = a exp(-b/t) + exp(-t/c)`.
/// With `x = 1 / (1 + (log10 Pr)²)`: `F = d base^x t^e`, and the result is the Lindemann value
/// times `F`. The fit holds only in the range of the data behind the parameters.
///
/// Citation: P. H. Stewart, C. W. Larson and D. M. Golden (1989), Combustion and Flame (no
/// source text was read).
///
/// # Errors
/// Checks `k0`, `kinf`, `m`, `t`, `a`, `b`, `c`, `d`, `e` in that order, then `"base"`
/// ([`Error::InvalidInput`]); a nonfinite result is `InvalidInput` `"result"`. With `m = 0`
/// the result is 0 after these checks.
///
/// # Examples
/// ```
/// use ricemath_combustion::reaction::falloff_rate_sri;
/// let k = falloff_rate_sri(1.5e3_f64, 2.0e6, 40.0, 1000.0, [0.54, 201.0, 1024.0, 1.0, 0.0])?;
/// assert!(k > 0.0 && k < 2.0e6);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # See also
/// [`falloff_rate_lindemann`] and [`falloff_rate_troe`].
pub fn falloff_rate_sri<T: Float>(k0: T, kinf: T, m: T, t: T, p: [T; 5]) -> Result<T, Error> {
    let falloff = falloff_base(k0, kinf, m)?;
    let [a, b, c, d, e] = p;
    crate::error::check_positive("t", t)?;
    crate::error::check_finite("a", a)?;
    crate::error::check_finite("b", b)?;
    crate::error::check_positive("c", c)?;
    crate::error::check_positive("d", d)?;
    crate::error::check_finite("e", e)?;
    let base = a * (-b / t).exp() + (-t / c).exp();
    if !base.is_finite() || base <= T::ZERO {
        return Err(invalid("base", "must be finite and greater than 0"));
    }
    let Some((kl, lg_pr)) = falloff else {
        return Ok(T::ZERO);
    };
    let x = T::ONE / (T::ONE + lg_pr * lg_pr);
    let ln_f = d.ln() + x * base.ln() + e * t.ln();
    finite_result(kl * ln_f.exp())
}

/// Computes forward minus reverse mass-action rate of progress.
///
/// # Usage
/// `conc` contains nonnegative concentrations, and `nu` has one signed coefficient per
/// concentration, negative for reactants and positive for products.
///
/// # Errors
/// Checks `kf`, `kr`, concentration length and values, then `nu` length and finiteness. A
/// nonfinite result returns `InvalidInput`.
///
/// # Examples
/// ```
/// use ricemath_combustion::reaction::rate_of_progress;
/// assert_eq!(rate_of_progress(2.0_f64, 1.0, &[3.0, 2.0], &[-1.0, 1.0])?, 4.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # See also
/// [`arrhenius_rate`] and [`reverse_rate_constant`].
pub fn rate_of_progress<T: Float>(kf: T, kr: T, conc: &[T], nu: &[T]) -> Result<T, Error> {
    if !kf.is_finite() || kf < T::ZERO {
        return Err(invalid("kf", "must be finite and nonnegative"));
    }
    if !kr.is_finite() || kr < T::ZERO {
        return Err(invalid("kr", "must be finite and nonnegative"));
    }
    if conc.len() != nu.len() {
        return Err(invalid("conc", "must match nu length"));
    }
    for &c in conc {
        if !c.is_finite() || c < T::ZERO {
            return Err(invalid("conc", "must be finite and nonnegative"));
        }
    }
    check_nu(nu.len(), nu)?;
    let mut forward = kf;
    let mut reverse = kr;
    for (&c, &v) in conc.iter().zip(nu) {
        if v < T::ZERO {
            forward = forward * c.powf(-v);
        }
        if v > T::ZERO {
            reverse = reverse * c.powf(v);
        }
    }
    let value = forward - reverse;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(invalid("result", "must be finite"))
    }
}
