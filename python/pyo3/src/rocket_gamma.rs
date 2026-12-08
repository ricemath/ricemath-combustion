//! The functions of the crate module `rocket_gamma`, in the f64 and f32 forms of the ctypes
//! layer. Each one releases the GIL around the math and raises through [`crate::call::raise`].

use pyo3::prelude::*;
use ricemath_combustion::rocket_gamma as rg;

use crate::call::{narrow, raise, raise_kind};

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
            py.detach(|| $call($($p),*)).map_err(|e| raise(py, &e, $c))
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
            py.detach(|| $call($($p),*)).map(f64::from).map_err(|e| raise(py, &e, $c))
        }
    };
}

scalar!(
    "Characteristic velocity c*.",
    characteristic_velocity,
    characteristic_velocity_f32,
    rg::characteristic_velocity,
    (gamma, r_specific, t_c),
    &[&["gamma"], &["r_specific"], &["t_c"], &["out"]]
);
scalar!(
    "Thrust coefficient.",
    thrust_coefficient,
    thrust_coefficient_f32,
    rg::thrust_coefficient,
    (gamma, pe_pc, ambient_pc, area_ratio),
    &[
        &["gamma"],
        &["pe_pc"],
        &["pa_pc"],
        &["area_ratio"],
        &["out"]
    ]
);
scalar!(
    "Exhaust velocity.",
    exhaust_velocity,
    exhaust_velocity_f32,
    rg::exhaust_velocity,
    (gamma, r_specific, t_c, pe_pc),
    &[&["gamma"], &["r_specific"], &["t_c"], &["pe_pc"], &["out"]]
);
scalar!(
    "Area ratio at a Mach number.",
    area_ratio_from_mach,
    area_ratio_from_mach_f32,
    rg::area_ratio_from_mach,
    (gamma, mach),
    &[&["gamma"], &["mach"], &["out"]]
);
scalar!(
    "Static to total pressure ratio at a Mach number.",
    pressure_ratio_from_mach,
    pressure_ratio_from_mach_f32,
    rg::pressure_ratio_from_mach,
    (gamma, mach),
    &[&["gamma"], &["mach"], &["out"]]
);
scalar!(
    "Upstream Mach number from the shock pressure ratio.",
    mach_from_shock_pressure_ratio,
    mach_from_shock_pressure_ratio_f32,
    rg::mach_from_shock_pressure_ratio,
    (gamma, p2_p1),
    &[&["gamma"], &["p2_p1"], &["out"]]
);

/// The C parameter names of `mach_from_area_ratio`.
const MACH_AREA: &[&[&str]] = &[&["gamma"], &["area_ratio"], &["supersonic"], &["out"]];

/// The branch flag as the C library reads it: 0 or 1, else `InvalidInput`.
fn branch(py: Python<'_>, supersonic: i32) -> PyResult<bool> {
    match supersonic {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(raise_kind(
            py,
            1,
            ("supersonic", "must be 0 or 1", None),
            MACH_AREA,
        )),
    }
}

/// Mach number at an area ratio; supersonic is 0 or 1.
///
/// # Errors
///
/// The class of the ctypes layer for the same input.
#[pyfunction]
#[pyo3(signature = (gamma, area_ratio, supersonic))]
pub fn mach_from_area_ratio(
    py: Python<'_>,
    gamma: f64,
    area_ratio: f64,
    supersonic: i32,
) -> PyResult<f64> {
    let flag = branch(py, supersonic)?;
    py.detach(|| rg::mach_from_area_ratio(gamma, area_ratio, flag))
        .map_err(|e| raise(py, &e, MACH_AREA))
}

/// Mach number at an area ratio; supersonic is 0 or 1. The f32 form.
///
/// # Errors
///
/// The class of the ctypes layer for the same input.
#[pyfunction]
#[pyo3(signature = (gamma, area_ratio, supersonic))]
pub fn mach_from_area_ratio_f32(
    py: Python<'_>,
    gamma: f64,
    area_ratio: f64,
    supersonic: i32,
) -> PyResult<f64> {
    let flag = branch(py, supersonic)?;
    let (gamma, area_ratio) = (narrow(gamma), narrow(area_ratio));
    py.detach(|| rg::mach_from_area_ratio(gamma, area_ratio, flag))
        .map(f64::from)
        .map_err(|e| raise(py, &e, MACH_AREA))
}

/// The C parameter names of `normal_shock`.
const SHOCK: &[&[&str]] = &[&["gamma"], &["mach"], &["out"]];

/// A `Shock` result of the module from the five ratios.
fn shock(py: Python<'_>, values: [f64; 5]) -> PyResult<Py<PyAny>> {
    let class = py
        .import("pyrmathcombustion._native_pyo3")?
        .getattr("Shock")?;
    Ok(class
        .call1((values[0], values[1], values[2], values[3], values[4]))?
        .unbind())
}

/// Normal-shock state across a shock.
///
/// # Errors
///
/// The class of the ctypes layer for the same input.
#[pyfunction]
#[pyo3(signature = (gamma, mach))]
pub fn normal_shock(py: Python<'_>, gamma: f64, mach: f64) -> PyResult<Py<PyAny>> {
    let values = py
        .detach(|| rg::normal_shock(gamma, mach))
        .map_err(|e| raise(py, &e, SHOCK))?;
    shock(py, values)
}

/// Normal-shock state across a shock. The f32 form.
///
/// # Errors
///
/// The class of the ctypes layer for the same input.
#[pyfunction]
#[pyo3(signature = (gamma, mach))]
pub fn normal_shock_f32(py: Python<'_>, gamma: f64, mach: f64) -> PyResult<Py<PyAny>> {
    let (gamma, mach) = (narrow(gamma), narrow(mach));
    let values = py
        .detach(|| rg::normal_shock(gamma, mach))
        .map_err(|e| raise(py, &e, SHOCK))?;
    shock(py, values.map(f64::from))
}

/// Adds the functions of this source module to the module.
///
/// # Errors
///
/// A Python error of the module.
pub fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(characteristic_velocity, module)?)?;
    module.add_function(wrap_pyfunction!(characteristic_velocity_f32, module)?)?;
    module.add_function(wrap_pyfunction!(thrust_coefficient, module)?)?;
    module.add_function(wrap_pyfunction!(thrust_coefficient_f32, module)?)?;
    module.add_function(wrap_pyfunction!(exhaust_velocity, module)?)?;
    module.add_function(wrap_pyfunction!(exhaust_velocity_f32, module)?)?;
    module.add_function(wrap_pyfunction!(area_ratio_from_mach, module)?)?;
    module.add_function(wrap_pyfunction!(area_ratio_from_mach_f32, module)?)?;
    module.add_function(wrap_pyfunction!(pressure_ratio_from_mach, module)?)?;
    module.add_function(wrap_pyfunction!(pressure_ratio_from_mach_f32, module)?)?;
    module.add_function(wrap_pyfunction!(mach_from_area_ratio, module)?)?;
    module.add_function(wrap_pyfunction!(mach_from_area_ratio_f32, module)?)?;
    module.add_function(wrap_pyfunction!(normal_shock, module)?)?;
    module.add_function(wrap_pyfunction!(normal_shock_f32, module)?)?;
    module.add_function(wrap_pyfunction!(mach_from_shock_pressure_ratio, module)?)?;
    module.add_function(wrap_pyfunction!(
        mach_from_shock_pressure_ratio_f32,
        module
    )?)
}
