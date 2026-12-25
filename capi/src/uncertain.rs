//! Optional C calls for numbers with an uncertainty: `_u` and `_propagate` forms.
//!
//! A program that uses only the plain calls never needs these names; they are declared in
//! `ricemath_combustion_uncertain.h`, not in the plain header. The layout of the types is frozen.
use super::{
    Fault, RM_COMBUSTION_UNKNOWN_ERROR, RmCombustionErrorDetail, fault_of, finish, put, run,
};
use core::ffi::c_char;
use ricemath_combustion::Float;
use ricemath_combustion::uncertain::{
    Field, Measured, Propagated, PropagatedField, Unavailable, Uncertain, UncertainError,
};

/// Error kind: a standard deviation is negative, infinite or NaN.
pub const RM_COMBUSTION_BAD_STD_DEV: i32 = 9;
/// Error kind: the correlation matrix is not valid.
pub const RM_COMBUSTION_BAD_CORRELATION: i32 = 10;
/// Error kind: the only output (or each output) is unavailable.
pub const RM_COMBUSTION_UNAVAILABLE: i32 = 11;
/// Note kind: the result is valid, an input is within 2 standard deviations of its limit.
pub const RM_COMBUSTION_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output is unavailable (value and standard deviation are NaN).
pub const RM_COMBUSTION_NOTE_UNAVAILABLE: i32 = 2;

/// One measured input: a value and its standard deviation (frozen layout).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation, 0 for an exact input.
    pub std_dev: T,
}

/// One measured output: value, standard deviation and a note (frozen layout).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// The value (the bits of the plain result).
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// 0, or kind + 256 * (input position + 1).
    pub note: i32,
}

/// Outputs of the uncertain Chapman-Jouguet call.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCombustionDetonationU<T> {
    /// Wave Mach number.
    pub mach: RmMeasuredOut<T>,
    /// Pressure ratio p2/p1.
    pub p_ratio: RmMeasuredOut<T>,
    /// Density ratio.
    pub rho_ratio: RmMeasuredOut<T>,
    /// Temperature ratio.
    pub t_ratio: RmMeasuredOut<T>,
}
/// Outputs of the uncertain normal-shock call.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCombustionShockU<T> {
    /// Downstream Mach number.
    pub mach: RmMeasuredOut<T>,
    /// Static pressure ratio.
    pub p_ratio: RmMeasuredOut<T>,
    /// Density ratio.
    pub rho_ratio: RmMeasuredOut<T>,
    /// Temperature ratio.
    pub t_ratio: RmMeasuredOut<T>,
    /// Stagnation pressure ratio.
    pub p0_ratio: RmMeasuredOut<T>,
}
/// Outputs of the uncertain reflected-shock call.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCombustionReflectedShockU<T> {
    /// Reflected Mach number.
    pub mach: RmMeasuredOut<T>,
    /// Pressure ratio.
    pub p_ratio: RmMeasuredOut<T>,
    /// Density ratio.
    pub rho_ratio: RmMeasuredOut<T>,
    /// Temperature ratio.
    pub t_ratio: RmMeasuredOut<T>,
}

const NOTE_NONE: &[u8] = b"nothing to report\0";
const NOTE_NEAR: &[u8] =
    b"near_limit: an input is within 2 standard deviations of its limit; the result is valid\0";
const NOTE_UNAV: &[u8] =
    b"unavailable: no correct standard deviation for this output; value and std_dev are NaN\0";
const NOTE_UNKNOWN: &[u8] = b"unknown note\0";

/// Gives a static text for a note: its kind (the input position is `note / 256`, 1-based).
#[unsafe(no_mangle)]
pub extern "C" fn rm_combustion_note_text(note: i32) -> *const c_char {
    let text = match note & 255 {
        0 if note == 0 => NOTE_NONE,
        RM_COMBUSTION_NOTE_NEAR_LIMIT => NOTE_NEAR,
        RM_COMBUSTION_NOTE_UNAVAILABLE => NOTE_UNAV,
        _ => NOTE_UNKNOWN,
    };
    text.as_ptr().cast()
}

fn coded(kind: i32, position: usize) -> i32 {
    i32::try_from(position)
        .ok()
        .and_then(|p| p.checked_add(1)?.checked_mul(256)?.checked_add(kind))
        .unwrap_or(kind)
}

fn position_of(name: &str, names: &[&str]) -> usize {
    names.iter().position(|n| *n == name).unwrap_or(usize::MAX)
}

