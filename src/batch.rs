//! Batch functions: slices in, slices out. Each lane has the bits and the error of the scalar
//! function. The work runs in chunks of at most 64 lanes; nothing is allocated.

pub(crate) mod kernel;

use kernel::Which;

use crate::error::Error;
use crate::float::Float;
use crate::nasa7::Nasa7;
use crate::thermo::Thermo;

/// A batch call with slices of different lengths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// The input and the output slices have different lengths.
    LengthMismatch {
        /// The length of the input slice.
        input: usize,
        /// The length of the output slice.
        output: usize,
    },
}

/// The name of the lane kernel in use: `"scalar"`, `"avx2"`, or `"neon"`.
/// SIMD kernels require both `simd` and `std`; otherwise the scalar kernel runs.
///
/// # Usage
///
/// Call this to see which kernel runs the batch functions.
///
/// # Examples
///
/// ```
/// assert!(matches!(ricemath_combustion::batch::batch_kernel(), "scalar" | "avx2" | "neon"));
/// ```
///
/// # References
///
/// - Method: `docs/methods/batch.md#batch_kernel`.
/// - Status: complete.
///
/// # See also
///
/// [`nasa7_cp_r_batch`] and [`nasa7_h_rt_batch`] use this kernel.
#[must_use]
pub fn batch_kernel() -> &'static str {
    kernel::name()
}

/// Runs a scalar function on each lane. The lengths are checked first; on error nothing is written.
fn run<T: Float>(
    sp: &Nasa7<T>,
    which: Which,
    t: &[T],
    out: &mut [Result<T, Error>],
    f: impl Fn(T) -> Result<T, Error>,
) -> Result<(), BatchError> {
    if t.len() != out.len() {
        return Err(BatchError::LengthMismatch {
            input: t.len(),
            output: out.len(),
        });
    }
    for (ti, oi) in t
        .chunks(kernel::MAX_LANES)
        .zip(out.chunks_mut(kernel::MAX_LANES))
    {
        kernel::lanes(sp, which, ti, oi, &f);
    }
    Ok(())
}

/// Heat capacity `cp/R` of one species at each temperature of `t`.
/// Lane `i` of `out` is `species.cp_r(t[i])`, the value or the error.
///
/// # Usage
///
/// Use this for many temperatures in one call. The result has the same bits as the scalar call.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `t` and `out` differ in length; nothing is written.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::{Nasa7, Thermo, Error};
/// use ricemath_combustion::batch::nasa7_cp_r_batch;
/// let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
/// let sp = Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap();
/// let mut out = [Err(Error::NoSolution { reason: "x" }); 2];
/// nasa7_cp_r_batch(&sp, &[300.0, 400.0], &mut out).unwrap();
/// assert_eq!(out[0], sp.cp_r(300.0));
/// ```
///
/// # References
///
/// - Method: `docs/methods/batch.md#nasa7_cp_r_batch`.
/// - Status: complete.
///
/// # See also
///
/// [`nasa7_h_rt_batch`] gives the enthalpy.
pub fn nasa7_cp_r_batch<T: Float>(
    species: &Nasa7<T>,
    t: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run(species, Which::Cp, t, out, |x| species.cp_r(x))
}

/// Enthalpy `h/(R T)` of one species at each temperature of `t`.
/// Lane `i` of `out` is `species.h_rt(t[i])`, the value or the error.
///
/// # Usage
///
/// Use this for many temperatures in one call. The result has the same bits as the scalar call.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`] when `t` and `out` differ in length; nothing is written.
///
/// # Examples
///
/// ```
/// use ricemath_combustion::{Nasa7, Thermo, Error};
/// use ricemath_combustion::batch::nasa7_h_rt_batch;
/// let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
/// let sp = Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c).unwrap();
/// let mut out = [Err(Error::NoSolution { reason: "x" }); 1];
/// nasa7_h_rt_batch(&sp, &[300.0], &mut out).unwrap();
/// assert_eq!(out[0], sp.h_rt(300.0));
/// ```
///
/// # References
///
/// - Method: `docs/methods/batch.md#nasa7_h_rt_batch`.
/// - Status: complete.
///
/// # See also
///
/// [`nasa7_cp_r_batch`] gives the heat capacity.
pub fn nasa7_h_rt_batch<T: Float>(
    species: &Nasa7<T>,
    t: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    run(species, Which::H, t, out, |x| species.h_rt(x))
}

/// Forces the scalar kernel when `on` is true (a test hook). The results do not change.
///
/// # Usage
///
/// Call this in a test to compare the SIMD kernel with the scalar kernel.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "simd")]
/// # {
/// use ricemath_combustion::batch::{batch_kernel, force_scalar_kernel};
/// force_scalar_kernel(true);
/// assert_eq!(batch_kernel(), "scalar");
/// force_scalar_kernel(false);
/// # }
/// ```
///
/// # References
///
/// - Method: `docs/methods/batch.md#force_scalar_kernel`.
/// - Status: complete.
///
/// # See also
///
/// [`batch_kernel`] gives the name of the kernel in use.
#[cfg(feature = "simd")]
pub fn force_scalar_kernel(on: bool) {
    kernel::FORCE_SCALAR.store(on, core::sync::atomic::Ordering::Relaxed);
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
