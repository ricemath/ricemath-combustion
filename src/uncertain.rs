//! Numbers with an uncertainty: the types and the engine of the `_u` and `_propagate` functions.
//!
//! A caller who wants no uncertainty never uses this module. The plain functions do not change.
//! A `_u` function takes one [`Measured`] for each real input, in the order of the plain
//! function, and gives the plain value with a standard deviation. A `_propagate` function takes
//! arrays of values and standard deviations and an optional correlation matrix, and gives the
//! full gradient too.
//!
//! The derivatives are exact (forward mode, written for each formula). The variance is
//! `sum_ij g_i g_j u_i u_j r_ij`. The value of a result has the bits of the plain result. The
//! module needs no allocation and no dependency other than `libm`.

use crate::Float;
use core::fmt;
use core::ops::{Add, Div, Mul, Neg, Sub};

pub(crate) mod falloff;
pub(crate) mod reaction;
pub(crate) mod rocket;
pub(crate) mod shocks;

/// A real number with a standard deviation (zero for an exact number).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// Makes a measured number. The value is not checked: the function that gets it checks the
    /// range, as the plain call does.
    ///
    /// # Usage
    ///
    /// Use this to build, read or check a measured number for the uncertain calls.
    ///
    /// # Errors
    /// `BadStdDev` when `std_dev` is negative, infinite or NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_combustion::uncertain::Measured;
    /// let t = Measured::new(300.0_f64, 2.0)?;
    /// assert_eq!(t.std_dev(), 2.0);
    /// # Ok::<(), ricemath_combustion::uncertain::UncertainError>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measurednew`.
    /// - Status: complete.
    ///
    /// # See also
    ///
    /// [`Uncertain`].
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// Makes an exact number (standard deviation 0).
    ///
    /// # Usage
    ///
    /// Use this to build, read or check a measured number for the uncertain calls.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_combustion::uncertain::Measured;
    /// let t = Measured::exact(300.0_f64);
    /// assert_eq!(t.value(), 300.0);
    /// assert_eq!(t.std_dev(), 0.0);
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measured-accessors`.
    /// - Status: complete.
    ///
    /// # See also
    ///
    /// [`Uncertain`].
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The nominal value.
    ///
    /// # Usage
    ///
    /// Use this to build, read or check a measured number for the uncertain calls.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_combustion::uncertain::Measured;
    /// let t = Measured::exact(300.0_f64);
    /// assert_eq!(t.value(), 300.0);
    /// assert_eq!(t.std_dev(), 0.0);
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measured-accessors`.
    /// - Status: complete.
    ///
    /// # See also
    ///
    /// [`Uncertain`].
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Use this to build, read or check a measured number for the uncertain calls.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_combustion::uncertain::Measured;
    /// let t = Measured::exact(300.0_f64);
    /// assert_eq!(t.value(), 300.0);
    /// assert_eq!(t.std_dev(), 0.0);
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measured-accessors`.
    /// - Status: complete.
    ///
    /// # See also
    ///
    /// [`Uncertain`].
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value plus or minus 2 standard deviations leaves the range of an input.
    NearLimit,
}

/// A warning on a result: the result is complete, but a caller should look at it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "near_limit: {}", self.input)
    }
}

/// A result with its standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value (the bits of the plain result).
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        match self.warning {
            Some(w) => write!(f, " (warning: {w})"),
            None => Ok(()),
        }
    }
}

/// An output that has no correct standard deviation, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// Why an uncertain call gave no result.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN (`input` is empty when unknown).
    BadStdDev {
        /// The name of the input.
        input: &'static str,
    },
    /// The correlation matrix is not symmetric, has a diagonal other than 1, or is not
    /// positive semidefinite.
    BadCorrelation {
        /// Why.
        reason: &'static str,
    },
    /// The only output (or each output) is unavailable.
    Unavailable(Unavailable),
    /// The plain call gave an error.
    Plain(crate::Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for UncertainError {}

impl core::error::Error for Unavailable {}

impl From<crate::Error> for UncertainError {
    fn from(e: crate::Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` function with one output: the output and the full gradient
/// (the partial derivative of every input, also of an exact input).
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The partial derivatives, in the order of the inputs.
    pub gradient: [T; N],
}

/// One output of a `_propagate` function with more outputs.
pub type PropagatedField<T, const N: usize> = Result<Propagated<T, N>, Unavailable>;

