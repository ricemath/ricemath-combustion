//! Stateless C ABI with caller-owned buffers and optional error details.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_combustion::{Equilibrium, Error, Float, Options, System, Thermo};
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
/// ABI rules: f64 is double and f32 is float; integers retain their widths
/// (`u64/uint64_t`, `i64/int64_t`, `usize/size_t`, `u32/uint32_t`).
/// Booleans are `int32_t` 0 or 1. Slices are `pointer/size_t` pairs, including
/// non-null pointers for empty slices. Results are repr(C) mirrors with From;
/// optional results use a value and `int32_t` flag. Vectors use caller buffers,
/// capacities and written counts. Callbacks pair a function pointer with void *ctx.
/// Data-free enums use `int32_t` codes. Outputs precede optional detail.
#[rustfmt::skip]
macro_rules! abi {
    (scalar, $t:ty) => { $t };
    (input, $t:ty) => { *const $t };
    (thermo, $t:ty) => { *const RmCombustionThermo<$t> };
    (system, $t:ty) => { RmCombustionSystem<$t> };
    (options, $t:ty) => { RmCombustionOptions<$t> };
    (result, $t:ty) => { *mut RmCombustionEquilibrium<$t> };
    (detonation, $t:ty) => { *mut RmCombustionDetonation<$t> };
    (count, $t:ty) => { *mut usize };
    (size, $t:ty) => { usize };
    (buffer, $t:ty) => { *mut $t };
    (flag, $t:ty) => { i32 };
    (rocket, $t:ty) => { *mut RmCombustionRocket<$t> };
    (shock, $t:ty) => { *mut RmCombustionShock<$t> };
    (derivs, $t:ty) => { *mut RmCombustionEquilibriumDerivatives<$t> };
    (reflected, $t:ty) => { *mut RmCombustionReflectedShock<$t> };
    (fac, $t:ty) => { *mut RmCombustionFiniteAreaRocket<$t> };
}
#[rustfmt::skip]
macro_rules! null {
    ($p:ident, scalar) => { false };
    ($p:ident, options) => { false };
    ($p:ident, system) => { $p.thermo.is_null() || $p.formula.is_null() || $p.b.is_null() };
    ($p:ident, size) => { false };
    ($p:ident, flag) => { false };
    ($p:ident, $kind:ident) => { $p.is_null() };
}
#[rustfmt::skip]
macro_rules! names {
    (system) => { &["system", "thermo", "formula", "b"] };
    (options) => { &["options", "tol", "max_iter"] };
    ($p:ident) => { &[stringify!($p)] };
}
#[rustfmt::skip]
macro_rules! export {
    ($doc:literal, $f:ident, $g:ident, ($($p:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        /// # Safety
        /// Buffers must be aligned, initialized, disjoint and valid for their lengths.
        /// Species callback contexts must be valid; callbacks must not unwind.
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
        /// Species callback contexts must be valid; callbacks must not unwind.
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
/// Species thermodynamics supplied by a C callback. The callback must not unwind.
/// kind: 0 = cp/R, 1 = h/(R t), 2 = s/R, 3 = g/(R t).
/// ctx and callback must remain valid for every call using this descriptor.
/// Bounds must be finite, positive and ordered; callback results follow Thermo units.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmCombustionThermo<T> {
    /// Caller-owned callback context (may be null).
    pub ctx: *mut core::ffi::c_void,
    /// Inclusive lower temperature bound in K.
    pub t_low: T,
    /// Inclusive upper temperature bound in K.
    pub t_high: T,
    /// Required callback returning the requested dimensionless species property.
    pub eval: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32, T) -> T>,
}
#[repr(transparent)]
struct Callback<T>(RmCombustionThermo<T>);
impl<T: Float> Callback<T> {
    fn evaluate(&self, kind: i32, t: T) -> Result<T, Error> {
        if !(t.is_finite() && t > T::ZERO) {
            return Err(Error::InvalidInput {
                name: "t",
                reason: "must be finite and greater than 0",
            });
        }
        if t < self.0.t_low || t > self.0.t_high {
            return Err(Error::OutOfRange { name: "t" });
        }
        let eval = self.0.eval.ok_or(Error::InvalidInput {
            name: "thermo",
            reason: "callback must not be null",
        })?;
        // SAFETY: the C caller guarantees callback and context validity for this call.
        Ok(unsafe { eval(self.0.ctx, kind, t) })
    }
}
impl<T: Float> Thermo<T> for Callback<T> {
    fn t_range(&self) -> (T, T) {
        (self.0.t_low, self.0.t_high)
    }
    fn cp_r(&self, t: T) -> Result<T, Error> {
        self.evaluate(0, t)
    }
    fn h_rt(&self, t: T) -> Result<T, Error> {
        self.evaluate(1, t)
    }
    fn s_r(&self, t: T) -> Result<T, Error> {
        self.evaluate(2, t)
    }
    fn g_rt(&self, t: T) -> Result<T, Error> {
        self.evaluate(3, t)
    }
}
/// C system view; all three pointer/length pairs must be valid and non-null.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmCombustionSystem<T> {
    /// Species descriptors.
    pub thermo: *const RmCombustionThermo<T>,
    /// Species count.
    pub thermo_len: usize,
    /// Element-by-species matrix.
    pub formula: *const T,
    /// Matrix value count.
    pub formula_len: usize,
    /// Element totals.
    pub b: *const T,
    /// Element count.
    pub b_len: usize,
}
/// C mirror of the core iteration options.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmCombustionOptions<T> {
    /// Relative step tolerance.
    pub tol: T,
    /// Iteration limit.
    pub max_iter: u32,
}
/// C mirror of the core equilibrium result; moles use the caller buffer.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCombustionEquilibrium<T> {
    /// Temperature in K.
    pub t: T,
    /// Total gas moles.
    pub n_total: T,
    /// Sum of equilibrium iterations.
    pub iterations: u32,
}
impl<T> From<Equilibrium<T>> for RmCombustionEquilibrium<T> {
    fn from(v: Equilibrium<T>) -> Self {
        Self {
            t: v.t,
            n_total: v.n_total,
            iterations: v.iterations,
        }
    }
}
unsafe fn input<'a, T>(p: *const T, len: usize) -> &'a [T] {
    // SAFETY: caller guarantees a live aligned buffer of len initialized values.
    unsafe { core::slice::from_raw_parts(p, len) }
}
unsafe fn output<'a, T>(p: *mut T, len: usize) -> &'a mut [T] {
    // SAFETY: caller guarantees a live aligned exclusive buffer of len values.
    unsafe { core::slice::from_raw_parts_mut(p, len) }
}
#[rustfmt::skip]
macro_rules! mixture_export {
    ($helper:ident, $core:ident, ($($v:ident),*)) => {
        unsafe fn $helper<T: Float>(thermo: *const RmCombustionThermo<T>, thermo_len: usize, n: *const T, n_len: usize, $($v:T,)* out: *mut T) -> Result<(),Error> {
            // SAFETY: checked descriptor buffer; Callback is a transparent wrapper of its element type.
            let thermo = unsafe { input(thermo.cast::<Callback<T>>(),thermo_len) };
            // SAFETY: checked non-null pointer and caller-guaranteed mole buffer.
            let n = unsafe { input(n,n_len) };
            let value = ricemath_combustion::$core(thermo,n,$($v),*)?;
            // SAFETY: checked non-null output, writable and disjoint by contract.
            unsafe { out.write(value); }
            Ok(())
        }
    };
}
mixture_export!(cp, mixture_cp_r, (t));
mixture_export!(enthalpy, mixture_h_r, (t));
mixture_export!(entropy, mixture_s_r, (t, p_ratio));
mixture_export!(temperature_h, temperature_from_enthalpy, (h_r));
mixture_export!(temperature_s, temperature_from_entropy, (s_r, p_ratio));
#[rustfmt::skip]
macro_rules! equilibrium_export {
    ($helper:ident, $core:ident, $target:ident) => {
        unsafe fn $helper<T: Float>(system: RmCombustionSystem<T>, $target:T, p_ratio:T, options: RmCombustionOptions<T>, n:(*mut T,usize), work:(*mut T,usize), out:*mut RmCombustionEquilibrium<T>) -> Result<(),Error> {
            // SAFETY: checked descriptor buffer; Callback has the same transparent layout.
            let thermo = unsafe { input(system.thermo.cast::<Callback<T>>(),system.thermo_len) };
            // SAFETY: checked formula pointer with caller-guaranteed length.
            let formula = unsafe { input(system.formula,system.formula_len) };
            // SAFETY: checked totals pointer with caller-guaranteed length.
            let b = unsafe { input(system.b,system.b_len) };
            let system = System::new(thermo,formula,b)?;
            let mut opts = Options::default(); opts.tol = options.tol; opts.max_iter = options.max_iter;
            // SAFETY: checked mole buffer, disjoint and exclusive by contract.
            let n = unsafe { output(n.0,n.1) };
            // SAFETY: checked workspace, disjoint and exclusive by contract.
            let work = unsafe { output(work.0,work.1) };
            let value = ricemath_combustion::$core(&system,$target,p_ratio,&opts,n,work)?;
            // SAFETY: checked output is writable and disjoint by contract.
            unsafe { out.write(value.into()); }
            Ok(())
        }
    };
}
equilibrium_export!(tp, equilibrium_tp, t);
equilibrium_export!(hp, equilibrium_hp, h_r);
equilibrium_export!(sp, equilibrium_sp, s_r);
unsafe fn work_len(elements: usize, species: usize, out: *mut usize) -> Result<(), Error> {
    let valid = elements
        .checked_add(1)
        .and_then(|a| elements.checked_add(2)?.checked_mul(a))
        .and_then(|a| species.checked_mul(2)?.checked_add(a));
    if valid.is_none() {
        return Err(Error::InvalidInput {
            name: "elements",
            reason: "workspace dimensions overflow",
        });
    }
    let value = ricemath_combustion::equilibrium_work_len(elements, species);
    // SAFETY: checked output is writable and disjoint by contract.
    unsafe {
        out.write(value);
    }
    Ok(())
}
export!("Returns equilibrium workspace length in float values.", rm_combustion_equilibrium_work_len, rm_combustion_equilibrium_work_len_f32, (elements: size, species: size, out: count), work_len);
export!("Mixture heat capacity divided by R.", rm_combustion_mixture_cp_r, rm_combustion_mixture_cp_r_f32, (thermo: thermo, thermo_len: size, n: input, n_len: size, t: scalar, out: buffer), cp);
export!("Mixture enthalpy divided by R.", rm_combustion_mixture_h_r, rm_combustion_mixture_h_r_f32, (thermo: thermo, thermo_len: size, n: input, n_len: size, t: scalar, out: buffer), enthalpy);
export!("Mixture entropy divided by R.", rm_combustion_mixture_s_r, rm_combustion_mixture_s_r_f32, (thermo: thermo, thermo_len: size, n: input, n_len: size, t: scalar, p_ratio: scalar, out: buffer), entropy);
export!("Temperature at fixed mixture enthalpy.", rm_combustion_temperature_from_enthalpy, rm_combustion_temperature_from_enthalpy_f32, (thermo: thermo, thermo_len: size, n: input, n_len: size, h_r: scalar, out: buffer), temperature_h);
export!("Temperature at fixed mixture entropy.", rm_combustion_temperature_from_entropy, rm_combustion_temperature_from_entropy_f32, (thermo: thermo, thermo_len: size, n: input, n_len: size, s_r: scalar, p_ratio: scalar, out: buffer), temperature_s);
export!("Equilibrium at fixed temperature and pressure.", rm_combustion_equilibrium_tp, rm_combustion_equilibrium_tp_f32, (system: system, t: scalar, p_ratio: scalar, options: options, n: buffer, n_len: size, work: buffer, work_len: size, out: result), |system, target, p_ratio, options, n, n_len, work, work_len, out| tp(system, target, p_ratio, options, (n,n_len), (work,work_len), out));
export!("Equilibrium at fixed enthalpy and pressure.", rm_combustion_equilibrium_hp, rm_combustion_equilibrium_hp_f32, (system: system, h_r: scalar, p_ratio: scalar, options: options, n: buffer, n_len: size, work: buffer, work_len: size, out: result), |system, target, p_ratio, options, n, n_len, work, work_len, out| hp(system, target, p_ratio, options, (n,n_len), (work,work_len), out));
export!("Equilibrium at fixed entropy and pressure.", rm_combustion_equilibrium_sp, rm_combustion_equilibrium_sp_f32, (system: system, s_r: scalar, p_ratio: scalar, options: options, n: buffer, n_len: size, work: buffer, work_len: size, out: result), |system, target, p_ratio, options, n, n_len, work, work_len, out| sp(system, target, p_ratio, options, (n,n_len), (work,work_len), out));
/// C mirror of the equilibrium result with the first derivatives of the state.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCombustionEquilibriumDerivatives<T> {
    /// Equilibrium temperature, total moles and iterations.
    pub equilibrium: RmCombustionEquilibrium<T>,
    /// Equilibrium cp / R.
    pub cp_r: T,
    /// Equilibrium cv / R.
    pub cv_r: T,
    /// Derivative of ln V by ln t at constant pressure.
    pub dlnv_dlnt: T,
    /// Derivative of ln V by ln p at constant temperature.
    pub dlnv_dlnp: T,
    /// cp / cv.
    pub gamma: T,
    /// Isentropic exponent.
    pub gamma_s: T,
}
impl<T> From<ricemath_combustion::equilibrium_derivatives::EquilibriumDerivatives<T>>
    for RmCombustionEquilibriumDerivatives<T>
{
    fn from(v: ricemath_combustion::equilibrium_derivatives::EquilibriumDerivatives<T>) -> Self {
        Self {
            equilibrium: v.equilibrium.into(),
            cp_r: v.cp_r,
            cv_r: v.cv_r,
            dlnv_dlnt: v.dlnv_dlnt,
            dlnv_dlnp: v.dlnv_dlnp,
            gamma: v.gamma,
            gamma_s: v.gamma_s,
        }
    }
}
fn options_of<T: Float>(options: RmCombustionOptions<T>) -> Options<T> {
    let mut opts = Options::default();
    opts.tol = options.tol;
    opts.max_iter = options.max_iter;
    opts
}
unsafe fn system_of<'a, T: Float>(
    system: RmCombustionSystem<T>,
) -> Result<System<'a, T, Callback<T>>, Error> {
    // SAFETY: checked descriptor buffer; Callback has the same transparent layout.
    let thermo = unsafe { input(system.thermo.cast::<Callback<T>>(), system.thermo_len) };
    // SAFETY: checked formula pointer with caller-guaranteed length.
    let formula = unsafe { input(system.formula, system.formula_len) };
    // SAFETY: checked totals pointer with caller-guaranteed length.
    let b = unsafe { input(system.b, system.b_len) };
    System::new(thermo, formula, b)
}
unsafe fn dims_len(
    elements: usize,
    species: usize,
    out: *mut usize,
    core: fn(usize, usize) -> usize,
) -> Result<(), Error> {
    let valid = elements
        .checked_add(1)
        .and_then(|a| elements.checked_add(2)?.checked_mul(a))
        .and_then(|a| species.checked_mul(2)?.checked_add(a));
    if valid.is_none() {
        return Err(Error::InvalidInput {
            name: "elements",
            reason: "workspace dimensions overflow",
        });
    }
    // SAFETY: checked output is writable and disjoint by contract.
    unsafe {
        out.write(core(elements, species));
    }
    Ok(())
}
unsafe fn newton_len(elements: usize, species: usize, out: *mut usize) -> Result<(), Error> {
    // SAFETY: forwarded contract.
    unsafe {
        dims_len(
            elements,
            species,
            out,
            ricemath_combustion::equilibrium_newton::equilibrium_newton_work_len,
        )
    }
}
unsafe fn derivatives_len(elements: usize, species: usize, out: *mut usize) -> Result<(), Error> {
    // SAFETY: forwarded contract.
    unsafe {
        dims_len(
            elements,
            species,
            out,
            ricemath_combustion::equilibrium_derivatives::equilibrium_derivatives_work_len,
        )
    }
}
unsafe fn condensed_len(elements: usize, species: usize, out: *mut usize) -> Result<(), Error> {
    // SAFETY: forwarded contract.
    unsafe {
        dims_len(
            elements,
            species,
            out,
            ricemath_combustion::equilibrium_condensed::equilibrium_condensed_work_len,
        )
    }
}
unsafe fn ions_len(elements: usize, species: usize, out: *mut usize) -> Result<(), Error> {
    // SAFETY: forwarded contract.
    unsafe {
        dims_len(
            elements,
            species,
            out,
            ricemath_combustion::equilibrium_ions::equilibrium_ions_work_len,
        )
    }
}
unsafe fn newton_tp<T: Float>(
    system: RmCombustionSystem<T>,
    t: T,
    p_ratio: T,
    options: RmCombustionOptions<T>,
    n: (*mut T, usize),
    work: (*mut T, usize),
    out: *mut RmCombustionEquilibrium<T>,
) -> Result<(), Error> {
    // SAFETY: pointers checked by the export.
    let system = unsafe { system_of(system) }?;
    let opts = options_of(options);
    // SAFETY: checked mole buffer, disjoint and exclusive by contract.
    let n = unsafe { output(n.0, n.1) };
    // SAFETY: checked workspace, disjoint and exclusive by contract.
    let work = unsafe { output(work.0, work.1) };
    let value = ricemath_combustion::equilibrium_newton::equilibrium_newton_tp(
        &system, t, p_ratio, &opts, n, work,
    )?;
    // SAFETY: checked output is writable and disjoint by contract.
    unsafe {
        out.write(value.into());
    }
    Ok(())
}
#[rustfmt::skip]
macro_rules! newton_export {
    ($helper:ident, $core:ident) => {
        unsafe fn $helper<T: Float>(system: RmCombustionSystem<T>, target: T, p_ratio: T, t_start: T, options: RmCombustionOptions<T>, n: (*mut T, usize), work: (*mut T, usize), out: *mut RmCombustionEquilibrium<T>) -> Result<(), Error> {
            // SAFETY: pointers checked by the export.
            let system = unsafe { system_of(system) }?;
            let opts = options_of(options);
            // SAFETY: checked mole buffer, disjoint and exclusive by contract.
            let n = unsafe { output(n.0, n.1) };
            // SAFETY: checked workspace, disjoint and exclusive by contract.
            let work = unsafe { output(work.0, work.1) };
            let value = ricemath_combustion::equilibrium_newton::$core(&system, target, p_ratio, t_start, &opts, n, work)?;
            // SAFETY: checked output is writable and disjoint by contract.
            unsafe { out.write(value.into()); }
            Ok(())
        }
    };
}
newton_export!(newton_hp, equilibrium_newton_hp);
newton_export!(newton_sp, equilibrium_newton_sp);
unsafe fn derivatives<T: Float>(
    system: RmCombustionSystem<T>,
    t: T,
    p_ratio: T,
    options: RmCombustionOptions<T>,
    n: (*mut T, usize),
    work: (*mut T, usize),
    out: *mut RmCombustionEquilibriumDerivatives<T>,
) -> Result<(), Error> {
    // SAFETY: pointers checked by the export.
    let system = unsafe { system_of(system) }?;
    let opts = options_of(options);
    // SAFETY: checked mole buffer, disjoint and exclusive by contract.
    let n = unsafe { output(n.0, n.1) };
    // SAFETY: checked workspace, disjoint and exclusive by contract.
    let work = unsafe { output(work.0, work.1) };
    let value = ricemath_combustion::equilibrium_derivatives::equilibrium_derivatives(
        &system, t, p_ratio, &opts, n, work,
    )?;
    // SAFETY: checked output is writable and disjoint by contract.
    unsafe {
        out.write(value.into());
    }
    Ok(())
}
unsafe fn sound_speed<T: Float>(
    system: RmCombustionSystem<T>,
    t: T,
    p_ratio: T,
    molar_mass: (*const T, usize),
    options: RmCombustionOptions<T>,
    n: (*mut T, usize),
    work: (*mut T, usize),
    out: *mut T,
) -> Result<(), Error> {
    // SAFETY: pointers checked by the export.
    let system = unsafe { system_of(system) }?;
    let opts = options_of(options);
    // SAFETY: checked molar-mass pointer with caller-guaranteed length.
    let molar_mass = unsafe { input(molar_mass.0, molar_mass.1) };
    // SAFETY: checked mole buffer, disjoint and exclusive by contract.
    let n = unsafe { output(n.0, n.1) };
    // SAFETY: checked workspace, disjoint and exclusive by contract.
    let work = unsafe { output(work.0, work.1) };
    let value = ricemath_combustion::equilibrium_derivatives::equilibrium_sound_speed(
        &system, t, p_ratio, molar_mass, &opts, n, work,
    )?;
    // SAFETY: checked output is writable and disjoint by contract.
    unsafe {
        out.write(value);
    }
    Ok(())
}
unsafe fn condensed<T: Float>(
    system: RmCombustionSystem<T>,
    gas_species: usize,
    t: T,
    p_ratio: T,
    options: RmCombustionOptions<T>,
    n: (*mut T, usize),
    work: (*mut T, usize),
    out: *mut RmCombustionEquilibrium<T>,
) -> Result<(), Error> {
    // SAFETY: pointers checked by the export.
    let system = unsafe { system_of(system) }?;
    let opts = options_of(options);
    // SAFETY: checked mole buffer, disjoint and exclusive by contract.
    let n = unsafe { output(n.0, n.1) };
    // SAFETY: checked workspace, disjoint and exclusive by contract.
    let work = unsafe { output(work.0, work.1) };
    let value = ricemath_combustion::equilibrium_condensed::equilibrium_condensed_tp(
        &system,
        gas_species,
        t,
        p_ratio,
        &opts,
        n,
        work,
    )?;
    // SAFETY: checked output is writable and disjoint by contract.
    unsafe {
        out.write(value.into());
    }
    Ok(())
}
#[expect(
    clippy::too_many_arguments,
    reason = "C export mirrors the Rust call: one argument per input"
)]
unsafe fn ions<T: Float>(
    system: RmCombustionSystem<T>,
    charges: (*const T, usize),
    electron: usize,
    t: T,
    p_ratio: T,
    options: RmCombustionOptions<T>,
    n: (*mut T, usize),
    work: (*mut T, usize),
    out: *mut RmCombustionEquilibrium<T>,
) -> Result<(), Error> {
    // SAFETY: pointers checked by the export.
    let system = unsafe { system_of(system) }?;
    let opts = options_of(options);
    // SAFETY: checked charges pointer with caller-guaranteed length.
    let charges = unsafe { input(charges.0, charges.1) };
    // SAFETY: checked mole buffer, disjoint and exclusive by contract.
    let n = unsafe { output(n.0, n.1) };
    // SAFETY: checked workspace, disjoint and exclusive by contract.
    let work = unsafe { output(work.0, work.1) };
    let value = ricemath_combustion::equilibrium_ions::equilibrium_ions_tp(
        &system, charges, electron, t, p_ratio, &opts, n, work,
    )?;
    // SAFETY: checked output is writable and disjoint by contract.
    unsafe {
        out.write(value.into());
    }
    Ok(())
}
export!("Returns combined Newton equilibrium workspace length in float values.", rm_combustion_equilibrium_newton_work_len, rm_combustion_equilibrium_newton_work_len_f32, (elements: size, species: size, out: count), newton_len);
export!("Returns equilibrium derivatives workspace length in float values.", rm_combustion_equilibrium_derivatives_work_len, rm_combustion_equilibrium_derivatives_work_len_f32, (elements: size, species: size, out: count), derivatives_len);
export!("Returns condensed-species equilibrium workspace length in float values.", rm_combustion_equilibrium_condensed_work_len, rm_combustion_equilibrium_condensed_work_len_f32, (elements: size, species: size, out: count), condensed_len);
export!("Returns ion equilibrium workspace length in float values.", rm_combustion_equilibrium_ions_work_len, rm_combustion_equilibrium_ions_work_len_f32, (elements: size, species: size, out: count), ions_len);
export!("Combined Newton equilibrium at fixed temperature and pressure.", rm_combustion_equilibrium_newton_tp, rm_combustion_equilibrium_newton_tp_f32, (system: system, t: scalar, p_ratio: scalar, options: options, n: buffer, n_len: size, work: buffer, work_len: size, out: result), |system, t, p_ratio, options, n, n_len, work, work_len, out| newton_tp(system, t, p_ratio, options, (n,n_len), (work,work_len), out));
export!("Combined Newton equilibrium at fixed enthalpy and pressure.", rm_combustion_equilibrium_newton_hp, rm_combustion_equilibrium_newton_hp_f32, (system: system, h_r: scalar, p_ratio: scalar, t_start: scalar, options: options, n: buffer, n_len: size, work: buffer, work_len: size, out: result), |system, h_r, p_ratio, t_start, options, n, n_len, work, work_len, out| newton_hp(system, h_r, p_ratio, t_start, options, (n,n_len), (work,work_len), out));
export!("Combined Newton equilibrium at fixed entropy and pressure.", rm_combustion_equilibrium_newton_sp, rm_combustion_equilibrium_newton_sp_f32, (system: system, s_r: scalar, p_ratio: scalar, t_start: scalar, options: options, n: buffer, n_len: size, work: buffer, work_len: size, out: result), |system, s_r, p_ratio, t_start, options, n, n_len, work, work_len, out| newton_sp(system, s_r, p_ratio, t_start, options, (n,n_len), (work,work_len), out));
export!("Equilibrium with heat capacity, gamma and the derivatives of the state.", rm_combustion_equilibrium_derivatives, rm_combustion_equilibrium_derivatives_f32, (system: system, t: scalar, p_ratio: scalar, options: options, n: buffer, n_len: size, work: buffer, work_len: size, out: derivs), |system, t, p_ratio, options, n, n_len, work, work_len, out| derivatives(system, t, p_ratio, options, (n,n_len), (work,work_len), out));
export!("Equilibrium sound speed of a mixture.", rm_combustion_equilibrium_sound_speed, rm_combustion_equilibrium_sound_speed_f32, (system: system, t: scalar, p_ratio: scalar, molar_mass: input, molar_mass_len: size, options: options, n: buffer, n_len: size, work: buffer, work_len: size, out: buffer), |system, t, p_ratio, molar_mass, molar_mass_len, options, n, n_len, work, work_len, out| sound_speed(system, t, p_ratio, (molar_mass,molar_mass_len), options, (n,n_len), (work,work_len), out));
export!("Equilibrium with condensed species at fixed temperature and pressure.", rm_combustion_equilibrium_condensed_tp, rm_combustion_equilibrium_condensed_tp_f32, (system: system, gas_species: size, t: scalar, p_ratio: scalar, options: options, n: buffer, n_len: size, work: buffer, work_len: size, out: result), |system, gas_species, t, p_ratio, options, n, n_len, work, work_len, out| condensed(system, gas_species, t, p_ratio, options, (n,n_len), (work,work_len), out));
export!("Equilibrium with ions at fixed temperature and pressure.", rm_combustion_equilibrium_ions_tp, rm_combustion_equilibrium_ions_tp_f32, (system: system, charges: input, charges_len: size, electron: size, t: scalar, p_ratio: scalar, options: options, n: buffer, n_len: size, work: buffer, work_len: size, out: result), |system, charges, charges_len, electron, t, p_ratio, options, n, n_len, work, work_len, out| ions(system, (charges,charges_len), electron, t, p_ratio, options, (n,n_len), (work,work_len), out));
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
/// C mirror of the Chapman-Jouguet detonation state `[M_cj, p2/p1, rho2/rho1, T2/T1]`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCombustionDetonation<T> {
    /// Wave Mach number relative to the unburned gas.
    pub mach: T,
    /// Pressure ratio p2/p1.
    pub p_ratio: T,
    /// Density ratio rho2/rho1.
    pub rho_ratio: T,
    /// Temperature ratio T2/T1.
    pub t_ratio: T,
}
impl<T> From<[T; 4]> for RmCombustionDetonation<T> {
    fn from([mach, p_ratio, rho_ratio, t_ratio]: [T; 4]) -> Self {
        Self {
            mach,
            p_ratio,
            rho_ratio,
            t_ratio,
        }
    }
}
unsafe fn descriptors<'a, T>(p: *const RmCombustionThermo<T>, len: usize) -> &'a [Callback<T>] {
    // SAFETY: Callback is a transparent wrapper; the caller guarantees a live descriptor buffer.
    unsafe { input(p.cast::<Callback<T>>(), len) }
}
unsafe fn store<T, R: From<T>>(result: Result<T, Error>, out: *mut R) -> Result<(), Error> {
    let value = result?;
    // SAFETY: checked non-null output is writable and disjoint by contract.
    unsafe {
        out.write(value.into());
    }
    Ok(())
}
#[rustfmt::skip]
macro_rules! arg {
    (th $p:ident $l:ident) => {
        // SAFETY: checked descriptor pointer with caller-guaranteed length.
        unsafe { descriptors($p, $l) }
    };
    (sl $p:ident $l:ident) => {
        // SAFETY: checked input pointer with caller-guaranteed length.
        unsafe { input($p, $l) }
    };
    (ou $p:ident $l:ident) => {
        // SAFETY: checked output pointer, exclusive and disjoint by contract.
        unsafe { output($p, $l) }
    };
    (sc $p:ident) => { $p };
}
#[rustfmt::skip]
macro_rules! ty {
    (@size $name:ident) => { usize };
    (th) => { *const RmCombustionThermo<T> };
    (sl) => { *const T };
    (ou) => { *mut T };
    (sc) => { T };
}
/// Builds the unsafe function that `export!` calls: slices are rebuilt from pointer/length pairs.
/// `out` writes a scalar and `det` writes a detonation state; no output name means in-place.
#[rustfmt::skip]
macro_rules! bridge {
    ($core:path, ($($kind:ident ($first:ident $(, $rest:ident)*)),*)) => {{
        unsafe fn call<T: Float>($($first: ty!($kind) $(, $rest: usize)*),*) -> Result<(), Error> {
            $(let $first = arg!($kind $first $($rest)*);)*
            $core($($first),*)
        }
        call
    }};
    ($core:path, ($($kind:ident ($first:ident $(, $rest:ident)*)),*), out) => {{
        fn adapter<T: Float>() -> unsafe fn($(ty!($kind) $(, ty!(@size $rest))*,)* *mut T) -> Result<(), Error> {
            |$($first $(, $rest)*,)* out| {
                $(let $first = arg!($kind $first $($rest)*);)*
                // SAFETY: checked non-null output, writable and disjoint by contract.
                unsafe { store($core($($first),*), out) }
            }
        }
        adapter()
    }};
    ($core:path, ($($kind:ident ($first:ident $(, $rest:ident)*)),*), rk) => {{
        fn adapter<T: Float>() -> unsafe fn($(ty!($kind) $(, ty!(@size $rest))*,)* *mut RmCombustionRocket<T>) -> Result<(), Error> {
            |$($first $(, $rest)*,)* out| {
                $(let $first = arg!($kind $first $($rest)*);)*
                // SAFETY: checked non-null output, writable and disjoint by contract.
                unsafe { store($core($($first),*), out) }
            }
        }
        adapter()
    }};
    ($core:path, ($($kind:ident ($first:ident $(, $rest:ident)*)),*), sh) => {{
        unsafe fn call<T: Float>($($first: ty!($kind) $(, $rest: usize)*,)* out: *mut RmCombustionShock<T>) -> Result<(), Error> {
            $(let $first = arg!($kind $first $($rest)*);)*
            // SAFETY: checked non-null output, writable and disjoint by contract.
            unsafe { store($core($($first),*), out) }
        }
        call
    }};
    ($core:path, ($($kind:ident ($first:ident $(, $rest:ident)*)),*), det) => {{
        unsafe fn call<T: Float>($($first: ty!($kind) $(, $rest: usize)*,)* out: *mut RmCombustionDetonation<T>) -> Result<(), Error> {
            $(let $first = arg!($kind $first $($rest)*);)*
            // SAFETY: checked non-null output, writable and disjoint by contract.
            unsafe { store($core($($first),*), out) }
        }
        call
    }};
}
export!("Mixture internal energy divided by R.", rm_combustion_mixture_u_r, rm_combustion_mixture_u_r_f32, (thermo: thermo, thermo_len: size, n: input, n_len: size, t: scalar, out: buffer), bridge!(ricemath_combustion::flame::mixture_u_r, (th(thermo, thermo_len), sl(n, n_len), sc(t)), out));
export!("Adiabatic flame temperature at constant pressure.", rm_combustion_flame_temperature_hp, rm_combustion_flame_temperature_hp_f32, (thermo: thermo, thermo_len: size, reactants: input, reactants_len: size, t_reactants: scalar, products: input, products_len: size, out: buffer), bridge!(ricemath_combustion::flame::flame_temperature_hp, (th(thermo, thermo_len), sl(reactants, reactants_len), sc(t_reactants), sl(products, products_len)), out));
export!("Adiabatic flame temperature at constant volume.", rm_combustion_flame_temperature_uv, rm_combustion_flame_temperature_uv_f32, (thermo: thermo, thermo_len: size, reactants: input, reactants_len: size, t_reactants: scalar, products: input, products_len: size, out: buffer), bridge!(ricemath_combustion::flame::flame_temperature_uv, (th(thermo, thermo_len), sl(reactants, reactants_len), sc(t_reactants), sl(products, products_len)), out));
export!("Closed-vessel explosion pressure ratio.", rm_combustion_explosion_pressure_ratio, rm_combustion_explosion_pressure_ratio_f32, (reactants: input, reactants_len: size, t_reactants: scalar, products: input, products_len: size, t_products: scalar, out: buffer), bridge!(ricemath_combustion::flame::explosion_pressure_ratio, (sl(reactants, reactants_len), sc(t_reactants), sl(products, products_len), sc(t_products)), out));
export!("Flame temperature at constant pressure with heat loss.", rm_combustion_flame_temperature_hp_loss, rm_combustion_flame_temperature_hp_loss_f32, (thermo: thermo, thermo_len: size, reactants: input, reactants_len: size, t_reactants: scalar, products: input, products_len: size, heat_loss_r: scalar, out: buffer), bridge!(ricemath_combustion::flame::flame_temperature_hp_loss, (th(thermo, thermo_len), sl(reactants, reactants_len), sc(t_reactants), sl(products, products_len), sc(heat_loss_r)), out));
export!("Reactant temperature for a given flame temperature.", rm_combustion_preheat_temperature_hp, rm_combustion_preheat_temperature_hp_f32, (thermo: thermo, thermo_len: size, reactants: input, reactants_len: size, products: input, products_len: size, t_flame: scalar, out: buffer), bridge!(ricemath_combustion::flame::preheat_temperature_hp, (th(thermo, thermo_len), sl(reactants, reactants_len), sl(products, products_len), sc(t_flame)), out));
export!("Chapman-Jouguet detonation state.", rm_combustion_cj_detonation, rm_combustion_cj_detonation_f32, (gamma: scalar, q_rt: scalar, out: detonation), bridge!(ricemath_combustion::flame::cj_detonation, (sc(gamma), sc(q_rt)), det));
export!("Element totals of a species mixture; b receives the totals.", rm_combustion_element_totals, rm_combustion_element_totals_f32, (formula: input, formula_len: size, n: input, n_len: size, b: buffer, b_len: size), bridge!(ricemath_combustion::reaction::element_totals, (sl(formula, formula_len), sl(n, n_len), ou(b, b_len))));
export!("Stoichiometric fuel-to-oxidizer ratio.", rm_combustion_stoichiometric_ratio, rm_combustion_stoichiometric_ratio_f32, (valence: input, valence_len: size, fuel: input, fuel_len: size, oxidizer: input, oxidizer_len: size, out: buffer), bridge!(ricemath_combustion::reaction::stoichiometric_ratio, (sl(valence, valence_len), sl(fuel, fuel_len), sl(oxidizer, oxidizer_len)), out));
export!("Equivalence ratio of a fuel and oxidizer mixture.", rm_combustion_equivalence_ratio, rm_combustion_equivalence_ratio_f32, (valence: input, valence_len: size, fuel: input, fuel_len: size, oxidizer: input, oxidizer_len: size, ratio: scalar, out: buffer), bridge!(ricemath_combustion::reaction::equivalence_ratio, (sl(valence, valence_len), sl(fuel, fuel_len), sl(oxidizer, oxidizer_len), sc(ratio)), out));
export!("Reaction enthalpy divided by R.", rm_combustion_reaction_h_r, rm_combustion_reaction_h_r_f32, (thermo: thermo, thermo_len: size, nu: input, nu_len: size, t: scalar, out: buffer), bridge!(ricemath_combustion::reaction::reaction_h_r, (th(thermo, thermo_len), sl(nu, nu_len), sc(t)), out));
export!("Natural logarithm of the equilibrium constant Kp.", rm_combustion_reaction_ln_kp, rm_combustion_reaction_ln_kp_f32, (thermo: thermo, thermo_len: size, nu: input, nu_len: size, t: scalar, out: buffer), bridge!(ricemath_combustion::reaction::reaction_ln_kp, (th(thermo, thermo_len), sl(nu, nu_len), sc(t)), out));
export!("Reaction entropy divided by R.", rm_combustion_reaction_s_r, rm_combustion_reaction_s_r_f32, (thermo: thermo, thermo_len: size, nu: input, nu_len: size, t: scalar, out: buffer), bridge!(ricemath_combustion::reaction::reaction_s_r, (th(thermo, thermo_len), sl(nu, nu_len), sc(t)), out));
export!("Reaction heat capacity divided by R.", rm_combustion_reaction_cp_r, rm_combustion_reaction_cp_r_f32, (thermo: thermo, thermo_len: size, nu: input, nu_len: size, t: scalar, out: buffer), bridge!(ricemath_combustion::reaction::reaction_cp_r, (th(thermo, thermo_len), sl(nu, nu_len), sc(t)), out));
export!("Natural logarithm of the concentration equilibrium constant Kc.", rm_combustion_reaction_ln_kc, rm_combustion_reaction_ln_kc_f32, (thermo: thermo, thermo_len: size, nu: input, nu_len: size, t: scalar, p_ref: scalar, out: buffer), bridge!(ricemath_combustion::reaction::reaction_ln_kc, (th(thermo, thermo_len), sl(nu, nu_len), sc(t), sc(p_ref)), out));
export!("Modified Arrhenius forward rate constant.", rm_combustion_arrhenius_rate, rm_combustion_arrhenius_rate_f32, (a: scalar, b: scalar, ea_r: scalar, t: scalar, out: buffer), bridge!(ricemath_combustion::reaction::arrhenius_rate, (sc(a), sc(b), sc(ea_r), sc(t)), out));
export!("Reverse rate constant from the forward constant and ln Kc.", rm_combustion_reverse_rate_constant, rm_combustion_reverse_rate_constant_f32, (kf: scalar, ln_kc: scalar, out: buffer), bridge!(ricemath_combustion::reaction::reverse_rate_constant, (sc(kf), sc(ln_kc)), out));
export!("Net rate of progress of one reaction.", rm_combustion_rate_of_progress, rm_combustion_rate_of_progress_f32, (kf: scalar, kr: scalar, conc: input, conc_len: size, nu: input, nu_len: size, out: buffer), bridge!(ricemath_combustion::reaction::rate_of_progress, (sc(kf), sc(kr), sl(conc, conc_len), sl(nu, nu_len)), out));
/// C mirror of the core rocket performance result.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCombustionRocket<T> {
    /// Chamber temperature.
    pub t_chamber: T,
    /// Throat temperature.
    pub t_throat: T,
    /// Throat pressure divided by chamber pressure.
    pub pt_pc: T,
    /// Exit temperature.
    pub t_exit: T,
    /// Exit velocity.
    pub velocity_exit: T,
    /// Exit area divided by throat area.
    pub area_ratio: T,
    /// Characteristic velocity.
    pub cstar: T,
    /// Thrust coefficient at the exit pressure.
    pub cf: T,
    /// Vacuum specific impulse as a velocity.
    pub isp_vacuum: T,
}
impl<T> From<ricemath_combustion::Rocket<T>> for RmCombustionRocket<T> {
    fn from(v: ricemath_combustion::Rocket<T>) -> Self {
        Self {
            t_chamber: v.t_chamber,
            t_throat: v.t_throat,
            pt_pc: v.pt_pc,
            t_exit: v.t_exit,
            velocity_exit: v.velocity_exit,
            area_ratio: v.area_ratio,
            cstar: v.cstar,
            cf: v.cf,
            isp_vacuum: v.isp_vacuum,
        }
    }
}
/// C mirror of the normal-shock state `[M2, p2/p1, rho2/rho1, T2/T1, p02/p01]`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCombustionShock<T> {
    /// Downstream Mach number.
    pub mach: T,
    /// Static pressure ratio.
    pub p_ratio: T,
    /// Density ratio.
    pub rho_ratio: T,
    /// Temperature ratio.
    pub t_ratio: T,
    /// Stagnation pressure ratio.
    pub p0_ratio: T,
}
impl<T> From<[T; 5]> for RmCombustionShock<T> {
    fn from([mach, p_ratio, rho_ratio, t_ratio, stagnation_pressure]: [T; 5]) -> Self {
        Self {
            mach,
            p_ratio,
            rho_ratio,
            t_ratio,
            p0_ratio: stagnation_pressure,
        }
    }
}
#[rustfmt::skip]
type TroeCall<T> = unsafe fn(T, T, T, T, T, T, T, T, i32, *mut T) -> Result<(), Error>;
#[rustfmt::skip]
type SriCall<T> = unsafe fn(T, T, T, T, T, T, T, T, T, *mut T) -> Result<(), Error>;
#[rustfmt::skip]
fn falloff_troe<T: Float>() -> TroeCall<T> {
    |k0, kinf, m, t, a, t3, t1, t2, has_t2, out| {
        let t2 = match has_t2 {
            0 => None,
            1 => Some(t2),
            _ => return Err(Error::InvalidInput { name: "has_t2", reason: "must be 0 or 1" }),
        };
        // SAFETY: checked non-null output, writable and disjoint by contract.
        unsafe { store(ricemath_combustion::falloff::falloff_rate_troe(k0, kinf, m, t, [a, t3, t1], t2), out) }
    }
}
#[rustfmt::skip]
fn falloff_sri<T: Float>() -> SriCall<T> {
    |k0, kinf, m, t, a, b, c, d, e, out| {
        // SAFETY: checked non-null output, writable and disjoint by contract.
        unsafe { store(ricemath_combustion::falloff::falloff_rate_sri(k0, kinf, m, t, [a, b, c, d, e]), out) }
    }
}
/// Closed-end reflection; ratios compare region 3 with region 2.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmCombustionReflectedShock<T> {
    /// Reflected Mach number relative to incident-shocked gas.
    pub mach: T,
    /// Pressure ratio.
    pub p_ratio: T,
    /// Density ratio.
    pub rho_ratio: T,
    /// Temperature ratio.
    pub t_ratio: T,
}
/// Finite-area combustion station; composition stays in caller memory.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmCombustionCombustorState<T> {
    /// Temperature in K.
    pub t: T,
    /// Static/reference pressure.
    pub p_ratio: T,
    /// Velocity in m/s.
    pub velocity: T,
    /// Total moles.
    pub n_total: T,
}
impl<T> From<ricemath_combustion::rocket_finite_area::CombustorState<T>>
    for RmCombustionCombustorState<T>
{
    fn from(v: ricemath_combustion::rocket_finite_area::CombustorState<T>) -> Self {
        Self {
            t: v.t,
            p_ratio: v.p_ratio,
            velocity: v.velocity,
            n_total: v.n_total,
        }
    }
}
/// Injector, combustor end and equilibrium nozzle performance.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmCombustionFiniteAreaRocket<T> {
    /// Injector-face state, at rest.
    pub injector: RmCombustionCombustorState<T>,
    /// Subsonic combustor-end state; sonic at area ratio one.
    pub combustor: RmCombustionCombustorState<T>,
    /// Fictitious stagnation/reference pressure.
    pub p_inf_ratio: T,
    /// Nozzle performance referenced to fictitious stagnation conditions.
    pub rocket: RmCombustionRocket<T>,
}
impl<T> From<ricemath_combustion::rocket_finite_area::FiniteAreaRocket<T>>
    for RmCombustionFiniteAreaRocket<T>
{
    fn from(v: ricemath_combustion::rocket_finite_area::FiniteAreaRocket<T>) -> Self {
        Self {
            injector: v.injector.into(),
            combustor: v.combustor.into(),
            p_inf_ratio: v.p_inf_ratio,
            rocket: v.rocket.into(),
        }
    }
}
unsafe fn reflected<T: Float>(
    gamma: T,
    mach: T,
    out: *mut RmCombustionReflectedShock<T>,
) -> Result<(), Error> {
    let [mach, p_ratio, rho_ratio, t_ratio] =
        ricemath_combustion::reflected_shock::reflected_shock(gamma, mach)?;
    // SAFETY: export checked out; caller provides writable disjoint storage.
    unsafe {
        out.write(RmCombustionReflectedShock {
            mach,
            p_ratio,
            rho_ratio,
            t_ratio,
        });
    }
    Ok(())
}
unsafe fn finite_area<T: Float>(
    system: RmCombustionSystem<T>,
    masses: (*const T, usize),
    args: ricemath_combustion::rocket_finite_area::FiniteAreaInput<T>,
    options: &Options<T>,
    stations: [(*mut T, usize); 3],
    workspace: (*mut T, usize),
    out: *mut RmCombustionFiniteAreaRocket<T>,
) -> Result<(), Error> {
    // SAFETY: export checked descriptors; caller guarantees their length.
    let thermo = unsafe { descriptors(system.thermo, system.thermo_len) };
    // SAFETY: export checked formula; caller guarantees its length.
    let formula = unsafe { input(system.formula, system.formula_len) };
    // SAFETY: export checked totals; caller guarantees their length.
    let totals = unsafe { input(system.b, system.b_len) };
    let sys = System::new(thermo, formula, totals)?;
    // SAFETY: export checked masses; caller guarantees their length.
    let masses = unsafe { input(masses.0, masses.1) };
    let [(ni, il), (nc, cl), (ne, el)] = stations;
    // SAFETY: export checked injector buffer; caller guarantees exclusive storage.
    let ni = unsafe { output(ni, il) };
    // SAFETY: export checked combustor buffer; caller guarantees exclusive storage.
    let nc = unsafe { output(nc, cl) };
    // SAFETY: export checked exit buffer; caller guarantees exclusive storage.
    let ne = unsafe { output(ne, el) };
    // SAFETY: export checked workspace; caller guarantees exclusive storage.
    let work = unsafe { output(workspace.0, workspace.1) };
    let result = ricemath_combustion::rocket_finite_area::rocket_finite_area_with_options(
        &sys, masses, args, options, ni, nc, ne, work,
    );
    // SAFETY: export checked out; caller guarantees writable disjoint storage.
    unsafe { store(result, out) }
}
unsafe fn mach_area<T: Float>(
    gamma: T,
    area_ratio: T,
    supersonic: i32,
    out: *mut T,
) -> Result<(), Error> {
    let branch = match supersonic {
        0 => false,
        1 => true,
        _ => {
            return Err(Error::InvalidInput {
                name: "supersonic",
                reason: "must be 0 or 1",
            });
        }
    };
    // SAFETY: checked non-null output, writable and disjoint by contract.
    unsafe {
        store(
            ricemath_combustion::rocket_gamma::mach_from_area_ratio(gamma, area_ratio, branch),
            out,
        )
    }
}
unsafe fn shifting<T: Float>(
    system: RmCombustionSystem<T>,
    (molar_mass, molar_mass_len): (*const T, usize),
    h_r: T,
    (pc_ratio, pc_pe): (T, T),
    options: RmCombustionOptions<T>,
    (n, n_len): (*mut T, usize),
    (work, work_len): (*mut T, usize),
    out: *mut RmCombustionRocket<T>,
) -> Result<(), Error> {
    // SAFETY: checked descriptor buffer with caller-guaranteed length.
    let thermo = unsafe { descriptors(system.thermo, system.thermo_len) };
    // SAFETY: checked formula pointer with caller-guaranteed length.
    let formula = unsafe { input(system.formula, system.formula_len) };
    // SAFETY: checked totals pointer with caller-guaranteed length.
    let b = unsafe { input(system.b, system.b_len) };
    let system = System::new(thermo, formula, b)?;
    let mut opts = Options::default();
    opts.tol = options.tol;
    opts.max_iter = options.max_iter;
    // SAFETY: checked molar mass pointer with caller-guaranteed length.
    let molar_mass = unsafe { input(molar_mass, molar_mass_len) };
    // SAFETY: checked mole buffer, disjoint and exclusive by contract.
    let n = unsafe { output(n, n_len) };
    // SAFETY: checked workspace, disjoint and exclusive by contract.
    let work = unsafe { output(work, work_len) };
    // SAFETY: checked output is writable and disjoint by contract.
    unsafe {
        store(
            ricemath_combustion::rocket_shifting::rocket_shifting(
                &system, molar_mass, h_r, pc_ratio, pc_pe, &opts, n, work,
            ),
            out,
        )
    }
}
export!("Closed-end reflected shock; ratios are region 3 over region 2.", rm_combustion_reflected_shock, rm_combustion_reflected_shock_f32, (gamma: scalar, mach: scalar, out: reflected), reflected);
export!("Equilibrium finite-area combustor and nozzle; default options.", rm_combustion_rocket_finite_area, rm_combustion_rocket_finite_area_f32, (system: system, molar_mass: input, molar_mass_len: size, h_r: scalar, pinj_ratio: scalar, pinj_pe: scalar, ac_at: scalar, n_injector: buffer, n_injector_len: size, n_combustor: buffer, n_combustor_len: size, n_exit: buffer, n_exit_len: size, work: buffer, work_len: size, out: fac), ({
    type FacCall<T> = unsafe fn(RmCombustionSystem<T>, *const T, usize, T, T, T, T, *mut T, usize, *mut T, usize, *mut T, usize, *mut T, usize, *mut RmCombustionFiniteAreaRocket<T>) -> Result<(), Error>;
    fn adapter<T: Float>() -> FacCall<T> {
        |system, molar_mass, molar_mass_len, h_r, pinj_ratio, pinj_pe, ac_at, n_injector, n_injector_len, n_combustor, n_combustor_len, n_exit, n_exit_len, work, work_len, out| {
            let opts = Options::default();
            let args = ricemath_combustion::rocket_finite_area::FiniteAreaInput { h_r, pinj_ratio, pinj_pe, ac_at };
            // SAFETY: export checked pointers; caller guarantees valid disjoint buffers.
            unsafe { finite_area(system, (molar_mass, molar_mass_len), args, &opts,
                [(n_injector, n_injector_len), (n_combustor, n_combustor_len), (n_exit, n_exit_len)],
                (work, work_len), out) }
        }
    }
    adapter()
}));
export!("Equilibrium finite-area combustor and nozzle; caller options.", rm_combustion_rocket_finite_area_with_options, rm_combustion_rocket_finite_area_with_options_f32, (system: system, molar_mass: input, molar_mass_len: size, h_r: scalar, pinj_ratio: scalar, pinj_pe: scalar, ac_at: scalar, options: options, n_injector: buffer, n_injector_len: size, n_combustor: buffer, n_combustor_len: size, n_exit: buffer, n_exit_len: size, work: buffer, work_len: size, out: fac), ({
    type FacCall<T> = unsafe fn(RmCombustionSystem<T>, *const T, usize, T, T, T, T, RmCombustionOptions<T>, *mut T, usize, *mut T, usize, *mut T, usize, *mut T, usize, *mut RmCombustionFiniteAreaRocket<T>) -> Result<(), Error>;
    fn adapter<T: Float>() -> FacCall<T> {
        |system, molar_mass, molar_mass_len, h_r, pinj_ratio, pinj_pe, ac_at, options, n_injector, n_injector_len, n_combustor, n_combustor_len, n_exit, n_exit_len, work, work_len, out| {
            let mut opts = Options::default();
            opts.tol = options.tol; opts.max_iter = options.max_iter;
            let args = ricemath_combustion::rocket_finite_area::FiniteAreaInput { h_r, pinj_ratio, pinj_pe, ac_at };
            // SAFETY: export checked pointers; caller guarantees valid disjoint buffers.
            unsafe { finite_area(system, (molar_mass, molar_mass_len), args, &opts,
                [(n_injector, n_injector_len), (n_combustor, n_combustor_len), (n_exit, n_exit_len)],
                (work, work_len), out) }
        }
    }
    adapter()
}));
export!("Frozen specific-heat ratio of a mixture.", rm_combustion_frozen_gamma, rm_combustion_frozen_gamma_f32, (thermo: thermo, thermo_len: size, n: input, n_len: size, t: scalar, out: buffer), bridge!(ricemath_combustion::rocket_frozen::frozen_gamma, (th(thermo, thermo_len), sl(n, n_len), sc(t)), out));
export!("Frozen sound speed of a mixture.", rm_combustion_frozen_sound_speed, rm_combustion_frozen_sound_speed_f32, (thermo: thermo, thermo_len: size, n: input, n_len: size, molar_mass: input, molar_mass_len: size, t: scalar, out: buffer), bridge!(ricemath_combustion::rocket_frozen::frozen_sound_speed, (th(thermo, thermo_len), sl(n, n_len), sl(molar_mass, molar_mass_len), sc(t)), out));
export!("Frozen-composition rocket performance.", rm_combustion_rocket_frozen, rm_combustion_rocket_frozen_f32, (thermo: thermo, thermo_len: size, n: input, n_len: size, molar_mass: input, molar_mass_len: size, t_c: scalar, pc_pe: scalar, out: rocket), bridge!(ricemath_combustion::rocket_frozen::rocket_frozen, (th(thermo, thermo_len), sl(n, n_len), sl(molar_mass, molar_mass_len), sc(t_c), sc(pc_pe)), rk));
export!("Characteristic velocity of a perfect gas.", rm_combustion_characteristic_velocity, rm_combustion_characteristic_velocity_f32, (gamma: scalar, r_specific: scalar, t_c: scalar, out: buffer), bridge!(ricemath_combustion::rocket_gamma::characteristic_velocity, (sc(gamma), sc(r_specific), sc(t_c)), out));
export!("Thrust coefficient of a perfect gas.", rm_combustion_thrust_coefficient, rm_combustion_thrust_coefficient_f32, (gamma: scalar, pe_pc: scalar, pa_pc: scalar, area_ratio: scalar, out: buffer), bridge!(ricemath_combustion::rocket_gamma::thrust_coefficient, (sc(gamma), sc(pe_pc), sc(pa_pc), sc(area_ratio)), out));
export!("Exhaust velocity of a perfect gas.", rm_combustion_exhaust_velocity, rm_combustion_exhaust_velocity_f32, (gamma: scalar, r_specific: scalar, t_c: scalar, pe_pc: scalar, out: buffer), bridge!(ricemath_combustion::rocket_gamma::exhaust_velocity, (sc(gamma), sc(r_specific), sc(t_c), sc(pe_pc)), out));
export!("Area ratio at a Mach number.", rm_combustion_area_ratio_from_mach, rm_combustion_area_ratio_from_mach_f32, (gamma: scalar, mach: scalar, out: buffer), bridge!(ricemath_combustion::rocket_gamma::area_ratio_from_mach, (sc(gamma), sc(mach)), out));
export!("Pressure ratio at a Mach number.", rm_combustion_pressure_ratio_from_mach, rm_combustion_pressure_ratio_from_mach_f32, (gamma: scalar, mach: scalar, out: buffer), bridge!(ricemath_combustion::rocket_gamma::pressure_ratio_from_mach, (sc(gamma), sc(mach)), out));
export!("Mach number at an area ratio; supersonic is 0 or 1.", rm_combustion_mach_from_area_ratio, rm_combustion_mach_from_area_ratio_f32, (gamma: scalar, area_ratio: scalar, supersonic: flag, out: buffer), mach_area);
export!("Normal-shock state across a shock.", rm_combustion_normal_shock, rm_combustion_normal_shock_f32, (gamma: scalar, mach: scalar, out: shock), bridge!(ricemath_combustion::rocket_gamma::normal_shock, (sc(gamma), sc(mach)), sh));
export!("Upstream Mach number from the shock pressure ratio.", rm_combustion_mach_from_shock_pressure_ratio, rm_combustion_mach_from_shock_pressure_ratio_f32, (gamma: scalar, p2_p1: scalar, out: buffer), bridge!(ricemath_combustion::rocket_gamma::mach_from_shock_pressure_ratio, (sc(gamma), sc(p2_p1)), out));
export!("Shifting-equilibrium rocket performance.", rm_combustion_rocket_shifting, rm_combustion_rocket_shifting_f32, (system: system, molar_mass: input, molar_mass_len: size, h_r: scalar, pc_ratio: scalar, pc_pe: scalar, options: options, n: buffer, n_len: size, work: buffer, work_len: size, out: rocket), ({
    type ShiftingCall<T> = unsafe fn(RmCombustionSystem<T>, *const T, usize, T, T, T, RmCombustionOptions<T>, *mut T, usize, *mut T, usize, *mut RmCombustionRocket<T>) -> Result<(), Error>;
    fn adapter<T: Float>() -> ShiftingCall<T> {
        |system, molar_mass, molar_mass_len, h_r, pc_ratio, pc_pe, options, n, n_len, work, work_len, out| {
    // SAFETY: export checked pointers; caller guarantees buffer validity and disjointness.
    unsafe { shifting(system, (molar_mass, molar_mass_len), h_r, (pc_ratio, pc_pe), options, (n, n_len), (work, work_len), out) }
        }
    }
    adapter()
}));
export!("Lindemann falloff rate constant.", rm_combustion_falloff_rate_lindemann, rm_combustion_falloff_rate_lindemann_f32, (k0: scalar, kinf: scalar, m: scalar, out: buffer), bridge!(ricemath_combustion::falloff::falloff_rate_lindemann, (sc(k0), sc(kinf), sc(m)), out));
export!("Troe falloff rate constant; `has_t2` is 0 or 1 and `t2` is read only when 1.", rm_combustion_falloff_rate_troe, rm_combustion_falloff_rate_troe_f32, (k0: scalar, kinf: scalar, m: scalar, t: scalar, a: scalar, t3: scalar, t1: scalar, t2: scalar, has_t2: flag, out: buffer), falloff_troe());
export!("SRI falloff rate constant.", rm_combustion_falloff_rate_sri, rm_combustion_falloff_rate_sri_f32, (k0: scalar, kinf: scalar, m: scalar, t: scalar, a: scalar, b: scalar, c: scalar, d: scalar, e: scalar, out: buffer), falloff_sri());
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

    #[test]
    fn callback_rejects_invalid_temperatures_before_range_checks() {
        // Given a private adapter, when t is invalid, then its error matches core Thermo.
        macro_rules! check {
            ($t:ty) => {{
                let coefficients: [$t; 7] = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
                let species = ricemath_combustion::Nasa7::new(
                    200.0,
                    500.0,
                    1000.0,
                    coefficients,
                    coefficients,
                )
                .unwrap();
                let callback = Callback(RmCombustionThermo {
                    ctx: core::ptr::null_mut(),
                    t_low: 200.0,
                    t_high: 1000.0,
                    eval: None,
                });
                for t in [0.0, -1.0, <$t>::NEG_INFINITY, <$t>::INFINITY, <$t>::NAN] {
                    assert_eq!(callback.evaluate(0, t), species.cp_r(t));
                }
            }};
        }
        check!(f64);
        check!(f32);
    }

    #[test]
    fn copied_text_preserves_utf8_and_exact_nul_capacity() {
        // Given short buffers, when text is copied, then truncation retains whole UTF-8 characters.
        assert_eq!(text::<0>("abc"), []);
        assert_eq!(text::<1>("abc"), [0]);
        assert_eq!(text::<4>("abc").map(|c| c.to_ne_bytes()[0]), *b"abc\0");
        assert_eq!(text::<3>("abc").map(|c| c.to_ne_bytes()[0]), *b"ab\0");
        assert_eq!(text::<2>("é").map(|c| c.to_ne_bytes()[0]), *b"\0\0");
        assert_eq!(text::<3>("é").map(|c| c.to_ne_bytes()[0]), [0xc3, 0xa9, 0]);
        assert_eq!(
            text::<4>("éé").map(|c| c.to_ne_bytes()[0]),
            [0xc3, 0xa9, 0, 0]
        );
        assert_eq!(
            text::<5>("🦀").map(|c| c.to_ne_bytes()[0]),
            [0xf0, 0x9f, 0xa6, 0x80, 0]
        );
    }

    // Given fixture species and state inputs, each ABI result must preserve core bits.
    #[rustfmt::skip]
    macro_rules! group_tests {
        ($d:tt, $test:ident, $t:ty, $fixture:literal, $len:ident, $cp:ident, $h:ident, $s:ident, $th:ident, $ts:ident, $tp:ident, $hp:ident, $sp:ident) => {
            mod $test {
                use super::*;
                use ricemath_combustion::{Nasa7, Thermo, System, Options};
                use core::mem::{size_of, offset_of};
                fn species() -> std::vec::Vec<Nasa7<$t>> {
                let species: std::vec::Vec<_> = include_str!("../../tests/fixtures/species.tsv").lines().filter(|r| r.contains("\tnasa7\t")).take(6).map(|r| {
                    let mut cols = r.split('\t'); let bounds = cols.nth(4).unwrap().split(',').map(|x| x.parse::<$t>().unwrap()).collect::<std::vec::Vec<_>>();
                    let mut coefficients = cols.next().unwrap().split('|').map(|v| v.split(',').map(|x| x.parse::<$t>().unwrap()).collect::<std::vec::Vec<_>>().try_into().unwrap());
                    let mut b = bounds.into_iter(); Nasa7::new(b.next().unwrap(), b.next().unwrap(), b.next().unwrap(), coefficients.next().unwrap(), coefficients.next().unwrap()).unwrap()
                }).collect();
                    species
                }
                fn thermo(species: &[Nasa7<$t>]) -> std::vec::Vec<RmCombustionThermo<$t>> {
                unsafe extern "C" fn eval(ctx: *mut core::ffi::c_void, kind: i32, t: $t) -> $t {
                    // SAFETY: test descriptors point to live NASA7 values.
                    let species = unsafe { &*ctx.cast::<Nasa7<$t>>() };
                    match kind { 0 => species.cp_r(t), 1 => species.h_rt(t), 2 => species.s_r(t), _ => species.g_rt(t) }.unwrap()
                }
                let thermo: std::vec::Vec<_> = species.iter().map(|v| { let (t_low,t_high) = v.t_range(); RmCombustionThermo { ctx: core::ptr::from_ref(v).cast_mut().cast(), t_low, t_high, eval: Some(eval) } }).collect();
                    thermo
                }
                #[test]
                fn mixture() {
                    let species = species(); let thermo = thermo(&species);
                let rows = include_str!($fixture);
                let row = rows.lines().find(|r| r.starts_with("mixture_cp_r\t")).unwrap();
                let input = row.split('\t').nth(3).unwrap();
                let values = |key| input.split(';').find_map(|p| p.strip_prefix(key)).unwrap().split(',').map(|v| v.parse::<$t>().unwrap()).collect::<std::vec::Vec<_>>();
                let eqvalue = |function: &str, key| rows.lines().find(|r| r.split('\t').next() == Some(function)).unwrap().split('\t').nth(3).unwrap().split(';').find_map(|p| p.strip_prefix(key)).unwrap().parse::<$t>().unwrap();
                let n = values("n="); let t = values("t=").into_iter().next().unwrap();
                let mut out = -1.0; let mut detail = RmCombustionErrorDetail::default();
                let h = ricemath_combustion::mixture_h_r(&species, &n, t).unwrap();
                let entropy = ricemath_combustion::mixture_s_r(&species, &n, t, 1.0).unwrap();
                macro_rules! scalar { ($d call:ident, $d expected:expr, $d ($d arg:expr),*) => {
                    // SAFETY: fixture arrays are live, aligned and disjoint from output and detail.
                    let code = unsafe { $d call(thermo.as_ptr(), thermo.len(), n.as_ptr(), n.len(), $d ($d arg,)* &raw mut out, &raw mut detail) };
                    assert_eq!(code, 0); assert_eq!(out.to_bits(), $d expected.to_bits()); assert_eq!(detail, RmCombustionErrorDetail::default());
                    let before = out;
                    // SAFETY: null output must be rejected before any buffer use.
                    let code = unsafe { $d call(thermo.as_ptr(), thermo.len(), n.as_ptr(), n.len(), $d ($d arg,)* core::ptr::null_mut(), &raw mut detail) };
                    assert_eq!(code, 256 * i32::try_from(5 + [$d ($d arg),*].len()).unwrap() + 6);
                    assert_eq!(detail.field, text("out")); assert_eq!(detail.reason, text("the pointer is null"));
                    // SAFETY: empty length is valid memory; core rejects the mismatched mole count.
                    let code = unsafe { $d call(thermo.as_ptr(), thermo.len(), n.as_ptr(), 0, $d ($d arg,)* &raw mut out, &raw mut detail) };
                    assert_eq!(code, 769); assert_eq!(detail.code, code); assert_eq!(detail.field, text("n")); assert_eq!(detail.reason, text("must have one value for each species"));
                    // SAFETY: optional detail can be null and the error must still leave output unchanged.
                    assert_eq!(unsafe { $d call(thermo.as_ptr(), thermo.len(), n.as_ptr(), 0, $d ($d arg,)* &raw mut out, core::ptr::null_mut()) }, code);
                    assert_eq!(out.to_bits(), before.to_bits());
                }; }
                scalar!($cp, ricemath_combustion::mixture_cp_r(&species, &n, t).unwrap(), t);
                scalar!($h, h, t); scalar!($s, entropy, t, 1.0);
                let target_h = eqvalue("temperature_from_enthalpy", "h_r=");
                scalar!($th, ricemath_combustion::temperature_from_enthalpy(&species, &n, target_h).unwrap(), target_h);
                let target_s = eqvalue("temperature_from_entropy", "s_r="); let p_ratio = eqvalue("temperature_from_entropy", "p_ratio=");
                scalar!($ts, ricemath_combustion::temperature_from_entropy(&species, &n, target_s, p_ratio).unwrap(), target_s, p_ratio);
                // SAFETY: valid buffers; invalid temperature fails before output is written.
                let code = unsafe { $cp(thermo.as_ptr(), thermo.len(), n.as_ptr(), n.len(), 0.0, &raw mut out, &raw mut detail) };
                assert_eq!(code, 1281); assert_eq!(detail.field, text("t")); assert_eq!(detail.reason, text("must be finite and greater than 0"));
                let before = out;
                // SAFETY: null required output is checked before use.
                assert_eq!(unsafe { $cp(thermo.as_ptr(), thermo.len(), n.as_ptr(), n.len(), t, core::ptr::null_mut(), &raw mut detail) }, 1542);
                // SAFETY: optional detail can be null.
                assert_eq!(unsafe { $cp(thermo.as_ptr(), thermo.len(), n.as_ptr(), n.len(), 0.0, &raw mut out, core::ptr::null_mut()) }, code);
                assert_eq!(out.to_bits(), before.to_bits());
                }
                #[test]
                fn equilibrium() {
                    let species = species(); let thermo = thermo(&species); let mut detail = RmCombustionErrorDetail::default();
                let rows = include_str!($fixture);
                let eqvalue = |function: &str, key| rows.lines().find(|r| r.split('\t').next() == Some(function)).unwrap().split('\t').nth(3).unwrap().split(';').find_map(|p| p.strip_prefix(key)).unwrap().parse::<$t>().unwrap();
                let mut length = 0;
                // SAFETY: output points to a writable usize.
                assert_eq!(unsafe { $len(2, species.len(), &raw mut length, &raw mut detail) }, 0);
                assert_eq!(length, ricemath_combustion::equilibrium_work_len(2, species.len()));
                // SAFETY: null output is rejected before use.
                assert_eq!(unsafe { $len(2, species.len(), core::ptr::null_mut(), &raw mut detail) }, 774);
                assert_eq!(detail.field, text("out")); assert_eq!(detail.reason, text("the pointer is null"));
                let before = length;
                // SAFETY: writable output; overflow must leave it unchanged.
                assert_eq!(unsafe { $len(usize::MAX, species.len(), &raw mut length, &raw mut detail) }, 257);
                assert_eq!(detail.field, text("elements")); assert_eq!(detail.reason, text("workspace dimensions overflow"));
                // SAFETY: optional detail can be null.
                assert_eq!(unsafe { $len(usize::MAX, species.len(), &raw mut length, core::ptr::null_mut()) }, 257);
                assert_eq!(length, before);

                let eqrow = rows.lines().find(|r| r.starts_with("equilibrium_tp\t")).unwrap().split('\t').nth(3).unwrap();
                let b: std::vec::Vec<$t> = eqrow.split(';').find_map(|p| p.strip_prefix("b=")).unwrap().split(',').map(|v| v.parse().unwrap()).collect();
                let formula: std::vec::Vec<$t> = ["X", "Y"].into_iter().flat_map(|element| include_str!("../../tests/fixtures/species.tsv").lines().filter(|r| r.contains("\tnasa7\t")).take(6).map(move |r| r.split('\t').nth(2).unwrap().split(',').find_map(|v| v.strip_prefix(element).and_then(|v| v.strip_prefix(':'))).map_or(0.0, |v| v.parse().unwrap()))).collect();
                let system = System::new(&species, &formula, &b).unwrap();
                let csystem = RmCombustionSystem { thermo: thermo.as_ptr(), thermo_len: thermo.len(), formula: formula.as_ptr(), formula_len: formula.len(), b: b.as_ptr(), b_len: b.len() };
                let options = Options::<$t>::default(); let coptions = RmCombustionOptions { tol: options.tol, max_iter: options.max_iter };
                let work = std::vec![0.0; length];
                macro_rules! equilibrium { ($d call:ident, $d core:ident, $d target:expr) => {
                    let mut cn = std::vec![0.0; species.len()]; let mut cw = work.clone(); let mut nn = cn.clone(); let mut ww = cw.clone();
                    let expected = ricemath_combustion::$d core(&system, $d target, 1.0, &options, &mut nn, &mut ww).unwrap();
                    let mut out = RmCombustionEquilibrium { t: -1.0, n_total: -1.0, iterations: 0 };
                    // SAFETY: all descriptors and buffers remain valid and disjoint.
                    assert_eq!(unsafe { $d call(csystem, $d target, 1.0, coptions, cn.as_mut_ptr(), cn.len(), cw.as_mut_ptr(), cw.len(), &raw mut out, &raw mut detail) }, 0);
                    assert_eq!(out.t.to_bits(), expected.t.to_bits()); assert_eq!(out.n_total.to_bits(), expected.n_total.to_bits()); assert_eq!(out.iterations, expected.iterations); assert_eq!(detail, RmCombustionErrorDetail::default());
                    assert!(cn.iter().zip(nn).all(|(a,b)| a.to_bits() == b.to_bits()));
                    assert!(cw.iter().zip(ww).all(|(a,b)| a.to_bits() == b.to_bits()));
                    let before = out; let before_n = cn.clone(); let before_work = cw.clone();
                    // SAFETY: null output must be rejected before the core can mutate buffers.
                    assert_eq!(unsafe { $d call(csystem, $d target, 1.0, coptions, cn.as_mut_ptr(), cn.len(), cw.as_mut_ptr(), cw.len(), core::ptr::null_mut(), &raw mut detail) }, 2310);
                    assert_eq!(detail.field, text("out")); assert_eq!(detail.reason, text("the pointer is null"));
                    // SAFETY: invalid pressure fails core validation before any mutation.
                    let code = unsafe { $d call(csystem, $d target, 0.0, coptions, cn.as_mut_ptr(), cn.len(), cw.as_mut_ptr(), cw.len(), &raw mut out, &raw mut detail) };
                    assert_eq!(code, 769); assert_eq!(detail.code, code); assert_eq!(detail.field, text("p_ratio")); assert_eq!(detail.reason, text("must be finite and greater than 0"));
                    // SAFETY: optional detail can be null.
                    assert_eq!(unsafe { $d call(csystem, $d target, 0.0, coptions, cn.as_mut_ptr(), cn.len(), cw.as_mut_ptr(), cw.len(), &raw mut out, core::ptr::null_mut()) }, code);
                    assert_eq!(out, before); assert_eq!(cn, before_n); assert_eq!(cw, before_work);
                    let invalid_system = RmCombustionSystem { b: core::ptr::null(), ..csystem };
                    // SAFETY: nested null pointer must be rejected before any dereference.
                    assert_eq!(unsafe { $d call(invalid_system, $d target, 0.0, coptions, cn.as_mut_ptr(), cn.len(), cw.as_mut_ptr(), cw.len(), &raw mut out, &raw mut detail) }, 262);
                    assert_eq!(detail.field, text("system")); assert_eq!(out, before);
                }; }
                equilibrium!($tp, equilibrium_tp, eqvalue("equilibrium_tp", "t=")); equilibrium!($hp, equilibrium_hp, eqvalue("equilibrium_hp", "h_r=")); equilibrium!($sp, equilibrium_sp, eqvalue("equilibrium_sp", "s_r="));
                assert_eq!(offset_of!(RmCombustionEquilibrium<$t>, t), 0); assert_eq!(offset_of!(RmCombustionEquilibrium<$t>, n_total), size_of::<$t>());
                assert_eq!(offset_of!(RmCombustionEquilibrium<$t>, iterations), 2 * size_of::<$t>());
                assert_eq!(size_of::<RmCombustionEquilibrium<$t>>(), if size_of::<$t>() == 8 { 24 } else { 12 });
                }
            }
        };
    }
    group_tests!($, group_f64, f64, "../../tests/fixtures/cases.tsv", rm_combustion_equilibrium_work_len, rm_combustion_mixture_cp_r, rm_combustion_mixture_h_r, rm_combustion_mixture_s_r, rm_combustion_temperature_from_enthalpy, rm_combustion_temperature_from_entropy, rm_combustion_equilibrium_tp, rm_combustion_equilibrium_hp, rm_combustion_equilibrium_sp);
    group_tests!($, group_f32, f32, "../../tests/fixtures/cases_f32.tsv", rm_combustion_equilibrium_work_len_f32, rm_combustion_mixture_cp_r_f32, rm_combustion_mixture_h_r_f32, rm_combustion_mixture_s_r_f32, rm_combustion_temperature_from_enthalpy_f32, rm_combustion_temperature_from_entropy_f32, rm_combustion_equilibrium_tp_f32, rm_combustion_equilibrium_hp_f32, rm_combustion_equilibrium_sp_f32);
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
    // Given fixture inputs, a scalar export must return the core bits and reject a null output.
    #[rustfmt::skip]
    macro_rules! ok {
        ($call:ident, $want:expr, ($($a:expr),*), $null:expr) => {{
            let mut out: F = -1.0; let mut detail = RmCombustionErrorDetail::default();
            // SAFETY: fixture buffers are live, aligned and disjoint from output and detail.
            let code = unsafe { $call($($a,)* &raw mut out, &raw mut detail) };
            assert_eq!(code, 0); assert_eq!(out.to_bits(), $want.to_bits()); assert_eq!(detail, RmCombustionErrorDetail::default());
            let before = out;
            // SAFETY: a null output is rejected before any other use.
            let code = unsafe { $call($($a,)* core::ptr::null_mut(), &raw mut detail) };
            assert_eq!(code, $null); assert_eq!(detail.code, code); assert_eq!(detail.field, text("out")); assert_eq!(detail.reason, text("the pointer is null"));
            // SAFETY: a null detail is permitted and the code stays the same.
            assert_eq!(unsafe { $call($($a,)* core::ptr::null_mut(), core::ptr::null_mut()) }, code);
            assert_eq!(out.to_bits(), before.to_bits());
        }};
    }
    // Given an invalid input, a scalar export must return the full code and leave the output alone.
    #[rustfmt::skip]
    macro_rules! bad {
        ($call:ident, ($($a:expr),*), $code:expr, $field:literal, $reason:literal) => {{
            let before: F = -1.0; let mut out = before; let mut detail = RmCombustionErrorDetail::default();
            // SAFETY: fixture buffers are live, aligned and disjoint from output and detail.
            let code = unsafe { $call($($a,)* &raw mut out, &raw mut detail) };
            assert_eq!(code, $code); assert_eq!(detail.code, code); assert_eq!(detail.field, text($field)); assert_eq!(detail.reason, text($reason));
            // SAFETY: a null detail is permitted and the code stays the same.
            assert_eq!(unsafe { $call($($a,)* &raw mut out, core::ptr::null_mut()) }, code);
            assert_eq!(out.to_bits(), before.to_bits());
        }};
    }
    #[rustfmt::skip]
    macro_rules! flame_reaction_tests {
        ($m:ident, $t:ty, $cases:literal, $loss:literal, $rx:literal, $kin:literal, $cj:literal, $u:ident, $hp:ident, $uv:ident, $ex:ident, $lossf:ident, $pre:ident, $cjf:ident, $et:ident, $sr:ident, $er:ident, $rh:ident, $kp:ident, $rs:ident, $rcp:ident, $kc:ident, $arr:ident, $rev:ident, $rop:ident) => {
            mod $m {
                use super::*;
                use core::mem::{offset_of, size_of};
                use ricemath_combustion::{flame, reaction, Nasa7, Thermo};
                type F = $t;
                fn species(n: usize) -> std::vec::Vec<Nasa7<F>> {
                    include_str!("../../tests/fixtures/species.tsv").lines().filter(|r| r.contains("\tnasa7\t")).take(n).map(|r| {
                        let mut cols = r.split('\t'); let bounds = cols.nth(4).unwrap().split(',').map(|x| x.parse::<F>().unwrap()).collect::<std::vec::Vec<_>>();
                        let mut coefficients = cols.next().unwrap().split('|').map(|v| v.split(',').map(|x| x.parse::<F>().unwrap()).collect::<std::vec::Vec<_>>().try_into().unwrap());
                        let mut b = bounds.into_iter(); Nasa7::new(b.next().unwrap(), b.next().unwrap(), b.next().unwrap(), coefficients.next().unwrap(), coefficients.next().unwrap()).unwrap()
                    }).collect()
                }
                fn thermo(species: &[Nasa7<F>]) -> std::vec::Vec<RmCombustionThermo<F>> {
                    unsafe extern "C" fn eval(ctx: *mut core::ffi::c_void, kind: i32, t: F) -> F {
                        // SAFETY: test descriptors point to live NASA7 values.
                        let species = unsafe { &*ctx.cast::<Nasa7<F>>() };
                        match kind { 0 => species.cp_r(t), 1 => species.h_rt(t), 2 => species.s_r(t), _ => species.g_rt(t) }.unwrap()
                    }
                    species.iter().map(|v| { let (t_low, t_high) = v.t_range(); RmCombustionThermo { ctx: core::ptr::from_ref(v).cast_mut().cast(), t_low, t_high, eval: Some(eval) } }).collect()
                }
                // The input column of the first fixture row for a function and case.
                fn inputs(rows: &'static str, function: &str, case: &str) -> &'static str {
                    rows.lines().map(|r| r.split('\t').collect::<std::vec::Vec<_>>()).find(|c| c.first() == Some(&function) && c.get(1) == Some(&case)).unwrap().into_iter().skip(2).find(|c| c.contains('=')).unwrap()
                }
                fn text_of<'a>(inputs: &'a str, key: &str) -> &'a str { inputs.split(';').find_map(|p| p.strip_prefix(key)).unwrap() }
                fn val(inputs: &str, key: &str) -> std::vec::Vec<F> { text_of(inputs, key).split(',').map(|v| v.parse::<F>().unwrap()).collect() }
                fn one(inputs: &str, key: &str) -> F { val(inputs, key).into_iter().next().unwrap() }
                fn count(inputs: &str) -> usize { text_of(inputs, "species=").split(',').count() }
                #[test]
                fn flame_functions() {
                    let (rows, loss) = (include_str!($cases), include_str!($loss));
                    let hp = inputs(rows, "flame_temperature_hp", "xy_stoich");
                    let sp = species(count(hp)); let th = thermo(&sp);
                    let (r, p, t0) = (val(hp, "reactants="), val(hp, "products="), one(hp, "t_reactants="));
                    ok!($hp, flame::flame_temperature_hp(&sp, &r, t0, &p).unwrap(), (th.as_ptr(), th.len(), r.as_ptr(), r.len(), t0, p.as_ptr(), p.len()), 2054);
                    ok!($uv, flame::flame_temperature_uv(&sp, &r, t0, &p).unwrap(), (th.as_ptr(), th.len(), r.as_ptr(), r.len(), t0, p.as_ptr(), p.len()), 2054);
                    let u = inputs(rows, "mixture_u_r", "xy_stoich"); let (n, tu) = (val(u, "n="), one(u, "t="));
                    ok!($u, flame::mixture_u_r(&sp, &n, tu).unwrap(), (th.as_ptr(), th.len(), n.as_ptr(), n.len(), tu), 1542);
                    let e = inputs(rows, "explosion_pressure_ratio", "xy_stoich");
                    let (er, ep, et, etp) = (val(e, "reactants="), val(e, "products="), one(e, "t_reactants="), one(e, "t_products="));
                    ok!($ex, flame::explosion_pressure_ratio(&er, et, &ep, etp).unwrap(), (er.as_ptr(), er.len(), et, ep.as_ptr(), ep.len(), etp), 1798);
                    let l = inputs(loss, "flame_temperature_hp_loss", "xy_stoich_450.0");
                    let (lr, lp, lt, lh) = (val(l, "reactants="), val(l, "products="), one(l, "t_reactants="), one(l, "heat_loss_r="));
                    ok!($lossf, flame::flame_temperature_hp_loss(&sp, &lr, lt, &lp, lh).unwrap(), (th.as_ptr(), th.len(), lr.as_ptr(), lr.len(), lt, lp.as_ptr(), lp.len(), lh), 2310);
                    let q = inputs(loss, "preheat_temperature_hp", "xy_stoich_450.0");
                    let (qr, qp, qf) = (val(q, "reactants="), val(q, "products="), one(q, "t_flame="));
                    ok!($pre, flame::preheat_temperature_hp(&sp, &qr, &qp, qf).unwrap(), (th.as_ptr(), th.len(), qr.as_ptr(), qr.len(), qp.as_ptr(), qp.len(), qf), 2054);
                    let o = inputs(rows, "flame_temperature_hp", "t_r_out");
                    let (or, op, ot) = (val(o, "reactants="), val(o, "products="), one(o, "t_reactants="));
                    bad!($hp, (th.as_ptr(), th.len(), or.as_ptr(), or.len(), ot, op.as_ptr(), op.len()), 1282, "t_reactants", "is outside the temperature range of the species data");
                    // Given a detonation row, the result struct must hold the core values and keep its layout.
                    let row = include_str!($cj).lines().find(|r| r.starts_with("cj_detonation\t") && !r.contains("q_rt=0.0")).unwrap();
                    let c = row.split('\t').find(|c| c.contains("gamma=")).unwrap(); let (g, q) = (one(c, "gamma="), one(c, "q_rt="));
                    let want = flame::cj_detonation(g, q).unwrap();
                    let mut out = RmCombustionDetonation { mach: -1.0, p_ratio: -1.0, rho_ratio: -1.0, t_ratio: -1.0 }; let mut detail = RmCombustionErrorDetail::default();
                    // SAFETY: out and detail are live writable values.
                    assert_eq!(unsafe { $cjf(g, q, &raw mut out, &raw mut detail) }, 0);
                    assert!([out.mach, out.p_ratio, out.rho_ratio, out.t_ratio].iter().zip(want).all(|(x, y)| x.to_bits() == y.to_bits()));
                    let before = out;
                    // SAFETY: a negative heat release fails validation before output is written.
                    let code = unsafe { $cjf(g, -q, &raw mut out, &raw mut detail) };
                    assert_eq!(code, 513); assert_eq!(detail.code, code); assert_eq!(detail.field, text("q_rt")); assert_eq!(detail.reason, text("must be finite and >= 0")); assert_eq!(out, before);
                    // SAFETY: a null output is rejected; a null detail is permitted.
                    assert_eq!(unsafe { $cjf(g, q, core::ptr::null_mut(), &raw mut detail) }, 774);
                    assert_eq!(detail.field, text("out")); assert_eq!(detail.reason, text("the pointer is null"));
                    // SAFETY: a null output and a null detail give the same code.
                    assert_eq!(unsafe { $cjf(g, q, core::ptr::null_mut(), core::ptr::null_mut()) }, 774);
                    assert_eq!(size_of::<RmCombustionDetonation<F>>(), 4 * size_of::<F>());
                    assert_eq!([offset_of!(RmCombustionDetonation<F>, mach), offset_of!(RmCombustionDetonation<F>, p_ratio), offset_of!(RmCombustionDetonation<F>, rho_ratio), offset_of!(RmCombustionDetonation<F>, t_ratio)], [0, size_of::<F>(), 2 * size_of::<F>(), 3 * size_of::<F>()]);
                }
                #[test]
                fn reaction_functions() {
                    let (rows, rx, kin) = (include_str!($cases), include_str!($rx), include_str!($kin));
                    let h = inputs(rows, "reaction_h_r", "form_x2y");
                    let sp = species(count(h)); let th = thermo(&sp); let (nu, t) = (val(h, "nu="), one(h, "t="));
                    ok!($rh, reaction::reaction_h_r(&sp, &nu, t).unwrap(), (th.as_ptr(), th.len(), nu.as_ptr(), nu.len(), t), 1542);
                    ok!($kp, reaction::reaction_ln_kp(&sp, &nu, t).unwrap(), (th.as_ptr(), th.len(), nu.as_ptr(), nu.len(), t), 1542);
                    let s = inputs(rx, "reaction_s_r", "form_x2y"); let (nu, t) = (val(s, "nu="), one(s, "t="));
                    ok!($rs, reaction::reaction_s_r(&sp, &nu, t).unwrap(), (th.as_ptr(), th.len(), nu.as_ptr(), nu.len(), t), 1542);
                    ok!($rcp, reaction::reaction_cp_r(&sp, &nu, t).unwrap(), (th.as_ptr(), th.len(), nu.as_ptr(), nu.len(), t), 1542);
                    let k = inputs(rx, "reaction_ln_kc", "form_x2y"); let (knu, kt, kp) = (val(k, "nu="), one(k, "t="), one(k, "p_ref="));
                    ok!($kc, reaction::reaction_ln_kc(&sp, &knu, kt, kp).unwrap(), (th.as_ptr(), th.len(), knu.as_ptr(), knu.len(), kt, kp), 1798);
                    let a = inputs(kin, "arrhenius_rate", "a0-2.0"); let (aa, ab, ae, at) = (one(a, "a="), one(a, "b="), one(a, "ea_r="), one(a, "t="));
                    ok!($arr, reaction::arrhenius_rate(aa, ab, ae, at).unwrap(), (aa, ab, ae, at), 1286);
                    let v = inputs(kin, "reverse_rate_constant", "r0"); let (kf, lk) = (one(v, "kf="), one(v, "ln_kc="));
                    ok!($rev, reaction::reverse_rate_constant(kf, lk).unwrap(), (kf, lk), 774);
                    let g = inputs(kin, "rate_of_progress", "q0"); let (gf, gr, gc, gn) = (one(g, "kf="), one(g, "kr="), val(g, "conc="), val(g, "nu="));
                    ok!($rop, reaction::rate_of_progress(gf, gr, &gc, &gn).unwrap(), (gf, gr, gc.as_ptr(), gc.len(), gn.as_ptr(), gn.len()), 1798);
                    let s = inputs(rows, "stoichiometric_ratio", "x2/y2"); let (sv, sf, so) = (val(s, "valence="), val(s, "fuel="), val(s, "oxidizer="));
                    ok!($sr, reaction::stoichiometric_ratio(&sv, &sf, &so).unwrap(), (sv.as_ptr(), sv.len(), sf.as_ptr(), sf.len(), so.as_ptr(), so.len()), 1798);
                    let q = inputs(rows, "equivalence_ratio", "x2/y2"); let qr = one(q, "ratio=");
                    ok!($er, reaction::equivalence_ratio(&sv, &sf, &so, qr).unwrap(), (sv.as_ptr(), sv.len(), sf.as_ptr(), sf.len(), so.as_ptr(), so.len(), qr), 2054);
                    let bad = inputs(rows, "stoichiometric_ratio", "short"); let (bv, bf, bo) = (val(bad, "valence="), val(bad, "fuel="), val(bad, "oxidizer="));
                    bad!($sr, (bv.as_ptr(), bv.len(), bf.as_ptr(), bf.len(), bo.as_ptr(), bo.len()), 769, "fuel", "must have one value per element");
                    let et = inputs(rows, "element_totals", "xy_a"); let n = val(et, "n="); let elements = text_of(et, "elements=").split(',').collect::<std::vec::Vec<_>>();
                    let formula: std::vec::Vec<F> = elements.iter().flat_map(|e| include_str!("../../tests/fixtures/species.tsv").lines().filter(|r| r.contains("\tnasa7\t")).take(n.len()).map(move |r| r.split('\t').nth(2).unwrap().split(',').find_map(|v| v.strip_prefix(e).and_then(|v| v.strip_prefix(':'))).map_or(0.0, |v| v.parse::<F>().unwrap()))).collect();
                    let mut want = std::vec![0.0; elements.len()]; reaction::element_totals(&formula, &n, &mut want).unwrap();
                    let mut b = std::vec![-1.0; elements.len()]; let mut detail = RmCombustionErrorDetail::default();
                    // SAFETY: disjoint live buffers have the stated lengths.
                    assert_eq!(unsafe { $et(formula.as_ptr(), formula.len(), n.as_ptr(), n.len(), b.as_mut_ptr(), b.len(), &raw mut detail) }, 0);
                    assert!(b.iter().zip(&want).all(|(x, y)| x.to_bits() == y.to_bits())); assert_eq!(detail, RmCombustionErrorDetail::default());
                    let before = b.clone();
                    // SAFETY: a null output buffer is rejected before any use.
                    let code = unsafe { $et(formula.as_ptr(), formula.len(), n.as_ptr(), n.len(), core::ptr::null_mut(), b.len(), &raw mut detail) };
                    assert_eq!(code, 1286); assert_eq!(detail.field, text("b")); assert_eq!(detail.reason, text("the pointer is null"));
                    // SAFETY: a null output buffer and a null detail give the same code.
                    assert_eq!(unsafe { $et(formula.as_ptr(), formula.len(), n.as_ptr(), n.len(), core::ptr::null_mut(), b.len(), core::ptr::null_mut()) }, code);
                    assert!(b.iter().zip(&before).all(|(x, y)| x.to_bits() == y.to_bits()));
                }
            }
        };
    }
    flame_reaction_tests!(
        flame_reaction_f64,
        f64,
        "../../tests/fixtures/cases.tsv",
        "../../tests/data/flameloss.tsv",
        "../../tests/data/rxthermo.tsv",
        "../../tests/data/kinetics.tsv",
        "../../tests/data/cjdetonation.tsv",
        rm_combustion_mixture_u_r,
        rm_combustion_flame_temperature_hp,
        rm_combustion_flame_temperature_uv,
        rm_combustion_explosion_pressure_ratio,
        rm_combustion_flame_temperature_hp_loss,
        rm_combustion_preheat_temperature_hp,
        rm_combustion_cj_detonation,
        rm_combustion_element_totals,
        rm_combustion_stoichiometric_ratio,
        rm_combustion_equivalence_ratio,
        rm_combustion_reaction_h_r,
        rm_combustion_reaction_ln_kp,
        rm_combustion_reaction_s_r,
        rm_combustion_reaction_cp_r,
        rm_combustion_reaction_ln_kc,
        rm_combustion_arrhenius_rate,
        rm_combustion_reverse_rate_constant,
        rm_combustion_rate_of_progress
    );
    flame_reaction_tests!(
        flame_reaction_f32,
        f32,
        "../../tests/fixtures/cases_f32.tsv",
        "../../tests/data/flameloss_f32.tsv",
        "../../tests/data/rxthermo_f32.tsv",
        "../../tests/data/kinetics_f32.tsv",
        "../../tests/data/cjdetonation_f32.tsv",
        rm_combustion_mixture_u_r_f32,
        rm_combustion_flame_temperature_hp_f32,
        rm_combustion_flame_temperature_uv_f32,
        rm_combustion_explosion_pressure_ratio_f32,
        rm_combustion_flame_temperature_hp_loss_f32,
        rm_combustion_preheat_temperature_hp_f32,
        rm_combustion_cj_detonation_f32,
        rm_combustion_element_totals_f32,
        rm_combustion_stoichiometric_ratio_f32,
        rm_combustion_equivalence_ratio_f32,
        rm_combustion_reaction_h_r_f32,
        rm_combustion_reaction_ln_kp_f32,
        rm_combustion_reaction_s_r_f32,
        rm_combustion_reaction_cp_r_f32,
        rm_combustion_reaction_ln_kc_f32,
        rm_combustion_arrhenius_rate_f32,
        rm_combustion_reverse_rate_constant_f32,
        rm_combustion_rate_of_progress_f32
    );
    // Given a fixture row, a rocket export must return the core bits, reject bad input and null pointers.
    #[rustfmt::skip]
    macro_rules! rocket_tests {
        ($m:ident, $t:ty, $cases:literal, $shock:literal, $fg:ident, $fs:ident, $rf:ident, $cv:ident, $tc:ident, $ev:ident, $ar:ident, $pr:ident, $ma:ident, $ns:ident, $ms:ident, $rs:ident) => {
            mod $m {
                use super::*;
                use core::mem::{offset_of, size_of};
                use ricemath_combustion::{rocket_frozen, rocket_gamma, rocket_shifting, Nasa7, Options, System, Thermo};
                type F = $t;
                // The input column of the first fixture row of a function whose input holds `needle`.
                fn inputs(function: &str, needle: &str) -> &'static str {
                    include_str!($cases).lines().map(|r| r.split('\t').collect::<std::vec::Vec<_>>()).find(|c| c.first() == Some(&function) && c.get(3).is_some_and(|i| i.contains(needle))).unwrap().into_iter().nth(3).unwrap()
                }
                fn text_of<'a>(inputs: &'a str, key: &str) -> &'a str { inputs.split(';').find_map(|p| p.strip_prefix(key)).unwrap() }
                fn val(inputs: &str, key: &str) -> std::vec::Vec<F> { text_of(inputs, key).split(',').map(|v| v.parse::<F>().unwrap()).collect() }
                fn one(inputs: &str, key: &str) -> F { text_of(inputs, key).parse::<F>().unwrap() }
                fn species(n: usize) -> std::vec::Vec<Nasa7<F>> {
                    include_str!("../../tests/fixtures/species.tsv").lines().filter(|r| r.contains("\tnasa7\t")).take(n).map(|r| {
                        let mut cols = r.split('\t'); let bounds = cols.nth(4).unwrap().split(',').map(|x| x.parse::<F>().unwrap()).collect::<std::vec::Vec<_>>();
                        let mut coefficients = cols.next().unwrap().split('|').map(|v| v.split(',').map(|x| x.parse::<F>().unwrap()).collect::<std::vec::Vec<_>>().try_into().unwrap());
                        let mut b = bounds.into_iter(); Nasa7::new(b.next().unwrap(), b.next().unwrap(), b.next().unwrap(), coefficients.next().unwrap(), coefficients.next().unwrap()).unwrap()
                    }).collect()
                }
                fn thermo(species: &[Nasa7<F>]) -> std::vec::Vec<RmCombustionThermo<F>> {
                    unsafe extern "C" fn eval(ctx: *mut core::ffi::c_void, kind: i32, t: F) -> F {
                        // SAFETY: test descriptors point to live NASA7 values.
                        let species = unsafe { &*ctx.cast::<Nasa7<F>>() };
                        match kind { 0 => species.cp_r(t), 1 => species.h_rt(t), 2 => species.s_r(t), _ => species.g_rt(t) }.unwrap()
                    }
                    species.iter().map(|v| { let (t_low, t_high) = v.t_range(); RmCombustionThermo { ctx: core::ptr::from_ref(v).cast_mut().cast(), t_low, t_high, eval: Some(eval) } }).collect()
                }
                fn rocket_bits(r: &RmCombustionRocket<F>) -> [u64; 9] { [r.t_chamber, r.t_throat, r.pt_pc, r.t_exit, r.velocity_exit, r.area_ratio, r.cstar, r.cf, r.isp_vacuum].map(|v| u64::from(v.to_bits())) }
                fn core_bits(r: ricemath_combustion::Rocket<F>) -> [u64; 9] { rocket_bits(&r.into()) }
                #[test]
                fn frozen_functions() {
                    let g = inputs("frozen_gamma", "t=300.0"); let sp = species(text_of(g, "species=").split(',').count()); let th = thermo(&sp);
                    let (n, t) = (val(g, "n="), one(g, "t="));
                    ok!($fg, rocket_frozen::frozen_gamma(&sp, &n, t).unwrap(), (th.as_ptr(), th.len(), n.as_ptr(), n.len(), t), 1542);
                    let s = inputs("frozen_sound_speed", "t=300.0"); let (n, m, t) = (val(s, "n="), val(s, "molar_mass="), one(s, "t="));
                    ok!($fs, rocket_frozen::frozen_sound_speed(&sp, &n, &m, t).unwrap(), (th.as_ptr(), th.len(), n.as_ptr(), n.len(), m.as_ptr(), m.len(), t), 2054);
                    bad!($fg, (th.as_ptr(), th.len(), n.as_ptr(), 0, t), 769, "n", "must have one value for each species");
                    let r = inputs("rocket_frozen", "pc_pe=10.0"); let (n, m, tc, pp) = (val(r, "n="), val(r, "molar_mass="), one(r, "t_c="), one(r, "pc_pe="));
                    let want = core_bits(rocket_frozen::rocket_frozen(&sp, &n, &m, tc, pp).unwrap());
                    let mut out = RmCombustionRocket { t_chamber: -1.0, t_throat: -1.0, pt_pc: -1.0, t_exit: -1.0, velocity_exit: -1.0, area_ratio: -1.0, cstar: -1.0, cf: -1.0, isp_vacuum: -1.0 }; let mut detail = RmCombustionErrorDetail::default();
                    // SAFETY: fixture buffers are live, aligned and disjoint from output and detail.
                    assert_eq!(unsafe { $rf(th.as_ptr(), th.len(), n.as_ptr(), n.len(), m.as_ptr(), m.len(), tc, pp, &raw mut out, &raw mut detail) }, 0);
                    assert_eq!(rocket_bits(&out), want); assert_eq!(detail, RmCombustionErrorDetail::default());
                    let before = out;
                    // SAFETY: pc_pe 1 fails validation before output is written.
                    let code = unsafe { $rf(th.as_ptr(), th.len(), n.as_ptr(), n.len(), m.as_ptr(), m.len(), tc, 1.0, &raw mut out, &raw mut detail) };
                    assert_eq!(code, 2049); assert_eq!(detail.code, code); assert_eq!(detail.field, text("pc_pe")); assert_eq!(detail.reason, text("must be finite and greater than 1")); assert_eq!(out, before);
                    // SAFETY: a null output is rejected before any use; a null detail is permitted.
                    assert_eq!(unsafe { $rf(th.as_ptr(), th.len(), n.as_ptr(), n.len(), m.as_ptr(), m.len(), tc, pp, core::ptr::null_mut(), &raw mut detail) }, 2310);
                    assert_eq!(detail.field, text("out")); assert_eq!(detail.reason, text("the pointer is null"));
                    // SAFETY: a null output and a null detail give the same code.
                    assert_eq!(unsafe { $rf(th.as_ptr(), th.len(), n.as_ptr(), n.len(), m.as_ptr(), m.len(), tc, pp, core::ptr::null_mut(), core::ptr::null_mut()) }, 2310);
                    assert_eq!(size_of::<RmCombustionRocket<F>>(), 9 * size_of::<F>());
                    assert_eq!([offset_of!(RmCombustionRocket<F>, t_chamber), offset_of!(RmCombustionRocket<F>, pt_pc), offset_of!(RmCombustionRocket<F>, cstar), offset_of!(RmCombustionRocket<F>, isp_vacuum)], [0, 2 * size_of::<F>(), 6 * size_of::<F>(), 8 * size_of::<F>()]);
                }
                #[test]
                fn gamma_functions() {
                    let c = inputs("characteristic_velocity", "t_c=3000.0"); let (g, r, t) = (one(c, "gamma="), one(c, "r_specific="), one(c, "t_c="));
                    ok!($cv, rocket_gamma::characteristic_velocity(g, r, t).unwrap(), (g, r, t), 1030);
                    bad!($cv, (g, r, 0.0), 769, "t_c", "must be finite and greater than 0");
                    let f = inputs("thrust_coefficient", "pa_pc=0.0"); let (g, pe, pa, ar) = (one(f, "gamma="), one(f, "pe_pc="), one(f, "pa_pc="), one(f, "area_ratio="));
                    ok!($tc, rocket_gamma::thrust_coefficient(g, pe, pa, ar).unwrap(), (g, pe, pa, ar), 1286);
                    let e = inputs("exhaust_velocity", "gamma="); let (g, r, t, pe) = (one(e, "gamma="), one(e, "r_specific="), one(e, "t_c="), one(e, "pe_pc="));
                    ok!($ev, rocket_gamma::exhaust_velocity(g, r, t, pe).unwrap(), (g, r, t, pe), 1286);
                    let a = inputs("area_ratio_from_mach", "mach=2.0"); let (g, m) = (one(a, "gamma="), one(a, "mach="));
                    ok!($ar, rocket_gamma::area_ratio_from_mach(g, m).unwrap(), (g, m), 774);
                    ok!($pr, rocket_gamma::pressure_ratio_from_mach(g, m).unwrap(), (g, m), 774);
                    let q = inputs("mach_from_area_ratio", "area_ratio=4.0;supersonic=1"); let (g, ar) = (one(q, "gamma="), one(q, "area_ratio="));
                    ok!($ma, rocket_gamma::mach_from_area_ratio(g, ar, true).unwrap(), (g, ar, 1), 1030);
                    ok!($ma, rocket_gamma::mach_from_area_ratio(g, ar, false).unwrap(), (g, ar, 0), 1030);
                    bad!($ma, (g, ar, 2), 769, "supersonic", "must be 0 or 1");
                    let p = include_str!($shock).lines().find(|r| r.starts_with("mach_from_shock_pressure_ratio\t")).unwrap(); let mut c = p.split('\t');
                    let (g, pr) = (c.nth(1).unwrap().parse::<F>().unwrap(), c.next().unwrap().parse::<F>().unwrap());
                    ok!($ms, rocket_gamma::mach_from_shock_pressure_ratio(g, pr).unwrap(), (g, pr), 774);
                    let want = rocket_gamma::normal_shock(g, m).unwrap().map(|v| u64::from(v.to_bits()));
                    let mut out = RmCombustionShock { mach: -1.0, p_ratio: -1.0, rho_ratio: -1.0, t_ratio: -1.0, p0_ratio: -1.0 }; let mut detail = RmCombustionErrorDetail::default();
                    // SAFETY: out and detail are live writable values.
                    assert_eq!(unsafe { $ns(g, m, &raw mut out, &raw mut detail) }, 0);
                    assert_eq!([out.mach, out.p_ratio, out.rho_ratio, out.t_ratio, out.p0_ratio].map(|v| u64::from(v.to_bits())), want);
                    let before = out;
                    // SAFETY: mach below 1 fails validation before output is written.
                    let code = unsafe { $ns(g, 0.5, &raw mut out, &raw mut detail) };
                    assert_eq!(code, 513); assert_eq!(detail.code, code); assert_eq!(detail.field, text("mach")); assert_eq!(out, before);
                    // SAFETY: a null output is rejected; a null detail is permitted.
                    assert_eq!(unsafe { $ns(g, m, core::ptr::null_mut(), &raw mut detail) }, 774);
                    assert_eq!(detail.field, text("out")); assert_eq!(detail.reason, text("the pointer is null"));
                    // SAFETY: a null output and a null detail give the same code.
                    assert_eq!(unsafe { $ns(g, m, core::ptr::null_mut(), core::ptr::null_mut()) }, 774);
                    assert_eq!(size_of::<RmCombustionShock<F>>(), 5 * size_of::<F>());
                    assert_eq!([offset_of!(RmCombustionShock<F>, mach), offset_of!(RmCombustionShock<F>, t_ratio), offset_of!(RmCombustionShock<F>, p0_ratio)], [0, 3 * size_of::<F>(), 4 * size_of::<F>()]);
                }
                #[test]
                fn shifting_function() {
                    let r = inputs("rocket_shifting", "pc_pe=68.0"); let sp = species(text_of(r, "species=").split(',').count()); let th = thermo(&sp);
                    let (b, m) = (val(r, "b="), val(r, "molar_mass=")); let (h, pcr, pp) = (one(r, "h_r="), one(r, "pc_ratio="), one(r, "pc_pe="));
                    let formula: std::vec::Vec<F> = text_of(r, "elements=").split(',').flat_map(|element| include_str!("../../tests/fixtures/species.tsv").lines().filter(|r| r.contains("\tnasa7\t")).take(sp.len()).map(move |r| r.split('\t').nth(2).unwrap().split(',').find_map(|v| v.strip_prefix(element).and_then(|v| v.strip_prefix(':'))).map_or(0.0, |v| v.parse().unwrap()))).collect();
                    let system = System::new(&sp, &formula, &b).unwrap(); let options = Options::<F>::default();
                    let mut length = 0; let mut detail = RmCombustionErrorDetail::default();
                    // SAFETY: output points to a writable usize.
                    assert_eq!(unsafe { rm_combustion_equilibrium_work_len(system.elements(), sp.len(), &raw mut length, &raw mut detail) }, 0);
                    let (mut cn, mut cw) = (std::vec![0.0; sp.len()], std::vec![0.0; length]); let (mut nn, mut ww) = (cn.clone(), cw.clone());
                    let want = core_bits(rocket_shifting::rocket_shifting(&system, &m, h, pcr, pp, &options, &mut nn, &mut ww).unwrap());
                    let csystem = RmCombustionSystem { thermo: th.as_ptr(), thermo_len: th.len(), formula: formula.as_ptr(), formula_len: formula.len(), b: b.as_ptr(), b_len: b.len() };
                    let co = RmCombustionOptions { tol: options.tol, max_iter: options.max_iter };
                    let mut out = RmCombustionRocket { t_chamber: -1.0, t_throat: -1.0, pt_pc: -1.0, t_exit: -1.0, velocity_exit: -1.0, area_ratio: -1.0, cstar: -1.0, cf: -1.0, isp_vacuum: -1.0 };
                    // SAFETY: all descriptors and buffers remain valid and disjoint.
                    assert_eq!(unsafe { $rs(csystem, m.as_ptr(), m.len(), h, pcr, pp, co, cn.as_mut_ptr(), cn.len(), cw.as_mut_ptr(), cw.len(), &raw mut out, &raw mut detail) }, 0);
                    assert_eq!(rocket_bits(&out), want); assert_eq!(detail, RmCombustionErrorDetail::default());
                    assert!(cn.iter().zip(&nn).all(|(a, b)| a.to_bits() == b.to_bits()));
                    let before = out;
                    // SAFETY: a molar mass count that differs from the species count fails validation.
                    let code = unsafe { $rs(csystem, m.as_ptr(), 0, h, pcr, pp, co, cn.as_mut_ptr(), cn.len(), cw.as_mut_ptr(), cw.len(), &raw mut out, &raw mut detail) };
                    assert_eq!(code, 513); assert_eq!(detail.code, code); assert_eq!(detail.field, text("molar_mass")); assert_eq!(detail.reason, text("must have one value for each species")); assert_eq!(out, before);
                    // SAFETY: optional detail can be null.
                    assert_eq!(unsafe { $rs(csystem, m.as_ptr(), 0, h, pcr, pp, co, cn.as_mut_ptr(), cn.len(), cw.as_mut_ptr(), cw.len(), &raw mut out, core::ptr::null_mut()) }, code);
                    // SAFETY: a null output is rejected before any use; a null detail is permitted.
                    assert_eq!(unsafe { $rs(csystem, m.as_ptr(), m.len(), h, pcr, pp, co, cn.as_mut_ptr(), cn.len(), cw.as_mut_ptr(), cw.len(), core::ptr::null_mut(), &raw mut detail) }, 3078);
                    assert_eq!(detail.field, text("out")); assert_eq!(detail.reason, text("the pointer is null"));
                    // SAFETY: a null output and a null detail give the same code.
                    assert_eq!(unsafe { $rs(csystem, m.as_ptr(), m.len(), h, pcr, pp, co, cn.as_mut_ptr(), cn.len(), cw.as_mut_ptr(), cw.len(), core::ptr::null_mut(), core::ptr::null_mut()) }, 3078);
                    assert_eq!(out, before);
                }
            }
        };
    }
    rocket_tests!(
        rocket_f64,
        f64,
        "../../tests/fixtures/cases.tsv",
        "../../tests/data/normalshock.tsv",
        rm_combustion_frozen_gamma,
        rm_combustion_frozen_sound_speed,
        rm_combustion_rocket_frozen,
        rm_combustion_characteristic_velocity,
        rm_combustion_thrust_coefficient,
        rm_combustion_exhaust_velocity,
        rm_combustion_area_ratio_from_mach,
        rm_combustion_pressure_ratio_from_mach,
        rm_combustion_mach_from_area_ratio,
        rm_combustion_normal_shock,
        rm_combustion_mach_from_shock_pressure_ratio,
        rm_combustion_rocket_shifting
    );
    rocket_tests!(
        rocket_f32,
        f32,
        "../../tests/fixtures/cases_f32.tsv",
        "../../tests/data/normalshock_f32.tsv",
        rm_combustion_frozen_gamma_f32,
        rm_combustion_frozen_sound_speed_f32,
        rm_combustion_rocket_frozen_f32,
        rm_combustion_characteristic_velocity_f32,
        rm_combustion_thrust_coefficient_f32,
        rm_combustion_exhaust_velocity_f32,
        rm_combustion_area_ratio_from_mach_f32,
        rm_combustion_pressure_ratio_from_mach_f32,
        rm_combustion_mach_from_area_ratio_f32,
        rm_combustion_normal_shock_f32,
        rm_combustion_mach_from_shock_pressure_ratio_f32,
        rm_combustion_rocket_shifting_f32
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
