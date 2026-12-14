//! Lane kernels of the batch API. The scalar kernel runs the scalar function on each lane. With
//! the feature `simd` on `x86_64` and `std`, an AVX2 kernel runs when the processor has AVX2.

use crate::error::Error;
use crate::float::Float;
use crate::nasa7::Nasa7;

/// The largest number of lanes that one kernel call handles.
pub(super) const MAX_LANES: usize = 64;

/// The function that a batch call runs.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Which {
    /// Heat capacity `cp/R`.
    Cp,
    /// Enthalpy `h/(R T)`.
    H,
}

/// When true, the scalar kernel runs even if the processor has AVX2 (a test hook).
#[cfg(feature = "simd")]
pub(super) static FORCE_SCALAR: core::sync::atomic::AtomicBool =
    core::sync::atomic::AtomicBool::new(false);

/// True when the AVX2 kernel runs.
#[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
fn avx2() -> bool {
    !FORCE_SCALAR.load(core::sync::atomic::Ordering::Relaxed)
        && std::is_x86_feature_detected!("avx2")
}

/// True when the AVX2 kernel runs.
#[cfg(not(all(feature = "simd", feature = "std", target_arch = "x86_64")))]
fn avx2() -> bool {
    false
}

/// True when the NEON kernel runs. NEON is part of every ARM64 processor.
#[cfg(all(feature = "simd", feature = "std", target_arch = "aarch64"))]
fn neon() -> bool {
    !FORCE_SCALAR.load(core::sync::atomic::Ordering::Relaxed)
}

/// True when the NEON kernel runs.
#[cfg(not(all(feature = "simd", feature = "std", target_arch = "aarch64")))]
fn neon() -> bool {
    false
}

/// Runs one chunk (at most `MAX_LANES` lanes) of the function `which` of `sp`; `f` is the scalar
/// function.
pub(super) fn lanes<T: Float>(
    sp: &Nasa7<T>,
    which: Which,
    input: &[T],
    out: &mut [Result<T, Error>],
    f: impl Fn(T) -> Result<T, Error>,
) {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if avx2() {
        crate::simd_x86::lanes(sp, which, input, out, &f);
        return;
    }
    #[cfg(all(feature = "simd", feature = "std", target_arch = "aarch64"))]
    if neon() {
        crate::simd_neon::lanes(sp, which, input, out, &f);
        return;
    }
    let _ = (sp, which);
    for (x, y) in input.iter().zip(out.iter_mut()) {
        *y = f(*x);
    }
}

/// The name of the kernel in use.
pub(super) fn name() -> &'static str {
    if avx2() {
        "avx2"
    } else if neon() {
        "neon"
    } else {
        "scalar"
    }
}