macro_rules! result_struct {
    ($(#[$m:meta])* $name:ident { $($(#[$fm:meta])* $field:ident),+ }) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq)]
        #[must_use]
        pub struct $name<T> {
            $($(#[$fm])* pub $field: Field<T>,)+
        }
    };
}

result_struct!(
    /// The outputs of `reflected_shock_u`.
    ReflectedShockU {
        /// Mach number of the incident shock in the frame of the reflected shock.
        mach_reflected,
        /// Pressure ratio p5/p2.
        pressure_ratio,
        /// Density ratio.
        density_ratio,
        /// Temperature ratio.
        temperature_ratio
    }
);
result_struct!(
    /// The outputs of `cj_detonation_u`.
    CjDetonationU {
        /// Detonation Mach number.
        mach,
        /// Pressure ratio p2/p1.
        pressure_ratio,
        /// Density ratio.
        density_ratio,
        /// Temperature ratio.
        temperature_ratio
    }
);
result_struct!(
    /// The outputs of `normal_shock_u`.
    NormalShockU {
        /// Mach number downstream.
        mach_downstream,
        /// Pressure ratio.
        pressure_ratio,
        /// Density ratio.
        density_ratio,
        /// Temperature ratio.
        temperature_ratio,
        /// Stagnation pressure ratio.
        stagnation_pressure_ratio
    }
);

// ---------------------------------------------------------------------------------------
// Forward-mode derivatives (crate private).

/// A value with its partial derivatives.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Dual<const N: usize> {
    pub(crate) v: f64,
    pub(crate) g: [f64; N],
}

impl<const N: usize> Dual<N> {
    pub(crate) fn cst(v: f64) -> Self {
        Self { v, g: [0.0; N] }
    }

    pub(crate) fn var(v: f64, index: usize) -> Self {
        let mut g = [0.0; N];
        if let Some(slot) = g.get_mut(index) {
            *slot = 1.0;
        }
        Self { v, g }
    }

    /// Chain rule: value `v` and derivative `d` with respect to `self`.
    fn chain(self, v: f64, d: f64) -> Self {
        let mut g = self.g;
        for x in &mut g {
            // A zero derivative of the argument stays zero even when `d` is infinite.
            *x = if *x == 0.0 { 0.0 } else { *x * d };
        }
        Self { v, g }
    }

    pub(crate) fn sqrt(self) -> Self {
        let r = libm::sqrt(self.v);
        self.chain(r, 0.5 / r)
    }

    pub(crate) fn ln(self) -> Self {
        self.chain(libm::log(self.v), 1.0 / self.v)
    }

    pub(crate) fn exp(self) -> Self {
        let e = libm::exp(self.v);
        self.chain(e, e)
    }

    pub(crate) fn ln_1p(self) -> Self {
        self.chain(libm::log1p(self.v), 1.0 / (1.0 + self.v))
    }

    pub(crate) fn exp_m1(self) -> Self {
        self.chain(libm::expm1(self.v), libm::exp(self.v))
    }

    fn zip(self, o: Self, v: f64, dself: f64, doth: f64) -> Self {
        let mut g = [0.0; N];
        for ((x, a), b) in g.iter_mut().zip(self.g).zip(o.g) {
            let ta = if a == 0.0 { 0.0 } else { a * dself };
            let tb = if b == 0.0 { 0.0 } else { b * doth };
            *x = ta + tb;
        }
        Self { v, g }
    }
}

impl<const N: usize> Add for Dual<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        self.zip(o, self.v + o.v, 1.0, 1.0)
    }
}
impl<const N: usize> Sub for Dual<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        self.zip(o, self.v - o.v, 1.0, -1.0)
    }
}
impl<const N: usize> Mul for Dual<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        self.zip(o, self.v * o.v, o.v, self.v)
    }
}
impl<const N: usize> Div for Dual<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let q = self.v / o.v;
        self.zip(o, q, 1.0 / o.v, -q / o.v)
    }
}
impl<const N: usize> Neg for Dual<N> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::cst(0.0) - self
    }
}
macro_rules! scalar_ops {
    ($($tr:ident $f:ident),+) => {$(
        impl<const N: usize> $tr<f64> for Dual<N> {
            type Output = Self;
            fn $f(self, o: f64) -> Self { $tr::$f(self, Self::cst(o)) }
        }
        impl<const N: usize> $tr<Dual<N>> for f64 {
            type Output = Dual<N>;
            fn $f(self, o: Dual<N>) -> Dual<N> { $tr::$f(Dual::cst(self), o) }
        }
    )+};
}
scalar_ops!(Add add, Sub sub, Mul mul, Div div);

