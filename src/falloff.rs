//! Pressure-dependent falloff rate constants: Lindemann, Troe and SRI.
//! The contract is in `spec/falloff.yaml`. The caller gives all rate parameters.

use crate::error::{Error, invalid};
use crate::float::Float;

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
    crate::error::check_finite("result", value).map(|()| value)
}

/// Computes a falloff rate constant by the Lindemann form, `kinf Pr / (1 + Pr)`.
///
/// # Usage
/// `Pr = k0 m / kinf`. `kinf` is the high-pressure limit rate constant, in any unit `u`; `k0`
/// is the low-pressure limit rate constant in `u m³/mol`; `m` is the third-body concentration
/// in mol/m³. The result is in `u`. Valid for finite `k0 > 0`, `kinf > 0` and `m >= 0`; `m = 0`
/// gives 0. Evaluate `k0` and `kinf` at the temperature first, for example with
/// [`crate::reaction::arrhenius_rate`]. There is no broadening factor: use [`falloff_rate_troe`] or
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
/// use ricemath_combustion::falloff::falloff_rate_lindemann;
/// assert_eq!(falloff_rate_lindemann(2.0_f64, 4.0, 2.0)?, 2.0);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # References
///
/// - Lindemann, F. A. (1922), missing; read: none.
/// - Method: `docs/methods/falloff.md#falloff_rate_lindemann`.
/// - Status: gap. source not read; only named.
///
/// # See also
/// [`falloff_rate_troe`] and [`falloff_rate_sri`].
pub fn falloff_rate_lindemann<T: Float>(k0: T, kinf: T, m: T) -> Result<T, Error> {
    falloff_base(k0, kinf, m)?.map_or(Ok(T::ZERO), |(kl, _)| finite_result(kl))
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
/// use ricemath_combustion::falloff::falloff_rate_troe;
/// let k = falloff_rate_troe(1.5e3_f64, 2.0e6, 40.0, 1000.0, [0.6, 100.0, 2000.0], None)?;
/// assert!(k > 0.0 && k < 2.0e6);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # References
///
/// - Gilbert, R. G. (1983), missing; read: none.
/// - Method: `docs/methods/falloff.md#falloff_rate_troe`.
/// - Status: gap. source not read; only named.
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
    let lg_fc = f_cent.ln() / T::from_f64(core::f64::consts::LN_10);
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
/// use ricemath_combustion::falloff::falloff_rate_sri;
/// let k = falloff_rate_sri(1.5e3_f64, 2.0e6, 40.0, 1000.0, [0.54, 201.0, 1024.0, 1.0, 0.0])?;
/// assert!(k > 0.0 && k < 2.0e6);
/// # Ok::<(), ricemath_combustion::Error>(())
/// ```
///
/// # References
///
/// - Stewart, P. H. (1989), missing; read: none.
/// - Method: `docs/methods/falloff.md#falloff_rate_sri`.
/// - Status: gap. source not read; only named.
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

pub use crate::uncertain::falloff::{
    falloff_rate_lindemann_propagate, falloff_rate_lindemann_u, falloff_rate_sri_propagate,
    falloff_rate_sri_u, falloff_rate_troe_propagate, falloff_rate_troe_u,
};

#[rustfmt::skip]
#[path = "generated/falloff.rs"]
mod forms;
pub use forms::*;
