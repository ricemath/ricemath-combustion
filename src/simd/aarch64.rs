//! NEON kernels of the batch functions (2 lanes of `f64`, 4 of `f32`). The scalar code picks the
//! coefficients of each lane, with the checks and the errors of the scalar function. The vector
//! code runs the operations of the scalar polynomial in the same order: separate multiply and
//! add (never a fused multiply-add), no reordered sum. The lanes of a chunk that do not fill a
//! vector run the scalar function. NEON is part of every ARM64 processor: no run-time check.
#![expect(
    unsafe_code,
    reason = "NEON load and store intrinsics take raw pointers"
)]

use crate::batch::kernel::Which;
use crate::error::Error;
use crate::float::Float;
use crate::nasa7::Nasa7;
use core::arch::aarch64::{
    float32x4_t, float64x2_t, vaddq_f32, vaddq_f64, vcombine_f32, vcvt_f32_f64, vdivq_f32,
    vdivq_f64, vdupq_n_f32, vdupq_n_f64, vld1q_f64, vmulq_f32, vmulq_f64, vst1q_f32, vst1q_f64,
};

/// The polynomial of `which` in the operation order of the scalar code, for one vector type.
macro_rules! poly {
    ($which:expr, $t:expr, $a:expr, $add:ident, $mul:ident, $div:ident, $set1:ident) => {{
        let [a1, a2, a3, a4, a5, a6] = $a;
        let t = $t;
        match $which {
            Which::Cp => {
                let p = $add(a4, $mul(t, a5));
                let p = $add(a3, $mul(t, p));
                let p = $add(a2, $mul(t, p));
                $add(a1, $mul(t, p))
            }
            Which::H => {
                let p = $div(a5, $set1(5.0));
                let p = $add($div(a4, $set1(4.0)), $mul(t, p));
                let p = $add($div(a3, $set1(3.0)), $mul(t, p));
                let p = $add($div(a2, $set1(2.0)), $mul(t, p));
                let p = $add(a1, $mul(t, p));
                $add(p, $div(a6, t))
            }
        }
    }};
}

/// Loads two `f64` values.
fn load2(x: &[f64; 2]) -> float64x2_t {
    // SAFETY: `x` holds 2 `f64`; the load is unaligned and reads 16 bytes.
    unsafe { vld1q_f64(x.as_ptr()) }
}

/// Two lanes of `f64`. `a` holds the coefficients `a1` to `a6`, each as one value per lane.
#[target_feature(enable = "neon")]
fn kernel_f64(which: Which, t: [f64; 2], a: &[[f64; 2]; 6]) -> [f64; 2] {
    let r = poly!(
        which,
        load2(&t),
        a.each_ref().map(load2),
        vaddq_f64,
        vmulq_f64,
        vdivq_f64,
        vdupq_n_f64
    );
    let mut o = [0.0; 2];
    // SAFETY: `o` holds 2 `f64`; the store is unaligned and writes 16 bytes.
    unsafe { vst1q_f64(o.as_mut_ptr(), r) };
    o
}

/// Four lanes of `f32`. The values come as `f64` that hold an `f32` exactly; the conversion to
/// `f32` and back is exact.
#[target_feature(enable = "neon")]
fn kernel_f32(which: Which, t: [f64; 4], a: &[[f64; 4]; 6]) -> [f64; 4] {
    let v = |x: &[f64; 4]| -> float32x4_t {
        let [p0, p1, p2, p3] = *x;
        vcombine_f32(
            vcvt_f32_f64(load2(&[p0, p1])),
            vcvt_f32_f64(load2(&[p2, p3])),
        )
    };
    let r = poly!(
        which,
        v(&t),
        a.each_ref().map(v),
        vaddq_f32,
        vmulq_f32,
        vdivq_f32,
        vdupq_n_f32
    );
    let mut o = [0.0_f32; 4];
    // SAFETY: `o` holds 4 `f32`; the store is unaligned and writes 16 bytes.
    unsafe { vst1q_f32(o.as_mut_ptr(), r) };
    o.map(f64::from)
}

/// Runs the full vectors of one chunk with `k`; the rest runs the scalar function `f`.
fn groups<T: Float, const N: usize>(
    sp: &Nasa7<T>,
    input: &[T],
    out: &mut [Result<T, Error>],
    f: &impl Fn(T) -> Result<T, Error>,
    k: impl Fn([f64; N], &[[f64; N]; 6]) -> [f64; N],
) {
    let mut ic = input.chunks_exact(N);
    let mut oc = out.chunks_exact_mut(N);
    for (ti, oi) in ic.by_ref().zip(oc.by_ref()) {
        let mut t = [0.0; N];
        let mut rows = [[0.0; 6]; N];
        let mut errs: [Option<Error>; N] = [None; N];
        for (((x, tv), row), e) in ti.iter().zip(&mut t).zip(&mut rows).zip(&mut errs) {
            match sp.coefficients(*x) {
                Ok(c) => {
                    *tv = x.to_f64();
                    for (d, s) in row.iter_mut().zip(c) {
                        *d = s.to_f64();
                    }
                }
                Err(err) => *e = Some(err),
            }
        }
        let a: [[f64; N]; 6] = core::array::from_fn(|j| {
            core::array::from_fn(|i| {
                rows.get(i)
                    .and_then(|r| r.get(j))
                    .copied()
                    .unwrap_or_default()
            })
        });
        for ((o, e), v) in oi.iter_mut().zip(errs).zip(k(t, &a)) {
            *o = e.map_or_else(|| Ok(T::from_f64(v)), Err);
        }
    }
    for (x, y) in ic.remainder().iter().zip(oc.into_remainder()) {
        *y = f(*x);
    }
}

/// Runs one chunk of the function `which` with NEON.
pub(crate) fn lanes<T: Float>(
    sp: &Nasa7<T>,
    which: Which,
    input: &[T],
    out: &mut [Result<T, Error>],
    f: &impl Fn(T) -> Result<T, Error>,
) {
    if T::MANTISSA_DIGITS == 53 {
        // SAFETY: NEON is part of every ARM64 processor.
        groups::<T, 2>(sp, input, out, f, |t, a| unsafe { kernel_f64(which, t, a) });
    } else {
        // SAFETY: NEON is part of every ARM64 processor.
        groups::<T, 4>(sp, input, out, f, |t, a| unsafe { kernel_f32(which, t, a) });
    }
}
