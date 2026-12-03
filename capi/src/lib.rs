//! Stateless C ABI with caller-owned buffers and optional error details.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_combustion::{Error, Float};
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_COMBUSTION_OK: i32 = 0;
/// Core `InvalidInput`.
pub const RM_COMBUSTION_INVALID_INPUT: i32 = 1;
/// Core `OutOfRange`.
pub const RM_COMBUSTION_OUT_OF_RANGE: i32 = 2;
/// Core `NoSolution`.
pub const RM_COMBUSTION_NO_SOLUTION: i32 = 3;
/// Core `NoConvergence`.
pub const RM_COMBUSTION_NO_CONVERGENCE: i32 = 4;
/// Core Singular.
pub const RM_COMBUSTION_SINGULAR: i32 = 5;
/// A required pointer is null.
pub const RM_COMBUSTION_NULL_POINTER: i32 = 6;
/// An internal panic was caught.
pub const RM_COMBUSTION_PANIC: i32 = 7;
/// An unrecognized core error.
pub const RM_COMBUSTION_UNKNOWN_ERROR: i32 = 8;
/// The expected count is set.
pub const RM_COMBUSTION_DETAIL_EXPECTED: u32 = 1;
/// The found count is set.
pub const RM_COMBUSTION_DETAIL_FOUND: u32 = 2;
/// The index is set.
pub const RM_COMBUSTION_DETAIL_INDEX: u32 = 4;
/// The expected value is set.
pub const RM_COMBUSTION_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The found value is set.
pub const RM_COMBUSTION_DETAIL_FOUND_VALUE: u32 = 16;
/// Optional caller-owned diagnostics; unset fields are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCombustionErrorDetail {
    /// Full return code.
    pub code: i32,
    /// Bit mask of populated numeric fields.
    pub set: u32,
    /// Expected count.
    pub expected: u64,
    /// Observed count.
    pub found: u64,
    /// Iteration or element index.
    pub index: u64,
    /// Expected numeric value.
    pub expected_value: f64,
    /// Observed numeric value.
    pub found_value: f64,
    /// Nul-terminated argument name.
    pub field: [c_char; 32],
    /// Nul-terminated explanation.
    pub reason: [c_char; 128],
}
#[rustfmt::skip]
impl Default for RmCombustionErrorDetail {
    fn default() -> Self {
        Self { code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0,
            found_value: 0.0, field: [0; 32], reason: [0; 128] }
    }
}
/// A boundary error without stored process or thread state.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: (&'static str, Option<u64>),
}
impl Fault {
    /// Materializes diagnostics without allocation.
    #[must_use]
    pub fn detail(&self) -> RmCombustionErrorDetail {
        let mut d = RmCombustionErrorDetail {
            code: self.code,
            field: text(self.field),
            reason: text(self.reason.0),
            ..RmCombustionErrorDetail::default()
        };
        if let Some(index) = self.reason.1 {
            d.index = index;
            d.set = RM_COMBUSTION_DETAIL_INDEX;
        }
        d
    }
}
fn text<const N: usize>(s: &str) -> [c_char; N] {
    let mut out = [0; N];
    let mut end = s.len().min(N.saturating_sub(1));
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    for (slot, byte) in out.iter_mut().zip(s.bytes().take(end)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
    out
}
fn positioned(kind: i32, field: &str, params: &[&[&str]]) -> i32 {
    params
        .iter()
        .position(|names| names.contains(&field))
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1)?.checked_mul(256)?.checked_add(kind))
        .unwrap_or(kind)
}
/// Encodes a core error and its first matching C parameter position.
#[must_use]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    fault_of(e, params).code
}
/// Converts a core error into caller-owned diagnostics.
#[must_use]
#[rustfmt::skip]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let (kind, field, reason, index) = match *e {
        Error::InvalidInput { name, reason } => (RM_COMBUSTION_INVALID_INPUT, name, reason, None),
        Error::OutOfRange { name } => (RM_COMBUSTION_OUT_OF_RANGE, name, "is outside the temperature range of the species data", None),
        Error::NoSolution { reason } => (RM_COMBUSTION_NO_SOLUTION, "", reason, None),
        Error::NoConvergence { iterations } => (RM_COMBUSTION_NO_CONVERGENCE, "", "iteration limit reached", Some(u64::from(iterations))),
        Error::Singular => (RM_COMBUSTION_SINGULAR, "", "the linear system is singular", None),
        _ => (RM_COMBUSTION_UNKNOWN_ERROR, "", "unknown error", None),
    };
    Fault { code: positioned(kind, field, params), field, reason: (reason, index) }
}
#[rustfmt::skip]
fn run<T>(pointers: &[(bool, &'static str)], call: impl FnOnce() -> Result<T, Fault>) -> Result<T, Fault> {
    if let Some((position, &(_, field))) = pointers.iter().enumerate().find(|(_, (null, _))| *null) {
        let code = i32::try_from(position).ok().and_then(|p| p.checked_add(1)?.checked_mul(256))
            .unwrap_or(0) + RM_COMBUSTION_NULL_POINTER;
        return Err(Fault { code, field, reason: ("the pointer is null", None) });
    }
    #[cfg(feature = "std")]
    { std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).unwrap_or(Err(Fault {
        code: RM_COMBUSTION_PANIC, field: "", reason: ("the library had an internal error", None) })) }
    #[cfg(not(feature = "std"))]
    { call() }
}
unsafe fn put<T>(result: Result<T, Fault>, out: *mut T) -> Result<(), Fault> {
    let value = result?;
    // SAFETY: caller provides a valid aligned writable destination.
    unsafe {
        out.write(value);
    }
    Ok(())
}
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmCombustionErrorDetail) -> i32 {
    let d = result
        .err()
        .map_or_else(RmCombustionErrorDetail::default, |f| f.detail());
    if !detail.is_null() {
        // SAFETY: optional detail points to a valid writable struct when non-null.
        let _ = unsafe { put(Ok(d), detail) };
    }
    d.code
}
#[rustfmt::skip]
macro_rules! abi {
    (size, $t:ty) => { usize };
    (buffer, $t:ty) => { *mut $t };
}
#[rustfmt::skip]
macro_rules! null {
    ($p:ident, size) => { false };
    ($p:ident, buffer) => { $p.is_null() };
}
#[rustfmt::skip]
macro_rules! names { ($p:ident) => { &[stringify!($p)] }; }
#[rustfmt::skip]
macro_rules! export {
    ($doc:literal, $f:ident, $g:ident, ($($p:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        /// # Safety
        /// Buffers must be aligned, initialized, disjoint and valid for their lengths.
        /// Mutable buffers may change on core errors. Lengths must fit isize in bytes.
        /// Detail may be null; otherwise it must be writable and disjoint from buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($p: abi!($kind, f64)),*, detail: *mut RmCombustionErrorDetail) -> i32 {
            let result = run(&[$((null!($p, $kind), stringify!($p))),*], || {
                let params: &[&[&str]] = &[$(names!($p)),*];
                // SAFETY: pointers were checked; caller guarantees buffer validity and disjointness.
                unsafe { $body($($p),*) }.map_err(|e| fault_of(&e, params))
            });
            // SAFETY: detail is null or a writable disjoint struct.
            unsafe { finish(result, detail) }
        }
        #[doc = $doc]
        /// # Safety
        /// Buffers must be aligned, initialized, disjoint and valid for their lengths.
        /// Mutable buffers may change on core errors. Lengths must fit isize in bytes.
        /// Detail may be null; otherwise it must be writable and disjoint from buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $g($($p: abi!($kind, f32)),*, detail: *mut RmCombustionErrorDetail) -> i32 {
            let result = run(&[$((null!($p, $kind), stringify!($p))),*], || {
                let params: &[&[&str]] = &[$(names!($p)),*];
                // SAFETY: pointers were checked; caller guarantees buffer validity and disjointness.
                unsafe { $body($($p),*) }.map_err(|e| fault_of(&e, params))
            });
            // SAFETY: detail is null or a writable disjoint struct.
            unsafe { finish(result, detail) }
        }
    };
}
unsafe fn dense<T: Float>(
    n: usize,
    a: *mut T,
    a_len: usize,
    b: *mut T,
    b_len: usize,
) -> Result<(), Error> {
    if n.checked_mul(n).is_none() {
        return Err(Error::InvalidInput {
            name: "a",
            reason: "matrix dimensions overflow",
        });
    }
    // SAFETY: the C caller guarantees a valid disjoint mutable matrix buffer.
    let a = unsafe { core::slice::from_raw_parts_mut(a, a_len) };
    // SAFETY: the C caller guarantees a valid disjoint mutable right-hand-side buffer.
    let b = unsafe { core::slice::from_raw_parts_mut(b, b_len) };
    ricemath_combustion::solve_dense(n, a, b)
}
export!("Solves a dimensionless dense system in place; b receives the solution.", rm_combustion_solve_dense, rm_combustion_solve_dense_f32, (n: size, a: buffer, a_len: size, b: buffer, b_len: size), dense);
/// Returns the low-byte error kind.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_combustion_error_kind(code: i32) -> i32 { code & 255 }
/// Returns a static nul-terminated error kind name.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_combustion_error_kind_name(code: i32) -> *const c_char {
    match rm_combustion_error_kind(code) {
        0 => c"ok", 1 => c"invalid_input", 2 => c"out_of_range", 3 => c"no_solution",
        4 => c"no_convergence", 5 => c"singular", 6 => c"null_pointer", 7 => c"panic",
        8 => c"unknown_error", _ => c"unknown",
    }.as_ptr()
}
static VERSION: [u8; ricemath_combustion::VERSION.len() + 1] = {
    let mut bytes = [0; ricemath_combustion::VERSION.len() + 1];
    let mut src = ricemath_combustion::VERSION.as_bytes();
    let mut dst: &mut [u8] = &mut bytes;
    while let ([b, rest @ ..], [d, tail @ ..]) = (src, dst) {
        *d = *b;
        src = rest;
        dst = tail;
    }
    bytes
};
/// Returns the static nul-terminated core version.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_combustion_version() -> *const c_char { VERSION.as_ptr().cast() }
#[cfg(test)]
mod tests {
    use super::*;
    // Given fixture species and state inputs, each ABI result must preserve core bits.
    #[rustfmt::skip]
    macro_rules! group_tests {
        ($test:ident, $t:ty, $fixture:literal, $len:ident, $cp:ident, $h:ident, $s:ident, $th:ident, $ts:ident, $tp:ident, $hp:ident, $sp:ident) => {
            #[test]
            fn $test() {
                use ricemath_combustion::{Nasa7, Thermo, System, Options};
                unsafe extern "C" fn eval(ctx: *mut core::ffi::c_void, kind: i32, t: $t) -> $t {
                    // SAFETY: test descriptors point to live NASA7 values.
                    let species = unsafe { &*ctx.cast::<Nasa7<$t>>() };
                    match kind { 0 => species.cp_r(t), 1 => species.h_rt(t), 2 => species.s_r(t), _ => species.g_rt(t) }.unwrap()
                }
                let species: std::vec::Vec<_> = include_str!("../../tests/fixtures/species.tsv").lines().filter(|r| r.contains("\tnasa7\t")).take(6).map(|r| {
                    let mut cols = r.split('\t'); let bounds = cols.nth(4).unwrap().split(',').map(|x| x.parse::<$t>().unwrap()).collect::<std::vec::Vec<_>>();
                    let mut coefficients = cols.next().unwrap().split('|').map(|v| v.split(',').map(|x| x.parse::<$t>().unwrap()).collect::<std::vec::Vec<_>>().try_into().unwrap());
                    let mut b = bounds.into_iter(); Nasa7::new(b.next().unwrap(), b.next().unwrap(), b.next().unwrap(), coefficients.next().unwrap(), coefficients.next().unwrap()).unwrap()
                }).collect();
                let thermo: std::vec::Vec<_> = species.iter().map(|v| { let (t_low,t_high) = v.t_range(); RmCombustionThermo { ctx: core::ptr::from_ref(v).cast_mut().cast(), t_low, t_high, eval: Some(eval) } }).collect();
                let rows = include_str!($fixture);
                let row = rows.lines().find(|r| r.starts_with("mixture_cp_r\t")).unwrap();
                let input = row.split('\t').nth(3).unwrap();
                let values = |key| input.split(';').find_map(|p| p.strip_prefix(key)).unwrap().split(',').map(|v| v.parse::<$t>().unwrap()).collect::<std::vec::Vec<_>>();
                let n = values("n="); let t = values("t=").into_iter().next().unwrap();
                let mut out = -1.0; let mut detail = RmCombustionErrorDetail::default();
                let h = ricemath_combustion::mixture_h_r(&species, &n, t).unwrap();
                let entropy = ricemath_combustion::mixture_s_r(&species, &n, t, 1.0).unwrap();
                macro_rules! scalar { ($call:ident, $expected:expr, $($arg:expr),*) => {
                    // SAFETY: fixture arrays are live, aligned and disjoint from output and detail.
                    let code = unsafe { $call(thermo.as_ptr(), thermo.len(), n.as_ptr(), n.len(), $($arg,)* &raw mut out, &raw mut detail) };
                    assert_eq!(code, 0); assert_eq!(out.to_bits(), $expected.to_bits()); assert_eq!(detail, RmCombustionErrorDetail::default());
                }; }
                scalar!($cp, ricemath_combustion::mixture_cp_r(&species, &n, t).unwrap(), t);
                scalar!($h, h, t); scalar!($s, entropy, t, 1.0);
                scalar!($th, ricemath_combustion::temperature_from_enthalpy(&species, &n, h).unwrap(), h);
                scalar!($ts, ricemath_combustion::temperature_from_entropy(&species, &n, entropy, 1.0).unwrap(), entropy, 1.0);
                // SAFETY: valid buffers; invalid temperature fails before output is written.
                let code = unsafe { $cp(thermo.as_ptr(), thermo.len(), n.as_ptr(), n.len(), 0.0, &raw mut out, &raw mut detail) };
                assert_eq!(code, 1281); assert_eq!(detail.field, text("t")); assert_eq!(detail.reason, text("must be finite and greater than 0"));
                let before = out;
                // SAFETY: null required output is checked before use.
                assert_eq!(unsafe { $cp(thermo.as_ptr(), thermo.len(), n.as_ptr(), n.len(), t, core::ptr::null_mut(), &raw mut detail) }, 1542);
                // SAFETY: optional detail can be null.
                assert_eq!(unsafe { $cp(thermo.as_ptr(), thermo.len(), n.as_ptr(), n.len(), 0.0, &raw mut out, core::ptr::null_mut()) }, code);
                assert_eq!(out.to_bits(), before.to_bits());
                let mut length = 0;
                // SAFETY: output points to a writable usize.
                assert_eq!(unsafe { $len(2, species.len(), &raw mut length, &raw mut detail) }, 0);
                assert_eq!(length, ricemath_combustion::equilibrium_work_len(2, species.len()));
                let formula = [2.0,0.0,2.0,1.0,1.0,0.0,0.0,2.0,1.0,1.0,0.0,1.0]; let b = [2.0,1.0];
                let system = System::new(&species, &formula, &b).unwrap();
                let csystem = RmCombustionSystem { thermo: thermo.as_ptr(), thermo_len: thermo.len(), formula: formula.as_ptr(), formula_len: formula.len(), b: b.as_ptr(), b_len: b.len() };
                let options = Options::<$t>::default(); let coptions = RmCombustionOptions { tol: options.tol, max_iter: options.max_iter };
                let mut expected_n = std::vec![0.0; species.len()]; let mut work = std::vec![0.0; length];
                let state = ricemath_combustion::equilibrium_tp(&system, 3000.0, 1.0, &options, &mut expected_n, &mut work).unwrap();
                let h = ricemath_combustion::mixture_h_r(&species, &expected_n, state.t).unwrap(); let entropy = ricemath_combustion::mixture_s_r(&species, &expected_n, state.t, 1.0).unwrap();
                macro_rules! equilibrium { ($call:ident, $core:ident, $target:expr) => {
                    let mut cn = std::vec![0.0; species.len()]; let mut cw = work.clone(); let mut nn = cn.clone(); let mut ww = cw.clone();
                    let expected = ricemath_combustion::$core(&system, $target, 1.0, &options, &mut nn, &mut ww).unwrap();
                    let mut out = RmCombustionEquilibrium { t: -1.0, n_total: -1.0, iterations: 0 };
                    // SAFETY: all descriptors and buffers remain valid and disjoint.
                    assert_eq!(unsafe { $call(csystem, $target, 1.0, coptions, cn.as_mut_ptr(), cn.len(), cw.as_mut_ptr(), cw.len(), &raw mut out, &raw mut detail) }, 0);
                    assert_eq!(out.t.to_bits(), expected.t.to_bits()); assert_eq!(out.n_total.to_bits(), expected.n_total.to_bits()); assert_eq!(out.iterations, expected.iterations);
                    assert!(cn.iter().zip(nn).all(|(a,b)| a.to_bits() == b.to_bits()));
                }; }
                equilibrium!($tp, equilibrium_tp, 3000.0); equilibrium!($hp, equilibrium_hp, h); equilibrium!($sp, equilibrium_sp, entropy);
                use core::mem::{size_of, offset_of};
                assert_eq!(offset_of!(RmCombustionEquilibrium<$t>, t), 0); assert_eq!(offset_of!(RmCombustionEquilibrium<$t>, n_total), size_of::<$t>());
                assert_eq!(offset_of!(RmCombustionEquilibrium<$t>, iterations), 2 * size_of::<$t>());
                assert_eq!(size_of::<RmCombustionEquilibrium<$t>>(), if size_of::<$t>() == 8 { 24 } else { 12 });
            }
        };
    }
    group_tests!(group_f64, f64, "../../tests/fixtures/cases.tsv", rm_combustion_equilibrium_work_len, rm_combustion_mixture_cp_r, rm_combustion_mixture_h_r, rm_combustion_mixture_s_r, rm_combustion_temperature_from_enthalpy, rm_combustion_temperature_from_entropy, rm_combustion_equilibrium_tp, rm_combustion_equilibrium_hp, rm_combustion_equilibrium_sp);
    group_tests!(group_f32, f32, "../../tests/fixtures/cases_f32.tsv", rm_combustion_equilibrium_work_len_f32, rm_combustion_mixture_cp_r_f32, rm_combustion_mixture_h_r_f32, rm_combustion_mixture_s_r_f32, rm_combustion_temperature_from_enthalpy_f32, rm_combustion_temperature_from_entropy_f32, rm_combustion_equilibrium_tp_f32, rm_combustion_equilibrium_hp_f32, rm_combustion_equilibrium_sp_f32);
    #[rustfmt::skip]
    macro_rules! dense_tests {
        ($test:ident, $t:ty, $call:ident, $fixture:literal) => {
            #[test]
            fn $test() {
                let row = include_str!($fixture).lines().find(|r| r.starts_with("solve_dense\tm3\t-\t")).unwrap();
                let inputs = row.split('\t').nth(3).unwrap();
                let values = |key| inputs.split(';').find_map(|p| p.strip_prefix(key)).unwrap().split(',').map(|v| v.parse::<$t>().unwrap()).collect::<std::vec::Vec<_>>();
                let mut a = values("a="); let mut b = values("b=");
                let mut ca = a.clone(); let mut cb = b.clone();
                ricemath_combustion::solve_dense(3, &mut ca, &mut cb).unwrap();
                let mut detail = fault_of(&Error::Singular, &[]).detail();
                // SAFETY: disjoint vectors have the stated lengths and detail is writable.
                let code = unsafe { $call(3, a.as_mut_ptr(), a.len(), b.as_mut_ptr(), b.len(), &raw mut detail) };
                assert_eq!(code, 0); assert_eq!(detail, RmCombustionErrorDetail::default());
                assert!(a.iter().zip(ca).all(|(x,y)| x.to_bits() == y.to_bits()));
                assert!(b.iter().zip(cb).all(|(x,y)| x.to_bits() == y.to_bits()));
                let before = b.clone();
                // SAFETY: valid buffers; null optional detail is permitted.
                let no_detail = unsafe { $call(0, a.as_mut_ptr(), a.len(), b.as_mut_ptr(), b.len(), core::ptr::null_mut()) };
                assert_eq!(no_detail, RM_COMBUSTION_INVALID_INPUT + 512);
                // SAFETY: buffers are valid; zero n fails validation before mutation.
                let code = unsafe { $call(0, a.as_mut_ptr(), a.len(), b.as_mut_ptr(), b.len(), &raw mut detail) };
                assert_eq!(code, RM_COMBUSTION_INVALID_INPUT + 512);
                assert_eq!(detail.field, text("a"));
                assert_eq!(detail.reason, text("must hold n * n finite values, n at least 1"));
                assert!(b.iter().zip(&before).all(|(x,y)| x.to_bits() == y.to_bits()));
                // SAFETY: null pointers are checked before buffers are borrowed.
                let code = unsafe { $call(0, a.as_mut_ptr(), a.len(), core::ptr::null_mut(), b.len(), &raw mut detail) };
                assert_eq!(code, RM_COMBUSTION_NULL_POINTER + 1024);
                assert_eq!(detail.field, text("b")); assert_eq!(detail.reason, text("the pointer is null"));
                // SAFETY: null detail is permitted; the null buffer is rejected.
                let absent = unsafe { $call(0, a.as_mut_ptr(), a.len(), core::ptr::null_mut(), b.len(), core::ptr::null_mut()) };
                assert_eq!(absent, code);
            }
        };
    }
    dense_tests!(
        dense_f64,
        f64,
        rm_combustion_solve_dense,
        "../../tests/fixtures/cases.tsv"
    );
    dense_tests!(
        dense_f32,
        f32,
        rm_combustion_solve_dense_f32,
        "../../tests/fixtures/cases_f32.tsv"
    );
    #[rustfmt::skip]
    #[test]
    fn detail_layout() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmCombustionErrorDetail>(), 208);
        assert_eq!([offset_of!(RmCombustionErrorDetail, code), offset_of!(RmCombustionErrorDetail, set), offset_of!(RmCombustionErrorDetail, expected), offset_of!(RmCombustionErrorDetail, found), offset_of!(RmCombustionErrorDetail, index), offset_of!(RmCombustionErrorDetail, expected_value), offset_of!(RmCombustionErrorDetail, found_value), offset_of!(RmCombustionErrorDetail, field), offset_of!(RmCombustionErrorDetail, reason)], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
    }
    #[rustfmt::skip]
    #[test]
    fn errors_and_fixed_functions() {
        let params: &[&[&str]] = &[&["temperature", "t"], &["b"]];
        let cases = [
            (Error::InvalidInput { name: "b", reason: "bad" }, 513),
            (Error::OutOfRange { name: "t" }, 258),
            (Error::NoSolution { reason: "none" }, 3),
            (Error::NoConvergence { iterations: 123 }, 4),
            (Error::Singular, 5),
        ];
        for (e, code) in cases { assert_eq!(error_code(&e, params), code); assert_eq!(fault_of(&e, params).detail().code, code); }
        let detail = fault_of(&Error::NoConvergence { iterations: 123 }, params).detail();
        assert_eq!((detail.set, detail.index), (RM_COMBUSTION_DETAIL_INDEX, 123));
        assert_eq!(text::<4>("abé"), text::<4>("ab"));
        assert_eq!(text::<5>("abé"), [97, 98, c_char::from_ne_bytes([195]), c_char::from_ne_bytes([169]), 0]);
        assert_eq!(rm_combustion_error_kind(513), 1);
        // SAFETY: fixed functions return static nul-terminated strings.
        assert_eq!(unsafe { core::ffi::CStr::from_ptr(rm_combustion_error_kind_name(513)) }, c"invalid_input");
        // SAFETY: fixed functions return static nul-terminated strings.
        assert_eq!(unsafe { core::ffi::CStr::from_ptr(rm_combustion_error_kind_name(255)) }, c"unknown");
        // SAFETY: version is a static nul-terminated string.
        assert_eq!(unsafe { core::ffi::CStr::from_ptr(rm_combustion_version()) }.to_bytes(), ricemath_combustion::VERSION.as_bytes());
        #[cfg(feature = "std")]
        {
            let result: Result<(), Fault> = run(&[], || panic!("test panic"));
            assert_eq!(result.unwrap_err().detail().reason, text("the library had an internal error"));
        }
        let result: Result<(), Fault> = run(&[(false, "n"), (true, "a"), (true, "b")], || panic!("must not call"));
        assert_eq!(result.unwrap_err().code, 518);
    }
}