// ---------------------------------------------------------------------------------------
// The engine.

/// The range of one input.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Limit {
    pub(crate) name: &'static str,
    pub(crate) lo: f64,
    pub(crate) lo_open: bool,
    pub(crate) hi: f64,
    pub(crate) no_slope: &'static str,
}

/// Makes a [`Limit`]: name, lower bound, lower bound excluded, upper bound.
macro_rules! limit {
    ($name:literal, $lo:expr, $open:expr, $hi:expr) => {
        $crate::uncertain::Limit {
            name: $name,
            lo: $lo,
            lo_open: $open,
            hi: $hi,
            no_slope: concat!("no finite slope with respect to ", $name),
        }
    };
}
pub(crate) use limit;

pub(crate) const INF: f64 = f64::INFINITY;

struct Raw<const N: usize> {
    std: f64,
    grad: [f64; N],
}

fn at<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i).and_then(|r| r.get(j)).copied().unwrap_or(f64::NAN)
}

fn check_corr<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    for (i, row) in r.iter().enumerate() {
        for (j, &x) in row.iter().enumerate() {
            if !(x.is_finite() && x.abs() <= 1.0 + 1e-12) {
                return bad("has an entry outside -1 to 1");
            }
            if (x - at(r, j, i)).abs() > 1e-12 {
                return bad("is not symmetric");
            }
            if i == j && (x - 1.0).abs() > 1e-12 {
                return bad("has a diagonal other than 1");
            }
        }
    }
    // Cholesky with a tolerance: semidefinite is allowed.
    let mut l = [[0.0_f64; N]; N];
    for i in 0..N {
        for j in 0..=i {
            let mut s = at(r, i, j);
            for k in 0..j {
                s -= at(&l, i, k) * at(&l, j, k);
            }
            let d = at(&l, j, j);
            let slot = l.get_mut(i).and_then(|c| c.get_mut(j));
            if i == j {
                if s < -1e-9 {
                    return bad("is not positive semidefinite");
                }
                if let Some(x) = slot {
                    *x = if s > 1e-12 { libm::sqrt(s) } else { 0.0 };
                }
            } else if d > 0.0 {
                if let Some(x) = slot {
                    *x = s / d;
                }
            } else if s.abs() > 1e-9 {
                return bad("is not positive semidefinite");
            }
        }
    }
    Ok(())
}

fn near_limit<const N: usize>(x: &[f64; N], sd: &[f64; N], limits: &[Limit; N]) -> Option<Warning> {
    for ((&v, &u), lim) in x.iter().zip(sd).zip(limits) {
        let low = v - 2.0 * u;
        let high = v + 2.0 * u;
        let out_low = if lim.lo_open {
            low <= lim.lo
        } else {
            low < lim.lo
        };
        if out_low || high > lim.hi {
            return Some(Warning {
                kind: WarningKind::NearLimit,
                input: lim.name,
            });
        }
    }
    None
}

type Evaluated<const N: usize, const M: usize> =
    ([Result<Raw<N>, Unavailable>; M], Option<Warning>);

/// Calculates the standard deviation and the gradient of each output.
/// `strict` (the `_propagate` forms) gives an output as unavailable when any derivative is not
/// finite; the `_u` forms look only at the inputs with a standard deviation above 0.
fn evaluate<const N: usize, const M: usize>(
    x: [f64; N],
    sd: [f64; N],
    limits: &[Limit; N],
    corr: Option<&[[f64; N]; N]>,
    strict: bool,
    f: &dyn Fn(&[Dual<N>; N]) -> [Dual<N>; M],
) -> Result<Evaluated<N, M>, UncertainError> {
    for (&u, lim) in sd.iter().zip(limits) {
        if !(u.is_finite() && u >= 0.0) {
            return Err(UncertainError::BadStdDev { input: lim.name });
        }
    }
    if let Some(r) = corr {
        check_corr(r)?;
    }
    let warning = near_limit(&x, &sd, limits);
    let mut inputs = [Dual::cst(0.0); N];
    for (i, (slot, &v)) in inputs.iter_mut().zip(&x).enumerate() {
        *slot = Dual::var(v, i);
    }
    let outs = f(&inputs);
    let one = |out: &Dual<N>| -> Result<Raw<N>, Unavailable> {
        for ((&g, &u), lim) in out.g.iter().zip(&sd).zip(limits) {
            if !g.is_finite() && (strict || u > 0.0) {
                return Err(Unavailable {
                    reason: lim.no_slope,
                });
            }
        }
        let mut var = 0.0;
        for (i, (&gi, &ui)) in out.g.iter().zip(&sd).enumerate() {
            if ui == 0.0 {
                continue;
            }
            for (j, (&gj, &uj)) in out.g.iter().zip(&sd).enumerate() {
                if uj == 0.0 {
                    continue;
                }
                let r = if i == j {
                    1.0
                } else {
                    corr.map_or(0.0, |c| at(c, i, j))
                };
                var += gi * gj * ui * uj * r;
            }
        }
        let std = libm::sqrt(var.max(0.0));
        if !std.is_finite() {
            return Err(Unavailable {
                reason: "the standard deviation is not finite",
            });
        }
        Ok(Raw { std, grad: out.g })
    };
    let mut results: [Result<Raw<N>, Unavailable>; M] = core::array::from_fn(|_| {
        Err(Unavailable {
            reason: "not calculated",
        })
    });
    for (slot, out) in results.iter_mut().zip(&outs) {
        *slot = one(out);
    }
    Ok((results, warning))
}

