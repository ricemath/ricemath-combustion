//! AVX2 kernels of the batch functions (4 lanes of `f64`, 8 of `f32`). One kernel for each float
//! type holds the full loop, so the intrinsics inline. A group is loaded straight from the slice,
//! checked with one vector compare, and its coefficients are chosen with a blend of the two
//! intervals. A group with a lane outside the valid range (or NaN) runs the scalar function on
//! each lane, which gives its errors. The vector code runs the operations of the scalar
//! polynomial in the same order: no fused multiply-add, no reordered sum. The lanes of a chunk
//! that do not fill a vector run the scalar function.
#![expect(
    unsafe_code,
    reason = "AVX2 intrinsics need unsafe; the kernels run only after the run-time AVX2 check"
)]

use crate::batch::kernel::Which;
use crate::error::Error;
use crate::float::Float;
use crate::nasa7::Nasa7;
use core::arch::x86_64::{
    _CMP_GE_OQ, _CMP_LE_OQ, _mm256_add_pd, _mm256_add_ps, _mm256_and_pd, _mm256_and_ps,
    _mm256_blendv_pd, _mm256_blendv_ps, _mm256_cmp_pd, _mm256_cmp_ps, _mm256_div_pd, _mm256_div_ps,
    _mm256_loadu_pd, _mm256_loadu_ps, _mm256_movemask_pd, _mm256_movemask_ps, _mm256_mul_pd,
    _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_storeu_pd, _mm256_storeu_ps,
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

/// The value of an `f64` that holds an `f64` (identity).
const fn same(x: f64) -> f64 {
    x
}

/// The `f32` value of an `f64` that holds an `f32` exactly (the bounds and coefficients of an
/// `f32` species).
#[expect(
    clippy::cast_possible_truncation,
    reason = "the value came from an f32: exact"
)]
const fn narrow(x: f64) -> f32 {
    x as f32
}

macro_rules! kernel {
    ($name:ident, $ft:ty, $n:expr, $load:ident, $store:ident, $set1:ident, $cmp:ident,
     $and:ident, $blend:ident, $mask:ident, $add:ident, $mul:ident, $div:ident, $full:expr, $nar:ident, $zero:expr) => {
        /// The full loop of one chunk for one float type. `input` holds the lanes of the chunk.
        #[target_feature(enable = "avx2")]
        fn $name(
            sp: &Nasa7<$ft>,
            which: Which,
            input: &[$ft],
            out: &mut [Result<$ft, Error>],
            f: &impl Fn($ft) -> Result<$ft, Error>,
        ) {
            let ([lo, mid, hi], low, high) = sp.parts();
            let (lo, mid, hi) = ($nar(lo.to_f64()), $nar(mid.to_f64()), $nar(hi.to_f64()));
            let pick = |i: usize| {
                let l = low.get(i).copied().map_or(0.0, |x| $nar(x.to_f64()));
                let h = high.get(i).copied().map_or(0.0, |x| $nar(x.to_f64()));
                ($set1(l), $set1(h))
            };
            let a: [_; 6] = core::array::from_fn(|i| {
                let (l, h) = pick(i);
                (l, h)
            });
            let (vlo, vmid, vhi) = ($set1(lo), $set1(mid), $set1(hi));
            let mut ic = input.chunks_exact($n);
            let mut oc = out.chunks_exact_mut($n);
            for (ti, oi) in ic.by_ref().zip(oc.by_ref()) {
                // SAFETY: `ti` holds `$n` values; the load is unaligned and reads 32 bytes.
                let t = unsafe { $load(ti.as_ptr()) };
                let ok = $and($cmp::<_CMP_GE_OQ>(t, vlo), $cmp::<_CMP_LE_OQ>(t, vhi));
                if $mask(ok) != $full {
                    for (x, y) in ti.iter().zip(oi.iter_mut()) {
                        *y = f(*x);
                    }
                    continue;
                }
                let m = $cmp::<_CMP_LE_OQ>(t, vmid);
                let c = a.map(|(l, h)| $blend(h, l, m));
                let r = poly!(which, t, c, $add, $mul, $div, $set1);
                let mut o = [$zero; $n];
                // SAFETY: `o` holds `$n` values; the store is unaligned and writes 32 bytes.
                unsafe { $store(o.as_mut_ptr(), r) };
                for (y, v) in oi.iter_mut().zip(o) {
                    *y = Ok(v);
                }
            }
            for (x, y) in ic.remainder().iter().zip(oc.into_remainder()) {
                *y = f(*x);
            }
        }
    };
}

kernel!(
    run_f64,
    f64,
    4,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_cmp_pd,
    _mm256_and_pd,
    _mm256_blendv_pd,
    _mm256_movemask_pd,
    _mm256_add_pd,
    _mm256_mul_pd,
    _mm256_div_pd,
    0xF,
    same,
    0.0_f64
);
kernel!(
    run_f32,
    f32,
    8,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_cmp_ps,
    _mm256_and_ps,
    _mm256_blendv_ps,
    _mm256_movemask_ps,
    _mm256_add_ps,
    _mm256_mul_ps,
    _mm256_div_ps,
    0xFF,
    narrow,
    0.0_f32
);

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
        // SAFETY: `Float` is sealed and `MANTISSA_DIGITS == 53` only for `f64`, so `T` is `f64`.
        let sp = unsafe { &*core::ptr::from_ref(sp).cast::<Nasa7<f64>>() };
        // SAFETY: `T` is `f64`: same element type and length.
        let v = unsafe { core::slice::from_raw_parts(input.as_ptr().cast::<f64>(), input.len()) };
        let n = out.len();
        // SAFETY: `T` is `f64`: same element type and length; `out` is not used again here.
        let o = unsafe {
            core::slice::from_raw_parts_mut(out.as_mut_ptr().cast::<Result<f64, Error>>(), n)
        };
        let g = |x: f64| f(T::from_f64(x)).map(Float::to_f64);
        // SAFETY: the caller checked at run time that the processor has AVX2.
        unsafe { run_f64(sp, which, v, o, &g) };
    } else {
        // SAFETY: `T` is `f32` here (sealed trait).
        let sp = unsafe { &*core::ptr::from_ref(sp).cast::<Nasa7<f32>>() };
        // SAFETY: `T` is `f32`: same element type and length.
        let v = unsafe { core::slice::from_raw_parts(input.as_ptr().cast::<f32>(), input.len()) };
        let n = out.len();
        // SAFETY: `T` is `f32`: same element type and length; `out` is not used again here.
        let o = unsafe {
            core::slice::from_raw_parts_mut(out.as_mut_ptr().cast::<Result<f32, Error>>(), n)
        };
        let g = |x: f32| f(T::from_f64(f64::from(x))).map(|r| narrow(r.to_f64()));
        // SAFETY: the caller checked at run time that the processor has AVX2.
        unsafe { run_f32(sp, which, v, o, &g) };
    }
}
