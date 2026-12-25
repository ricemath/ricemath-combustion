//! Numbered call for numbers with an uncertainty: one measured number for each real input.
//!
//! Argument slots: the nominal values (function 36: then the flag), the standard deviations,
//! then the number of correlation slots (0, or N*N) and the matrix, row-major.
//! Result slots for each output: value, `std_dev`, kind (0 none, 1 `near_limit`, 2 unavailable),
//! then N gradient slots. One text line for each output is in the text buffer.
use super::{Fault, Reader, STATE, State};
use core::cell::RefCell;
use ricemath_combustion::rocket_gamma as rg;
use ricemath_combustion::uncertain::{Propagated, PropagatedField, UncertainError};
use ricemath_combustion::{Float, falloff as fo, flame, reaction as rx, reflected_shock as rs};
use ricemath_combustion_capi::{
    RM_COMBUSTION_BAD_CORRELATION, RM_COMBUSTION_BAD_STD_DEV, RM_COMBUSTION_UNAVAILABLE,
    RmCombustionErrorDetail,
};

std::thread_local! { static TEXT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) }; }

/// A failure of an uncertain call.
enum Failure {
    /// The call record is malformed or the core failed on the record.
    Bad(Fault),
    /// The uncertain layer or the core failed.
    Core(UncertainError),
}
impl From<Fault> for Failure {
    fn from(f: Fault) -> Self {
        Self::Bad(f)
    }
}
impl From<UncertainError> for Failure {
    fn from(f: UncertainError) -> Self {
        Self::Core(f)
    }
}

fn corr<T: Float, const N: usize>(r: &mut Reader<'_>) -> Result<Option<[[T; N]; N]>, Failure> {
    let count = r.count()?;
    if count == 0 {
        return Ok(None);
    }
    if count != N * N {
        return Err(Fault::BadCall("correlation needs N*N slots").into());
    }
    let mut m = [[T::ZERO; N]; N];
    for row in &mut m {
        for v in row.iter_mut() {
            *v = r.scalar()?;
        }
    }
    Ok(Some(m))
}

fn arr<T: Float, const N: usize>(r: &mut Reader<'_>) -> Result<[T; N], Fault> {
    let mut a = [T::ZERO; N];
    for v in &mut a {
        *v = r.scalar()?;
    }
    Ok(a)
}

fn push_row<T: Float, const N: usize>(
    p: &PropagatedField<T, N>,
    out: &mut Vec<f64>,
    text: &mut Vec<u8>,
) {
    match p {
        Ok(Propagated { output, gradient }) => {
            let kind = if output.warning.is_some() { 1.0 } else { 0.0 };
            out.extend([output.value.to_f64(), output.std_dev.to_f64(), kind]);
            out.extend(gradient.iter().map(|g| g.to_f64()));
            if let Some(w) = output.warning {
                text.extend(w.input.bytes());
            }
        }
        Err(u) => {
            out.extend([f64::NAN, f64::NAN, 2.0]);
            out.extend([f64::NAN; N]);
            text.extend(u.reason.bytes());
        }
    }
    text.push(b'\n');
}

fn one<T: Float, const N: usize>(
    v: Result<Propagated<T, N>, UncertainError>,
    out: &mut Vec<f64>,
    text: &mut Vec<u8>,
) -> Result<(), Failure> {
    push_row::<T, N>(&Ok(v?), out, text);
    Ok(())
}

fn many<T: Float, const N: usize, const M: usize>(
    v: Result<[PropagatedField<T, N>; M], UncertainError>,
    out: &mut Vec<f64>,
    text: &mut Vec<u8>,
) -> Result<(), Failure> {
    let rows = v?;
    if let Some(Err(u)) = rows.first() {
        if rows.iter().all(Result::is_err) {
            return Err(UncertainError::Unavailable(*u).into());
        }
    }
    for row in &rows {
        push_row(row, out, text);
    }
    Ok(())
}

macro_rules! go {
    ($r:ident, $out:ident, $text:ident, $t:ty, $n:literal, $kind:ident, $f:path) => {{
        let x = arr::<$t, $n>($r)?;
        let s = arr::<$t, $n>($r)?;
        let c = corr::<$t, $n>($r)?;
        $r.end()?;
        $kind($f(x, s, c.as_ref()), $out, $text)
    }};
}

fn dispatch<T: Float>(
    function: u32,
    r: &mut Reader<'_>,
    out: &mut Vec<f64>,
    text: &mut Vec<u8>,
) -> Result<(), Failure> {
    match function {
        16 | 25 | 26 => dispatch_low::<T>(function, r, out, text),
        _ => dispatch_high::<T>(function, r, out, text),
    }
}

fn dispatch_low<T: Float>(
    function: u32,
    r: &mut Reader<'_>,
    out: &mut Vec<f64>,
    text: &mut Vec<u8>,
) -> Result<(), Failure> {
    match function {
        16 => go!(
            r,
            out,
            text,
            T,
            2,
            many,
            flame::cj_detonation_propagate::<T>
        ),
        25 => go!(r, out, text, T, 4, one, rx::arrhenius_rate_propagate::<T>),
        26 => go!(
            r,
            out,
            text,
            T,
            2,
            one,
            rx::reverse_rate_constant_propagate::<T>
        ),
        _ => Err(Fault::BadCall("no uncertain form for this function").into()),
    }
}

