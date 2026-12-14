//! AVX2 kernels of the batch functions (4 lanes of `f64`, 8 of `f32`). The scalar code picks the
//! coefficients of each lane, with the checks and the errors of the scalar function. The vector
//! code runs the operations of the scalar polynomial in the same order: no fused multiply-add,
//! no reordered sum. The lanes of a chunk that do not fill a vector run the scalar function.
#![expect(
    unsafe_code,
    reason = "AVX2 intrinsics need unsafe; the kernels run only after the run-time AVX2 check"
)]

use crate::batch::kernel::Which;
use crate::error::Error;
use crate::float::Float;
use crate::nasa7::Nasa7;
use core::arch::x86_64::{
    __m256d, _mm256_add_pd, _mm256_add_ps, _mm256_cvtpd_ps, _mm256_div_pd, _mm256_div_ps,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_set_m128, _mm256_set_pd, _mm256_set1_pd, _mm256_set1_ps,
    _mm256_storeu_pd, _mm256_storeu_ps,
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

/// Four lanes of `f64`. `a` holds the coefficients `a1` to `a6`, each as one value per lane.
#[target_feature(enable = "avx2")]
fn kernel_f64(which: Which, t: [f64; 4], a: &[[f64; 4]; 6]) -> [f64; 4] {
    let v = |x: [f64; 4]| -> __m256d {
        let [p, q, r, s] = x;
        _mm256_set_pd(s, r, q, p)
    };
    let r = poly!(
        which,
        v(t),
        a.each_ref().map(|x| v(*x)),
        _mm256_add_pd,
        _mm256_mul_pd,
        _mm256_div_pd,
        _mm256_set1_pd
    );
    let mut o = [0.0; 4];
    // SAFETY: `o` holds 4 `f64`; the store is unaligned and writes 32 bytes.
    unsafe { _mm256_storeu_pd(o.as_mut_ptr(), r) };
    o
}

/// Eight lanes of `f32`. The values come as `f64` that hold an `f32` exactly; the conversion to
/// `f32` and back is exact.
#[target_feature(enable = "avx2")]
fn kernel_f32(which: Which, t: [f64; 8], a: &[[f64; 8]; 6]) -> [f64; 8] {
    let v = |x: [f64; 8]| {
        let [p0, p1, p2, p3, p4, p5, p6, p7] = x;
        let lo = _mm256_cvtpd_ps(_mm256_set_pd(p3, p2, p1, p0));
        let hi = _mm256_cvtpd_ps(_mm256_set_pd(p7, p6, p5, p4));
        _mm256_set_m128(hi, lo)
    };
    let r = poly!(
        which,
        v(t),
        a.each_ref().map(|x| v(*x)),
        _mm256_add_ps,
        _mm256_mul_ps,
        _mm256_div_ps,
        _mm256_set1_ps
    );
    let mut o = [0.0_f32; 8];
    // SAFETY: `o` holds 8 `f32`; the store is unaligned and writes 32 bytes.
    unsafe { _mm256_storeu_ps(o.as_mut_ptr(), r) };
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

/// Runs one chunk of the function `which` with AVX2. The caller checked that the processor has
/// AVX2.
pub(crate) fn lanes<T: Float>(
    sp: &Nasa7<T>,
    which: Which,
    input: &[T],
    out: &mut [Result<T, Error>],
    f: &impl Fn(T) -> Result<T, Error>,
) {
    if T::MANTISSA_DIGITS == 53 {
        // SAFETY: the caller checked at run time that the processor has AVX2.
        groups::<T, 4>(sp, input, out, f, |t, a| unsafe { kernel_f64(which, t, a) });
    } else {
        // SAFETY: the caller checked at run time that the processor has AVX2.
        groups::<T, 8>(sp, input, out, f, |t, a| unsafe { kernel_f32(which, t, a) });
    }
}