fn position_in_reason(reason: &str, names: &[&str]) -> usize {
    names
        .iter()
        .position(|n| reason.ends_with(*n))
        .unwrap_or(usize::MAX)
}

fn fault_u(e: UncertainError, names: &[&'static str], params: &[&[&str]]) -> Fault {
    match e {
        UncertainError::Plain(p) => fault_of(&p, params),
        UncertainError::BadStdDev { input } => Fault {
            code: coded(RM_COMBUSTION_BAD_STD_DEV, position_of(input, names)),
            field: "std_dev",
            reason: ("std_dev is negative, infinite or NaN", None),
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: RM_COMBUSTION_BAD_CORRELATION,
            field: "corr",
            reason: (reason, None),
        },
        UncertainError::Unavailable(u) => unavailable_fault(u, names),
        _ => Fault {
            code: RM_COMBUSTION_UNKNOWN_ERROR,
            field: "",
            reason: ("unknown error", None),
        },
    }
}

fn unavailable_fault(u: Unavailable, names: &[&'static str]) -> Fault {
    Fault {
        code: coded(
            RM_COMBUSTION_UNAVAILABLE,
            position_in_reason(u.reason, names),
        ),
        field: "",
        reason: (u.reason, None),
    }
}

/// Checks each standard deviation, in input order.
fn check_sd<T: Float>(sd: &[T], names: &[&'static str]) -> Result<(), Fault> {
    for (i, s) in sd.iter().enumerate() {
        if !(s.is_finite() && *s >= T::ZERO) {
            return Err(Fault {
                code: coded(RM_COMBUSTION_BAD_STD_DEV, i),
                field: names.get(i).copied().unwrap_or("std_dev"),
                reason: ("std_dev is negative, infinite or NaN", None),
            });
        }
    }
    Ok(())
}

fn measured<T: Float, const N: usize>(
    x: [RmMeasured<T>; N],
    names: &[&'static str; N],
) -> Result<[Measured<T>; N], Fault> {
    let sd = x.map(|m| m.std_dev);
    check_sd(&sd, names)?;
    Ok(x.map(|m| Measured::new(m.value, m.std_dev).unwrap_or_else(|_| Measured::exact(m.value))))
}

fn out_of<T: Float>(u: Uncertain<T>, names: &[&'static str]) -> RmMeasuredOut<T> {
    let note = u.warning.map_or(0, |w| {
        coded(RM_COMBUSTION_NOTE_NEAR_LIMIT, position_of(w.input, names))
    });
    RmMeasuredOut {
        value: u.value,
        std_dev: u.std_dev,
        note,
    }
}

fn field_of<T: Float>(f: Field<T>, names: &[&'static str]) -> RmMeasuredOut<T> {
    match f {
        Ok(u) => out_of(u, names),
        Err(un) => RmMeasuredOut {
            value: T::NAN,
            std_dev: T::NAN,
            note: coded(
                RM_COMBUSTION_NOTE_UNAVAILABLE,
                position_in_reason(un.reason, names),
            ),
        },
    }
}

/// The error when each field is unavailable (no output is left).
fn none_left<T: Float>(fields: &[Field<T>], names: &[&'static str]) -> Result<(), Fault> {
    if let Some(Err(u)) = fields.first() {
        if fields.iter().all(Result::is_err) {
            return Err(unavailable_fault(*u, names));
        }
    }
    Ok(())
}

fn none_left_p<T: Float, const N: usize>(
    rows: &[PropagatedField<T, N>],
    names: &[&'static str],
) -> Result<(), Fault> {
    if let Some(Err(u)) = rows.first() {
        if rows.iter().all(Result::is_err) {
            return Err(unavailable_fault(*u, names));
        }
    }
    Ok(())
}

/// Reads `N` numbers from a caller array.
unsafe fn read_n<T: Float, const N: usize>(p: *const T) -> [T; N] {
    // SAFETY: the caller guarantees `N` readable numbers; the pointer is checked non-null.
    let s = unsafe { core::slice::from_raw_parts(p, N) };
    let mut out = [T::ZERO; N];
    for (slot, v) in out.iter_mut().zip(s) {
        *slot = *v;
    }
    out
}

/// Reads an optional `N` x `N` row-major correlation matrix.
unsafe fn read_corr<T: Float, const N: usize>(p: *const T) -> Option<[[T; N]; N]> {
    if p.is_null() {
        return None;
    }
    // SAFETY: the caller guarantees `N * N` readable numbers; the pointer is non-null.
    let s = unsafe { core::slice::from_raw_parts(p, N * N) };
    let mut out = [[T::ZERO; N]; N];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, slot) in row.iter_mut().enumerate() {
            *slot = s.get(i * N + j).copied().unwrap_or(T::NAN);
        }
    }
    Some(out)
}

/// Writes the rows of a `_propagate` call (all checks are done: nothing can fail here).
unsafe fn write_prop<T: Float, const N: usize, const M: usize>(
    rows: &[PropagatedField<T, N>; M],
    names: &[&'static str],
    out_value: *mut T,
    out_std_dev: *mut T,
    out_note: *mut i32,
    out_grad: *mut T,
) {
    // SAFETY: the caller guarantees `M` writable numbers in each output array.
    let v = unsafe { core::slice::from_raw_parts_mut(out_value, M) };
    // SAFETY: as above.
    let s = unsafe { core::slice::from_raw_parts_mut(out_std_dev, M) };
    // SAFETY: as above.
    let n = unsafe { core::slice::from_raw_parts_mut(out_note, M) };
    let mut g: &mut [T] = &mut [];
    if !out_grad.is_null() {
        // SAFETY: when given, the gradient has `M * N` writable numbers.
        g = unsafe { core::slice::from_raw_parts_mut(out_grad, M * N) };
    }
    for (m, row) in rows.iter().enumerate() {
        let (value, std_dev, note, grad): (T, T, i32, [T; N]) = match row {
            Ok(Propagated { output, gradient }) => {
                let o = out_of(*output, names);
                (o.value, o.std_dev, o.note, *gradient)
            }
            Err(u) => (
                T::NAN,
                T::NAN,
                coded(
                    RM_COMBUSTION_NOTE_UNAVAILABLE,
                    position_in_reason(u.reason, names),
                ),
                [T::NAN; N],
            ),
        };
        if let Some(x) = v.get_mut(m) {
            *x = value;
        }
        if let Some(x) = s.get_mut(m) {
            *x = std_dev;
        }
        if let Some(x) = n.get_mut(m) {
            *x = note;
        }
        if let Some(dst) = g.get_mut(m * N..(m + 1) * N) {
            for (d, x) in dst.iter_mut().zip(grad) {
                *d = x;
            }
        }
    }
}

/// One real output: `_u`, `_propagate` and the f32 forms.
macro_rules! unc_one {
    ($t:ty, $fu:ident, $fp:ident, $rust_u:path, $rust_p:path,
     [$($p:ident),+] $(, flag $fl:ident)?) => {
        /// Uncertain call: one `rm_measured` for each real input, in the order of the plain call.
        /// # Safety
        /// `out` must be writable; `detail` is null or writable and disjoint.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fu(
            $($p: RmMeasured<$t>,)+ $($fl: i32,)?
            out: *mut RmMeasuredOut<$t>, detail: *mut RmCombustionErrorDetail,
        ) -> i32 {
            let result = run(
                &[$((false, stringify!($p)),)+ $((false, stringify!($fl)),)? (out.is_null(), "out")],
                || {
                    let names: &[&'static str] = &[$(stringify!($p)),+];
                    let params: &[&[&str]] = &[$(&[stringify!($p)],)+ $(&[stringify!($fl)],)?];
                    let [$($p),+] = measured([$($p),+], &[$(stringify!($p)),+])?;
                    let r = $rust_u($($p),+ $(, $fl != 0)?).map_err(|e| fault_u(e, names, params))?;
                    // SAFETY: `out` is checked non-null; the caller guarantees it is writable.
                    unsafe { put(Ok(out_of(r, names)), out) }
                },
            );
            // SAFETY: `detail` is null or writable.
            unsafe { finish(result, detail) }
        }
        /// Lower-level form: arrays of values and standard deviations, an optional
        /// `n x n` row-major correlation matrix (NULL: independent), output arrays and an
        /// optional gradient (`out_grad`, NULL allowed).
        /// # Safety
        /// Each array must have the length that the header gives; `detail` is null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fp(
            value: *const $t, std_dev: *const $t, corr: *const $t, $($fl: i32,)?
            out_value: *mut $t, out_std_dev: *mut $t, out_note: *mut i32, out_grad: *mut $t,
            detail: *mut RmCombustionErrorDetail,
        ) -> i32 {
            let result = run(
                &[(value.is_null(), "value"), (std_dev.is_null(), "std_dev"), (false, "corr"),
                  $((false, stringify!($fl)),)?
                  (out_value.is_null(), "out_value"), (out_std_dev.is_null(), "out_std_dev"),
                  (out_note.is_null(), "out_note"), (false, "out_grad")],
                || {
                    let names: &[&'static str] = &[$(stringify!($p)),+];
                    let params: &[&[&str]] = &[$(&[stringify!($p)],)+ $(&[stringify!($fl)],)?];
                    // SAFETY: the pointers are checked non-null; the caller sets the lengths.
                    let x = unsafe { read_n::<$t, { names_len!($($p),+) }>(value) };
                    // SAFETY: as above.
                    let sd = unsafe { read_n::<$t, { names_len!($($p),+) }>(std_dev) };
                    // SAFETY: `corr` is NULL or has n * n numbers.
                    let c = unsafe { read_corr::<$t, { names_len!($($p),+) }>(corr) };
                    check_sd(&sd, names)?;
                    let r = $rust_p(x, sd, $($fl != 0,)? c.as_ref())
                        .map_err(|e| fault_u(e, names, params))?;
                    // SAFETY: the outputs are checked non-null (gradient: if given).
                    unsafe { write_prop(&[Ok(r)], names, out_value, out_std_dev, out_note, out_grad) };
                    Ok(())
                },
            );
            // SAFETY: `detail` is null or writable.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! names_len {
    ($($p:ident),+) => { <[()]>::len(&[$(names_len!(@one $p)),+]) };
    (@one $p:ident) => { () };
}

/// Several real outputs in a result struct, one `rm_measured_out` for each field.
macro_rules! unc_many {
    ($t:ty, $fu:ident, $fp:ident, $rust_u:path, $rust_p:path, $st:ident,
     [$($p:ident),+], { $($cf:ident: $rf:ident),+ }) => {
        /// Uncertain call: one `rm_measured` for each real input; one `rm_measured_out` for each
        /// field of the result. An unavailable output has note kind 2; the call is a failure only
        /// when no output is left.
        /// # Safety
        /// `out` must be writable; `detail` is null or writable and disjoint.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fu(
            $($p: RmMeasured<$t>,)+ out: *mut $st<$t>, detail: *mut RmCombustionErrorDetail,
        ) -> i32 {
            let result = run(
                &[$((false, stringify!($p)),)+ (out.is_null(), "out")],
                || {
                    let names: &[&'static str] = &[$(stringify!($p)),+];
                    let params: &[&[&str]] = &[$(&[stringify!($p)],)+];
                    let [$($p),+] = measured([$($p),+], &[$(stringify!($p)),+])?;
                    let r = $rust_u($($p),+).map_err(|e| fault_u(e, names, params))?;
                    let fields = [$(r.$rf),+];
                    none_left(&fields, names)?;
                    let [$($cf),+] = fields.map(|f| field_of(f, names));
                    // SAFETY: `out` is checked non-null; the caller guarantees it is writable.
                    unsafe { put(Ok($st { $($cf),+ }), out) }
                },
            );
            // SAFETY: `detail` is null or writable.
            unsafe { finish(result, detail) }
        }
        /// Lower-level form: arrays, an optional correlation matrix, output arrays (one row for
        /// each output) and an optional gradient (outputs x inputs, row-major).
        /// # Safety
        /// Each array must have the length that the header gives; `detail` is null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fp(
            value: *const $t, std_dev: *const $t, corr: *const $t,
            out_value: *mut $t, out_std_dev: *mut $t, out_note: *mut i32, out_grad: *mut $t,
            detail: *mut RmCombustionErrorDetail,
        ) -> i32 {
            let result = run(
                &[(value.is_null(), "value"), (std_dev.is_null(), "std_dev"), (false, "corr"),
                  (out_value.is_null(), "out_value"), (out_std_dev.is_null(), "out_std_dev"),
                  (out_note.is_null(), "out_note"), (false, "out_grad")],
                || {
                    let names: &[&'static str] = &[$(stringify!($p)),+];
                    let params: &[&[&str]] = &[$(&[stringify!($p)],)+];
                    // SAFETY: the pointers are checked non-null; the caller sets the lengths.
                    let x = unsafe { read_n::<$t, { names_len!($($p),+) }>(value) };
                    // SAFETY: as above.
                    let sd = unsafe { read_n::<$t, { names_len!($($p),+) }>(std_dev) };
                    // SAFETY: `corr` is NULL or has n * n numbers.
                    let c = unsafe { read_corr::<$t, { names_len!($($p),+) }>(corr) };
                    check_sd(&sd, names)?;
                    let rows = $rust_p(x, sd, c.as_ref()).map_err(|e| fault_u(e, names, params))?;
                    none_left_p(&rows, names)?;
                    // SAFETY: the outputs are checked non-null (gradient: if given).
                    unsafe { write_prop(&rows, names, out_value, out_std_dev, out_note, out_grad) };
                    Ok(())
                },
            );
            // SAFETY: `detail` is null or writable.
            unsafe { finish(result, detail) }
        }
    };
}

macro_rules! one_pair {
    ($fu:ident, $fu32:ident, $fp:ident, $fp32:ident, $ru:path, $rp:path,
     [$($p:ident),+] $(, flag $fl:ident)?) => {
        unc_one!(f64, $fu, $fp, $ru, $rp, [$($p),+] $(, flag $fl)?);
        unc_one!(f32, $fu32, $fp32, $ru, $rp, [$($p),+] $(, flag $fl)?);
    };
}

macro_rules! many_pair {
    ($fu:ident, $fu32:ident, $fp:ident, $fp32:ident, $ru:path, $rp:path, $st:ident,
     [$($p:ident),+], $fields:tt) => {
        unc_many!(f64, $fu, $fp, $ru, $rp, $st, [$($p),+], $fields);
        unc_many!(f32, $fu32, $fp32, $ru, $rp, $st, [$($p),+], $fields);
    };
}

use ricemath_combustion::rocket_gamma as rg;
use ricemath_combustion::{falloff as fo, flame, reaction as rx, reflected_shock as rs};

one_pair!(
    rm_combustion_arrhenius_rate_u,
    rm_combustion_arrhenius_rate_f32_u,
    rm_combustion_arrhenius_rate_propagate,
    rm_combustion_arrhenius_rate_f32_propagate,
    rx::arrhenius_rate_u,
    rx::arrhenius_rate_propagate,
    [a, b, ea_r, t]
);
one_pair!(
    rm_combustion_reverse_rate_constant_u,
    rm_combustion_reverse_rate_constant_f32_u,
    rm_combustion_reverse_rate_constant_propagate,
    rm_combustion_reverse_rate_constant_f32_propagate,
    rx::reverse_rate_constant_u,
    rx::reverse_rate_constant_propagate,
    [kf, ln_kc]
);
one_pair!(
    rm_combustion_falloff_rate_lindemann_u,
    rm_combustion_falloff_rate_lindemann_f32_u,
    rm_combustion_falloff_rate_lindemann_propagate,
    rm_combustion_falloff_rate_lindemann_f32_propagate,
    fo::falloff_rate_lindemann_u,
    fo::falloff_rate_lindemann_propagate,
    [k0, kinf, m]
);
/// Flat-argument form of `falloff_rate_troe_u` for the C calls (`t2` is read only with `has_t2`).
#[expect(
    clippy::too_many_arguments,
    reason = "one argument for each input of the C call"
)]
fn troe_flat_u<T: Float>(
    k0: Measured<T>,
    kinf: Measured<T>,
    m: Measured<T>,
    t: Measured<T>,
    a: Measured<T>,
    t3: Measured<T>,
    t1: Measured<T>,
    t2: Measured<T>,
    has_t2: bool,
) -> Result<Uncertain<T>, UncertainError> {
    fo::falloff_rate_troe_u(
        k0,
        kinf,
        m,
        t,
        [a, t3, t1],
        if has_t2 { Some(t2) } else { None },
    )
}

/// Flat-argument form of `falloff_rate_sri_u` for the C calls.
#[expect(
    clippy::too_many_arguments,
    reason = "one argument for each input of the C call"
)]
fn sri_flat_u<T: Float>(
    k0: Measured<T>,
    kinf: Measured<T>,
    m: Measured<T>,
    t: Measured<T>,
    a: Measured<T>,
    b: Measured<T>,
    c: Measured<T>,
    d: Measured<T>,
    e: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    fo::falloff_rate_sri_u(k0, kinf, m, t, [a, b, c, d, e])
}

one_pair!(
    rm_combustion_falloff_rate_troe_u,
    rm_combustion_falloff_rate_troe_f32_u,
    rm_combustion_falloff_rate_troe_propagate,
    rm_combustion_falloff_rate_troe_f32_propagate,
    troe_flat_u,
    fo::falloff_rate_troe_propagate,
    [k0, kinf, m, t, a, t3, t1, t2],
    flag has_t2
);
one_pair!(
    rm_combustion_falloff_rate_sri_u,
    rm_combustion_falloff_rate_sri_f32_u,
    rm_combustion_falloff_rate_sri_propagate,
    rm_combustion_falloff_rate_sri_f32_propagate,
    sri_flat_u,
    fo::falloff_rate_sri_propagate,
    [k0, kinf, m, t, a, b, c, d, e]
);
one_pair!(
    rm_combustion_characteristic_velocity_u,
    rm_combustion_characteristic_velocity_f32_u,
    rm_combustion_characteristic_velocity_propagate,
    rm_combustion_characteristic_velocity_f32_propagate,
    rg::characteristic_velocity_u,
    rg::characteristic_velocity_propagate,
    [gamma, r_specific, t_c]
);
one_pair!(
    rm_combustion_thrust_coefficient_u,
    rm_combustion_thrust_coefficient_f32_u,
    rm_combustion_thrust_coefficient_propagate,
    rm_combustion_thrust_coefficient_f32_propagate,
    rg::thrust_coefficient_u,
    rg::thrust_coefficient_propagate,
    [gamma, pe_pc, pa_pc, area_ratio]
);
one_pair!(
    rm_combustion_exhaust_velocity_u,
    rm_combustion_exhaust_velocity_f32_u,
    rm_combustion_exhaust_velocity_propagate,
    rm_combustion_exhaust_velocity_f32_propagate,
    rg::exhaust_velocity_u,
    rg::exhaust_velocity_propagate,
    [gamma, r_specific, t_c, pe_pc]
);
one_pair!(
    rm_combustion_area_ratio_from_mach_u,
    rm_combustion_area_ratio_from_mach_f32_u,
    rm_combustion_area_ratio_from_mach_propagate,
    rm_combustion_area_ratio_from_mach_f32_propagate,
    rg::area_ratio_from_mach_u,
    rg::area_ratio_from_mach_propagate,
    [gamma, mach]
);
one_pair!(
    rm_combustion_pressure_ratio_from_mach_u,
    rm_combustion_pressure_ratio_from_mach_f32_u,
    rm_combustion_pressure_ratio_from_mach_propagate,
    rm_combustion_pressure_ratio_from_mach_f32_propagate,
    rg::pressure_ratio_from_mach_u,
    rg::pressure_ratio_from_mach_propagate,
    [gamma, mach]
);
one_pair!(rm_combustion_mach_from_area_ratio_u, rm_combustion_mach_from_area_ratio_f32_u,
    rm_combustion_mach_from_area_ratio_propagate, rm_combustion_mach_from_area_ratio_f32_propagate,
    rg::mach_from_area_ratio_u, rg::mach_from_area_ratio_propagate, [gamma, area_ratio], flag supersonic);
one_pair!(
    rm_combustion_mach_from_shock_pressure_ratio_u,
    rm_combustion_mach_from_shock_pressure_ratio_f32_u,
    rm_combustion_mach_from_shock_pressure_ratio_propagate,
    rm_combustion_mach_from_shock_pressure_ratio_f32_propagate,
    rg::mach_from_shock_pressure_ratio_u,
    rg::mach_from_shock_pressure_ratio_propagate,
    [gamma, p2_p1]
);

many_pair!(rm_combustion_cj_detonation_u, rm_combustion_cj_detonation_f32_u,
    rm_combustion_cj_detonation_propagate, rm_combustion_cj_detonation_f32_propagate,
    flame::cj_detonation_u, flame::cj_detonation_propagate, RmCombustionDetonationU,
    [gamma, q_rt], { mach: mach, p_ratio: pressure_ratio, rho_ratio: density_ratio, t_ratio: temperature_ratio });
many_pair!(rm_combustion_reflected_shock_u, rm_combustion_reflected_shock_f32_u,
    rm_combustion_reflected_shock_propagate, rm_combustion_reflected_shock_f32_propagate,
    rs::reflected_shock_u, rs::reflected_shock_propagate, RmCombustionReflectedShockU,
    [gamma, mach], { mach: mach_reflected, p_ratio: pressure_ratio, rho_ratio: density_ratio, t_ratio: temperature_ratio });
many_pair!(rm_combustion_normal_shock_u, rm_combustion_normal_shock_f32_u,
    rm_combustion_normal_shock_propagate, rm_combustion_normal_shock_f32_propagate,
    rg::normal_shock_u, rg::normal_shock_propagate, RmCombustionShockU,
    [gamma, mach], { mach: mach_downstream, p_ratio: pressure_ratio, rho_ratio: density_ratio,
        t_ratio: temperature_ratio, p0_ratio: stagnation_pressure_ratio });