fn dispatch_falloff<T: Float>(
    function: u32,
    r: &mut Reader<'_>,
    out: &mut Vec<f64>,
    text: &mut Vec<u8>,
) -> Result<(), Failure> {
    match function {
        40 => go!(
            r,
            out,
            text,
            T,
            3,
            one,
            fo::falloff_rate_lindemann_propagate::<T>
        ),
        41 => {
            let x = arr::<T, 8>(r)?;
            let has_t2 = r.flag()?;
            let s = arr::<T, 8>(r)?;
            let c = corr::<T, 8>(r)?;
            r.end()?;
            one(
                fo::falloff_rate_troe_propagate(x, s, has_t2, c.as_ref()),
                out,
                text,
            )
        }
        42 => go!(r, out, text, T, 9, one, fo::falloff_rate_sri_propagate::<T>),
        _ => Err(Fault::BadCall("no uncertain form for this function").into()),
    }
}

fn dispatch_high<T: Float>(
    function: u32,
    r: &mut Reader<'_>,
    out: &mut Vec<f64>,
    text: &mut Vec<u8>,
) -> Result<(), Failure> {
    match function {
        31 => go!(
            r,
            out,
            text,
            T,
            3,
            one,
            rg::characteristic_velocity_propagate::<T>
        ),
        32 => go!(
            r,
            out,
            text,
            T,
            4,
            one,
            rg::thrust_coefficient_propagate::<T>
        ),
        33 => go!(r, out, text, T, 4, one, rg::exhaust_velocity_propagate::<T>),
        34 => go!(
            r,
            out,
            text,
            T,
            2,
            one,
            rg::area_ratio_from_mach_propagate::<T>
        ),
        35 => go!(
            r,
            out,
            text,
            T,
            2,
            one,
            rg::pressure_ratio_from_mach_propagate::<T>
        ),
        36 => {
            let x = arr::<T, 2>(r)?;
            let flag = r.flag()?;
            let s = arr::<T, 2>(r)?;
            let c = corr::<T, 2>(r)?;
            r.end()?;
            one(
                rg::mach_from_area_ratio_propagate(x, s, flag, c.as_ref()),
                out,
                text,
            )
        }
        37 => go!(r, out, text, T, 2, many, rg::normal_shock_propagate::<T>),
        38 => go!(
            r,
            out,
            text,
            T,
            2,
            one,
            rg::mach_from_shock_pressure_ratio_propagate::<T>
        ),
        40..=42 => dispatch_falloff::<T>(function, r, out, text),
        50 => go!(r, out, text, T, 2, many, rs::reflected_shock_propagate::<T>),
        _ => Err(Fault::BadCall("no uncertain form for this function").into()),
    }
}

fn put(d: &mut RmCombustionErrorDetail, field: &str, reason: &str) {
    for (slot, b) in d.field.iter_mut().zip(field.bytes().take(31)) {
        *slot = core::ffi::c_char::from_ne_bytes([b]);
    }
    for (slot, b) in d.reason.iter_mut().zip(reason.bytes().take(127)) {
        *slot = core::ffi::c_char::from_ne_bytes([b]);
    }
}

fn detail_of(f: &Failure) -> RmCombustionErrorDetail {
    let mut d = RmCombustionErrorDetail::default();
    match f {
        Failure::Bad(Fault::BadCall(reason)) => {
            d.code = super::RM_COMBUSTION_WASM_BAD_CALL;
            put(&mut d, "", reason);
        }
        Failure::Bad(Fault::Core(e)) | Failure::Core(UncertainError::Plain(e)) => {
            d = ricemath_combustion_capi::fault_of(e, &[]).detail();
        }
        Failure::Core(e @ UncertainError::BadStdDev { .. }) => {
            d.code = RM_COMBUSTION_BAD_STD_DEV;
            put(&mut d, "std_dev", &e.to_string());
        }
        Failure::Core(e @ UncertainError::BadCorrelation { .. }) => {
            d.code = RM_COMBUSTION_BAD_CORRELATION;
            put(&mut d, "corr", &e.to_string());
        }
        Failure::Core(e) => {
            d.code = RM_COMBUSTION_UNAVAILABLE;
            put(&mut d, "", &e.to_string());
        }
    }
    d
}

/// Runs an uncertain call on the stored arguments; returns the status code.
pub(crate) fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|s| {
        let mut state = s.borrow_mut();
        let State { args, out, detail } = &mut *state;
        out.clear();
        let mut text = Vec::new();
        *detail = match dispatch::<T>(function, &mut Reader(args), out, &mut text) {
            Ok(()) => RmCombustionErrorDetail::default(),
            Err(f) => {
                out.clear();
                text.clear();
                detail_of(&f)
            }
        };
        text.push(0);
        TEXT.with(|t| *t.borrow_mut() = text);
        detail.code
    })
}

/// The address of the text buffer of the last uncertain call (one line for each output).
pub(crate) fn text_ptr() -> u32 {
    TEXT.with(|t| u32::try_from(t.borrow().as_ptr() as usize).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn call(function: u32, args: &[f64]) -> (i32, Vec<f64>) {
        STATE.with(|s| s.borrow_mut().args = args.to_vec());
        let code = run::<f64>(function);
        (code, STATE.with(|s| s.borrow().out.clone()))
    }
    #[test]
    fn given_exact_inputs_when_called_then_value_has_plain_bits_and_std_dev_zero() {
        let (code, out) = call(25, &[1e10, 0.5, 8000.0, 1000.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(code, 0);
        let plain: f64 =
            ricemath_combustion::reaction::arrhenius_rate(1e10, 0.5, 8000.0, 1000.0).unwrap();
        assert_eq!(out[0].to_bits(), plain.to_bits());
        assert_eq!(out[1], 0.0);
    }
    #[test]
    fn given_negative_std_dev_when_called_then_error_kind_is_bad_std_dev() {
        let (code, out) = call(26, &[2.0, 1.0, -1.0, 0.0, 0.0]);
        assert_eq!(code & 255, RM_COMBUSTION_BAD_STD_DEV);
        assert_eq!(out.len(), 0);
    }
}
