//! Shared parts of the function wrappers: the raise of a crate error, slice input through the
//! buffer protocol, the write back of a mutable slice and the result classes.
//!
//! A crate error raises the class that the ctypes layer raises for the same C status. The status,
//! the field, the reason and the present numeric fields are those that the C library writes
//! (`capi/src/lib.rs`, `fault_of` and `positioned`), so the message is the same too.

use pyo3::buffer::PyBuffer;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PySlice};
use ricemath_combustion::Error;

use crate::errors::status_of;

/// The C names of the status kinds 0 to 8 (the C function `rm_combustion_error_kind_name`).
const KIND_NAMES: [&str; 9] = [
    "ok",
    "invalid_input",
    "out_of_range",
    "no_solution",
    "no_convergence",
    "singular",
    "null_pointer",
    "panic",
    "unknown_error",
];

/// The Python source of the result classes; they have the names and fields of the ctypes layer
/// (`python/pyrmathcombustion/_functions.py`, `RESULTS`).
const SOURCE: &core::ffi::CStr = cr#"
from dataclasses import make_dataclass as _make

for _name, _fields in (
    ("Equilibrium", "t n_total iterations:int"),
    ("Detonation", "mach p_ratio rho_ratio t_ratio"),
    ("Rocket", "t_chamber t_throat pt_pc t_exit velocity_exit area_ratio cstar cf isp_vacuum"),
    ("Shock", "mach p_ratio rho_ratio t_ratio p0_ratio"),
):
    _spec = [
        (_f.split(":")[0], int if _f.endswith(":int") else float) for _f in _fields.split()
    ]
    globals()[_name] = _make(_name, _spec, frozen=True, namespace={"__module__": __name__})
del _make, _name, _fields, _spec
"#;

/// Adds the result classes to the module.
///
/// # Errors
///
/// A Python error of the class source.
pub fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.py().run(SOURCE, Some(&module.dict()), None)
}

/// The C status of a kind and a field: the position of the first C parameter that has the field
/// name is in the high bits (as `positioned` in the C library).
fn positioned(kind: i32, field: &str, params: &[&[&str]]) -> i32 {
    params
        .iter()
        .position(|names| names.contains(&field))
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1)?.checked_mul(256)?.checked_add(kind))
        .unwrap_or(kind)
}

/// The Python exception for a C status kind, a field, a reason and the C parameter names.
#[must_use]
pub fn raise_kind(
    py: Python<'_>,
    kind: i32,
    (field, reason, index): (&str, &str, Option<u64>),
    params: &[&[&str]],
) -> PyErr {
    let status = positioned(kind, field, params);
    let kind_name = usize::try_from(kind)
        .ok()
        .and_then(|k| KIND_NAMES.get(k))
        .copied()
        .unwrap_or("unknown");
    let build = || -> PyResult<PyErr> {
        // `RAISES` is the table that `pyrmathcombustion/__init__.py` sets (subclasses of the ctypes
        // classes too); without it the module raises the classes of its own `ERRORS` table.
        let module = py.import("pyrmathcombustion._native_pyo3")?;
        let errors = match module.getattr("RAISES") {
            Ok(table) => table,
            Err(_) => module.getattr("ERRORS")?,
        };
        let class = errors.get_item(crate::errors::class_for_status(status).status)?;
        let present = PyDict::new(py);
        if let Some(index) = index {
            present.set_item("index", index)?;
        }
        let value = class.call((status, kind_name, field, reason), Some(&present))?;
        Ok(PyErr::from_value(value))
    };
    build().unwrap_or_else(|error| error)
}

/// The Python exception for a crate error, as the C library reports it.
#[must_use]
pub fn raise(py: Python<'_>, error: &Error, params: &[&[&str]]) -> PyErr {
    let detail = match *error {
        Error::InvalidInput { name, reason } => (name, reason, None),
        Error::OutOfRange { name } => (
            name,
            "is outside the temperature range of the species data",
            None,
        ),
        Error::NoSolution { reason } => ("", reason, None),
        Error::NoConvergence { iterations } => {
            ("", "iteration limit reached", Some(u64::from(iterations)))
        }
        Error::Singular => ("", "the linear system is singular", None),
        _ => ("", "unknown error", None),
    };
    raise_kind(py, status_of(error), detail, params)
}

/// The values of a slice input. A one-dimensional C-contiguous buffer of `f64` items is read
/// through the buffer protocol; another object is read item by item, as the ctypes layer reads
/// it, so that the result or the error class is the same.
///
/// # Errors
///
/// The Python error of an object that is not a sequence of numbers.
pub fn read(object: &Bound<'_, PyAny>) -> PyResult<Vec<f64>> {
    if let Ok(buffer) = PyBuffer::<f64>::get(object)
        && buffer.dimensions() == 1
        && buffer.is_c_contiguous()
    {
        return buffer.to_vec(object.py());
    }
    let length = object.len()?;
    let mut values = Vec::with_capacity(length);
    for item in object.try_iter()? {
        values.push(item?.extract::<f64>()?);
    }
    Ok(values)
}

/// The values of a slice input, rounded to `f32` as a ctypes `c_float` array rounds them.
///
/// # Errors
///
/// As [`read`].
pub fn read_f32(object: &Bound<'_, PyAny>) -> PyResult<Vec<f32>> {
    Ok(read(object)?.into_iter().map(narrow).collect())
}

/// Writes the values back with `object[:] = list`, as the ctypes layer does.
///
/// # Errors
///
/// The Python error of the slice assignment (for example on an `array.array`).
pub fn write_back<T: Copy + Into<f64>>(object: &Bound<'_, PyAny>, values: &[T]) -> PyResult<()> {
    let py = object.py();
    let list = PyList::new(py, values.iter().map(|&v| v.into()))?;
    object.set_item(PySlice::full(py), list)
}

/// A Python float as a ctypes `c_float` holds it: the nearest f32.
#[must_use]
pub fn narrow(value: f64) -> f32 {
    <f32 as ricemath_combustion::Float>::from_f64(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_match_the_c_library() {
        let params: &[&[&str]] = &[&["temperature", "t"], &["b"]];
        assert_eq!(positioned(1, "b", params), 513);
        assert_eq!(positioned(2, "t", params), 258);
        assert_eq!(positioned(3, "", params), 3);
        assert_eq!(narrow(0.1).to_bits(), 0.1_f32.to_bits());
    }
}