fn split<T: Float, const N: usize>(x: &[Measured<T>; N]) -> ([f64; N], [f64; N]) {
    let mut v = [0.0; N];
    let mut s = [0.0; N];
    for ((a, b), m) in v.iter_mut().zip(s.iter_mut()).zip(x) {
        *a = m.value.to_f64();
        *b = m.std_dev.to_f64();
    }
    (v, s)
}

fn to_t<T: Float, const N: usize>(g: [f64; N]) -> [T; N] {
    let mut out = [T::ZERO; N];
    for (o, x) in out.iter_mut().zip(g) {
        *o = T::from_f64(x);
    }
    out
}

/// The `_u` form: the plain `values` and the inputs.
pub(crate) fn run_u<T: Float, const N: usize, const M: usize>(
    values: [T; M],
    x: &[Measured<T>; N],
    limits: &[Limit; N],
    f: &dyn Fn(&[Dual<N>; N]) -> [Dual<N>; M],
) -> Result<[Field<T>; M], UncertainError> {
    let (v, s) = split(x);
    let (raw, warning) = evaluate(v, s, limits, None, false, f)?;
    let mut it = values.into_iter();
    Ok(raw.map(|r| {
        let value = it.next().unwrap_or(T::ZERO);
        r.map(|r| Uncertain {
            value,
            std_dev: T::from_f64(r.std),
            warning,
        })
    }))
}

/// The `_u` form with one output.
pub(crate) fn run_u1<T: Float, const N: usize>(
    value: T,
    x: &[Measured<T>; N],
    limits: &[Limit; N],
    f: &dyn Fn(&[Dual<N>; N]) -> Dual<N>,
) -> Result<Uncertain<T>, UncertainError> {
    let [out] = run_u([value], x, limits, &|d| [f(d)])?;
    out.map_err(UncertainError::Unavailable)
}

/// The `_propagate` form.
pub(crate) fn run_p<T: Float, const N: usize, const M: usize>(
    values: [T; M],
    x: [T; N],
    sd: [T; N],
    corr: Option<&[[T; N]; N]>,
    limits: &[Limit; N],
    f: &dyn Fn(&[Dual<N>; N]) -> [Dual<N>; M],
) -> Result<[PropagatedField<T, N>; M], UncertainError> {
    let xv = x.map(Float::to_f64);
    let sv = sd.map(Float::to_f64);
    let cv = corr.map(|c| c.map(|row| row.map(Float::to_f64)));
    let (raw, warning) = evaluate(xv, sv, limits, cv.as_ref(), true, f)?;
    let mut it = values.into_iter();
    Ok(raw.map(|r| {
        let value = it.next().unwrap_or(T::ZERO);
        r.map(|r| Propagated {
            output: Uncertain {
                value,
                std_dev: T::from_f64(r.std),
                warning,
            },
            gradient: to_t(r.grad),
        })
    }))
}

/// The `_propagate` form with one output.
pub(crate) fn run_p1<T: Float, const N: usize>(
    value: T,
    x: [T; N],
    sd: [T; N],
    corr: Option<&[[T; N]; N]>,
    limits: &[Limit; N],
    f: &dyn Fn(&[Dual<N>; N]) -> Dual<N>,
) -> Result<Propagated<T, N>, UncertainError> {
    let [out] = run_p([value], x, sd, corr, limits, &|d| [f(d)])?;
    out.map_err(UncertainError::Unavailable)
}
