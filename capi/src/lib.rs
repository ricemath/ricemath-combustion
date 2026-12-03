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
impl Default for RmCombustionErrorDetail {
    fn default() -> Self {
        Self {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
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
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let (kind, field, reason, index) = match *e {
        Error::InvalidInput { name, reason } => (RM_COMBUSTION_INVALID_INPUT, name, reason, None),
        Error::OutOfRange { name } => (
            RM_COMBUSTION_OUT_OF_RANGE,
            name,
            "is outside the temperature range of the species data",
            None,
        ),
        Error::NoSolution { reason } => (RM_COMBUSTION_NO_SOLUTION, "", reason, None),
        Error::NoConvergence { iterations } => (
            RM_COMBUSTION_NO_CONVERGENCE,
            "",
            "iteration limit reached",
            Some(u64::from(iterations)),
        ),
        Error::Singular => (
            RM_COMBUSTION_SINGULAR,
            "",
            "the linear system is singular",
            None,
        ),
        _ => (RM_COMBUSTION_UNKNOWN_ERROR, "", "unknown error", None),
    };
    Fault {
        code: positioned(kind, field, params),
        field,
        reason: (reason, index),
    }
}
fn run<T>(
    pointers: &[(bool, &'static str)],
    call: impl FnOnce() -> Result<T, Fault>,
) -> Result<T, Fault> {
    if let Some((position, &(_, field))) = pointers.iter().enumerate().find(|(_, (null, _))| *null)
    {
        return Err(Fault {
            code: i32::try_from(position)
                .ok()
                .and_then(|p| (p + 1).checked_mul(256))
                .unwrap_or(0)
                + RM_COMBUSTION_NULL_POINTER,
            field,
            reason: ("the pointer is null", None),
        });
    }
    #[cfg(feature = "std")]
    {
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)).unwrap_or(Err(Fault {
            code: RM_COMBUSTION_PANIC,
            field: "",
            reason: ("the library had an internal error", None),
        }))
    }
    #[cfg(not(feature = "std"))]
    {
        call()
    }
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
macro_rules! abi {
    (size, $t:ty) => { usize };
    (buffer, $t:ty) => { *mut $t };
}
macro_rules! null {
    ($p:ident, size) => {
        false
    };
    ($p:ident, buffer) => {
        $p.is_null()
    };
}
macro_rules! names {
    ($p:ident) => {
        &[stringify!($p)]
    };
}
macro_rules! export {
    ($doc:literal, $f:ident, $g:ident, ($($p:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        /// # Safety
        /// Buffers must be aligned, initialized, disjoint, and valid for their lengths.
        /// Mutable buffers may change on a core error. Lengths must fit isize in bytes.
        /// Detail may be null; otherwise it must be writable and disjoint from buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($p: abi!($kind, f64)),*, detail: *mut RmCombustionErrorDetail) -> i32 {
            let result = run(&[$((null!($p, $kind), stringify!($p))),*], || {
                let params: &[&[&str]] = &[$(names!($p)),*];
                // SAFETY: pointers were checked; remaining buffer obligations belong to the caller.
                unsafe { $body($($p),*) }.map_err(|e| fault_of(&e, params))
            });
            // SAFETY: detail is null or a writable disjoint struct.
            unsafe { finish(result, detail) }
        }
        #[doc = $doc]
        /// # Safety
        /// Buffers must be aligned, initialized, disjoint, and valid for their lengths.
        /// Mutable buffers may change on a core error. Lengths must fit isize in bytes.
        /// Detail may be null; otherwise it must be writable and disjoint from buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $g($($p: abi!($kind, f32)),*, detail: *mut RmCombustionErrorDetail) -> i32 {
            let result = run(&[$((null!($p, $kind), stringify!($p))),*], || {
                let params: &[&[&str]] = &[$(names!($p)),*];
                // SAFETY: pointers were checked; remaining buffer obligations belong to the caller.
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
pub extern "C" fn rm_combustion_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns a static nul-terminated error kind name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_combustion_error_kind_name(code: i32) -> *const c_char {
    match rm_combustion_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"out_of_range",
        3 => c"no_solution",
        4 => c"no_convergence",
        5 => c"singular",
        6 => c"null_pointer",
        7 => c"panic",
        8 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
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
pub extern "C" fn rm_combustion_version() -> *const c_char {
    VERSION.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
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
                let mut detail = RmCombustionErrorDetail::default();
                // SAFETY: disjoint vectors have the stated lengths and detail is writable.
                let code = unsafe { $call(3, a.as_mut_ptr(), a.len(), b.as_mut_ptr(), b.len(), &raw mut detail) };
                assert_eq!(code, 0); assert_eq!(detail, RmCombustionErrorDetail::default());
                assert!(a.iter().zip(ca).all(|(x,y)| x.to_bits() == y.to_bits()));
                assert!(b.iter().zip(cb).all(|(x,y)| x.to_bits() == y.to_bits()));
                let before = b.clone();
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
    #[test]
    fn detail_layout() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmCombustionErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmCombustionErrorDetail, code),
                offset_of!(RmCombustionErrorDetail, set),
                offset_of!(RmCombustionErrorDetail, expected),
                offset_of!(RmCombustionErrorDetail, found),
                offset_of!(RmCombustionErrorDetail, index),
                offset_of!(RmCombustionErrorDetail, expected_value),
                offset_of!(RmCombustionErrorDetail, found_value),
                offset_of!(RmCombustionErrorDetail, field),
                offset_of!(RmCombustionErrorDetail, reason)
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
    }

    #[test]
    fn errors_and_fixed_functions() {
        let params: &[&[&str]] = &[&["temperature", "t"], &["b"]];
        let cases = [
            (
                Error::InvalidInput {
                    name: "b",
                    reason: "bad",
                },
                513,
            ),
            (Error::OutOfRange { name: "t" }, 258),
            (Error::NoSolution { reason: "none" }, 3),
            (Error::NoConvergence { iterations: 123 }, 4),
            (Error::Singular, 5),
        ];
        for (e, code) in cases {
            assert_eq!(error_code(&e, params), code);
            assert_eq!(fault_of(&e, params).detail().code, code);
        }
        let detail = fault_of(&Error::NoConvergence { iterations: 123 }, params).detail();
        assert_eq!(
            (detail.set, detail.index),
            (RM_COMBUSTION_DETAIL_INDEX, 123)
        );
        assert_eq!(text::<4>("abé"), text::<4>("ab"));
        assert_eq!(
            text::<5>("abé"),
            [
                97,
                98,
                c_char::from_ne_bytes([195]),
                c_char::from_ne_bytes([169]),
                0
            ]
        );
        assert_eq!(rm_combustion_error_kind(513), 1);
        // SAFETY: fixed functions return static nul-terminated strings.
        assert_eq!(
            unsafe { core::ffi::CStr::from_ptr(rm_combustion_error_kind_name(513)) },
            c"invalid_input"
        );
        // SAFETY: fixed functions return static nul-terminated strings.
        assert_eq!(
            unsafe { core::ffi::CStr::from_ptr(rm_combustion_error_kind_name(255)) },
            c"unknown"
        );
        // SAFETY: version is a static nul-terminated string.
        assert_eq!(
            unsafe { core::ffi::CStr::from_ptr(rm_combustion_version()) }.to_bytes(),
            ricemath_combustion::VERSION.as_bytes()
        );
        #[cfg(feature = "std")]
        {
            let result: Result<(), Fault> = run(&[], || panic!("test panic"));
            assert_eq!(
                result.unwrap_err().detail().reason,
                text("the library had an internal error")
            );
        }
        let result: Result<(), Fault> = run(&[(false, "n"), (true, "a"), (true, "b")], || {
            panic!("must not call")
        });
        assert_eq!(result.unwrap_err().code, 518);
    }
}
