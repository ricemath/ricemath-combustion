//! The functions of the crate module `falloff`, in the f64 and f32 forms of the ctypes layer.
//!
//! Each one releases the GIL around the math and raises through [`crate::call::raise`].
//! The parameter lists are the C lists, including `out`, so a bad input gets the same status.

use pyo3::prelude::*;
use ricemath_combustion::falloff;

use crate::call::{narrow, raise, raise_kind};

/// The C parameter names of `falloff_rate_lindemann`.
const LINDEMANN: &[&[&str]] = &[&["k0"], &["kinf"], &["m"], &["out"]];

/// The C parameter names of `falloff_rate_troe`.
const TROE: &[&[&str]] = &[
    &["k0"],
    &["kinf"],
    &["m"],
    &["t"],
    &["a"],
    &["t3"],
    &["t1"],
    &["t2"],
    &["has_t2"],
    &["out"],
];

/// The C parameter names of `falloff_rate_sri`.
const SRI: &[&[&str]] = &[
    &["k0"],
    &["kinf"],
    &["m"],
    &["t"],
    &["a"],
    &["b"],
    &["c"],
    &["d"],
    &["e"],
    &["out"],
];

/// A wrapper of a scalar function in the f64 and f32 forms. `$c` holds the C parameter names,
/// for the status position.
macro_rules! scalar {
    ($doc:literal, $f64:ident, $f32:ident, $call:path, ($($p:ident),*), $c:expr) => {
        #[doc = $doc]
        ///
        /// # Errors
        ///
        /// The class of the ctypes layer for the same input.
        #[pyfunction]
        #[pyo3(signature = ($($p),*))]
        pub fn $f64(py: Python<'_>, $($p: f64),*) -> PyResult<f64> {
            py.detach(|| $call($($p),*)).map_err(|err| raise(py, &err, $c))
        }

        #[doc = $doc]
        /// The f32 form: inputs round to f32 as a ctypes `c_float` does.
        ///
        /// # Errors
        ///
        /// The class of the ctypes layer for the same input.
        #[pyfunction]
        #[pyo3(signature = ($($p),*))]
        pub fn $f32(py: Python<'_>, $($p: f64),*) -> PyResult<f64> {
            $(let $p = narrow($p);)*
            py.detach(|| $call($($p),*))
                .map(f64::from)
                .map_err(|err| raise(py, &err, $c))
        }
    };
}

scalar!(
    "Lindemann falloff rate constant.",
    falloff_rate_lindemann,
    falloff_rate_lindemann_f32,
    falloff::falloff_rate_lindemann,
    (k0, kinf, m),
    LINDEMANN
);

/// `has_t2` as the C library reads it: 0 or 1, else `InvalidInput`, before the other checks.
fn flag(py: Python<'_>, has_t2: i32) -> PyResult<bool> {
    match has_t2 {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(raise_kind(
            py,
            1,
            ("has_t2", "must be 0 or 1", None),
            TROE,
        )),
    }
}

/// Troe falloff rate constant. `has_t2` is 0 or 1; `t2` is read only when it is 1.
///
/// # Errors
///
/// The class of the ctypes layer for the same input.
#[expect(
    clippy::too_many_arguments,
    reason = "the C function lists each Troe parameter"
)]
#[pyfunction]
#[pyo3(signature = (k0, kinf, m, t, a, t3, t1, t2, has_t2))]
pub fn falloff_rate_troe(
    py: Python<'_>,
    k0: f64,
    kinf: f64,
    m: f64,
    t: f64,
    a: f64,
    t3: f64,
    t1: f64,
    t2: f64,
    has_t2: i32,
) -> PyResult<f64> {
    let present = flag(py, has_t2)?;
    let fourth = present.then_some(t2);
    py.detach(|| falloff::falloff_rate_troe(k0, kinf, m, t, [a, t3, t1], fourth))
        .map_err(|err| raise(py, &err, TROE))
}

/// Troe falloff rate constant. The f32 form: inputs round to f32 as a ctypes `c_float` does.
///
/// # Errors
///
/// The class of the ctypes layer for the same input.
#[expect(
    clippy::too_many_arguments,
    reason = "the C function lists each Troe parameter"
)]
#[pyfunction]
#[pyo3(signature = (k0, kinf, m, t, a, t3, t1, t2, has_t2))]
pub fn falloff_rate_troe_f32(
    py: Python<'_>,
    k0: f64,
    kinf: f64,
    m: f64,
    t: f64,
    a: f64,
    t3: f64,
    t1: f64,
    t2: f64,
    has_t2: i32,
) -> PyResult<f64> {
    let present = flag(py, has_t2)?;
    let (k0, kinf, m, t, a, t3, t1, t2) = (
        narrow(k0),
        narrow(kinf),
        narrow(m),
        narrow(t),
        narrow(a),
        narrow(t3),
        narrow(t1),
        narrow(t2),
    );
    let fourth = present.then_some(t2);
    py.detach(|| falloff::falloff_rate_troe(k0, kinf, m, t, [a, t3, t1], fourth))
        .map(f64::from)
        .map_err(|err| raise(py, &err, TROE))
}

/// SRI falloff rate constant.
///
/// # Errors
///
/// The class of the ctypes layer for the same input.
#[expect(
    clippy::too_many_arguments,
    reason = "the C function lists each SRI parameter"
)]
#[pyfunction]
#[pyo3(signature = (k0, kinf, m, t, a, b, c, d, e))]
pub fn falloff_rate_sri(
    py: Python<'_>,
    k0: f64,
    kinf: f64,
    m: f64,
    t: f64,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
) -> PyResult<f64> {
    py.detach(|| falloff::falloff_rate_sri(k0, kinf, m, t, [a, b, c, d, e]))
        .map_err(|err| raise(py, &err, SRI))
}

/// SRI falloff rate constant. The f32 form: inputs round to f32 as a ctypes `c_float` does.
///
/// # Errors
///
/// The class of the ctypes layer for the same input.
#[expect(
    clippy::too_many_arguments,
    reason = "the C function lists each SRI parameter"
)]
#[pyfunction]
#[pyo3(signature = (k0, kinf, m, t, a, b, c, d, e))]
pub fn falloff_rate_sri_f32(
    py: Python<'_>,
    k0: f64,
    kinf: f64,
    m: f64,
    t: f64,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
) -> PyResult<f64> {
    let (k0, kinf, m, t, a, b, c, d, e) = (
        narrow(k0),
        narrow(kinf),
        narrow(m),
        narrow(t),
        narrow(a),
        narrow(b),
        narrow(c),
        narrow(d),
        narrow(e),
    );
    py.detach(|| falloff::falloff_rate_sri(k0, kinf, m, t, [a, b, c, d, e]))
        .map(f64::from)
        .map_err(|err| raise(py, &err, SRI))
}

/// Adds the functions of this source module to the module.
///
/// # Errors
///
/// A Python error of the module.
pub fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(falloff_rate_lindemann, module)?)?;
    module.add_function(wrap_pyfunction!(falloff_rate_lindemann_f32, module)?)?;
    module.add_function(wrap_pyfunction!(falloff_rate_troe, module)?)?;
    module.add_function(wrap_pyfunction!(falloff_rate_troe_f32, module)?)?;
    module.add_function(wrap_pyfunction!(falloff_rate_sri, module)?)?;
    module.add_function(wrap_pyfunction!(falloff_rate_sri_f32, module)?)
}
