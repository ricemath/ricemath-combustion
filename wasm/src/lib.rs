//! Numbered WebAssembly ABI for combustion thermochemistry.
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_combustion::{self as core_api, Error, Float, Nasa7, Options, System};
use ricemath_combustion_capi::{self as capi, RmCombustionErrorDetail};
mod uncertain;
/// Malformed call status.
pub const RM_COMBUSTION_WASM_BAD_CALL: i32 = 100;
const LIMIT: usize = 16_777_216;
/// Failure at the record boundary or in the core.
#[derive(Debug)]
pub enum Fault {
    /// Invalid function number, count or record.
    BadCall(&'static str),
    /// Core failure, preserving its diagnostics.
    Core(Error),
}
#[rustfmt::skip]
impl From<Error> for Fault { fn from(e: Error) -> Self { Self::Core(e) } }
/// Stable function numbers, in C export declaration order.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 53] = [
    c"equilibrium_work_len", c"mixture_cp_r", c"mixture_h_r", c"mixture_s_r", c"temperature_from_enthalpy", c"temperature_from_entropy", c"equilibrium_tp", c"equilibrium_hp",
    c"equilibrium_sp", c"solve_dense", c"mixture_u_r", c"flame_temperature_hp", c"flame_temperature_uv", c"explosion_pressure_ratio", c"flame_temperature_hp_loss", c"preheat_temperature_hp",
    c"cj_detonation", c"element_totals", c"stoichiometric_ratio", c"equivalence_ratio", c"reaction_h_r", c"reaction_ln_kp", c"reaction_s_r", c"reaction_cp_r",
    c"reaction_ln_kc", c"arrhenius_rate", c"reverse_rate_constant", c"rate_of_progress", c"frozen_gamma", c"frozen_sound_speed", c"rocket_frozen", c"characteristic_velocity",
    c"thrust_coefficient", c"exhaust_velocity", c"area_ratio_from_mach", c"pressure_ratio_from_mach", c"mach_from_area_ratio", c"normal_shock", c"mach_from_shock_pressure_ratio", c"rocket_shifting",
    c"falloff_rate_lindemann", c"falloff_rate_troe", c"falloff_rate_sri",
    c"equilibrium_condensed_tp", c"equilibrium_derivatives", c"equilibrium_ions_tp", c"equilibrium_newton_tp", c"equilibrium_newton_hp", c"equilibrium_newton_sp", c"equilibrium_sound_speed", c"reflected_shock",
    c"rocket_finite_area", c"rocket_finite_area_with_options",
];
#[derive(Default)]
#[rustfmt::skip]
struct State { args: Vec<f64>, out: Vec<f64>, detail: RmCombustionErrorDetail }
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }
struct Reader<'a>(&'a [f64]);
#[rustfmt::skip]
impl Reader<'_> {
    fn raw(&mut self) -> Result<f64, Fault> { let (v, rest) = self.0.split_first().ok_or(Fault::BadCall("missing argument"))?; self.0 = rest; Ok(*v) }
    fn scalar<T: Float>(&mut self) -> Result<T, Fault> { Ok(T::from_f64(self.raw()?)) }
    fn count(&mut self) -> Result<usize, Fault> { let v = self.raw()?; if (0.0..=9_007_199_254_740_991.0).contains(&v) && v.to_string().parse::<u64>().is_ok() { return v.to_string().parse().map_err(|_| Fault::BadCall("integer overflow")); } let bits = v.to_bits(); if bits > 9_007_199_254_740_991 { usize::try_from(bits).map_err(|_| Fault::BadCall("integer overflow")) } else { Err(Fault::BadCall("invalid integer")) } }
    fn flag(&mut self) -> Result<bool, Fault> { match self.raw()? { 0.0 => Ok(false), 1.0 => Ok(true), _ => Err(Fault::BadCall("invalid boolean")) } }
    fn take<T: Float>(&mut self, count: usize) -> Result<Vec<T>, Fault> { let v = self.0.get(..count).ok_or(Fault::BadCall("short list"))?; self.0 = self.0.get(count..).ok_or(Fault::BadCall("short list"))?; Ok(v.iter().map(|v| T::from_f64(*v)).collect()) }
    fn list<T: Float>(&mut self, last: bool) -> Result<Vec<T>, Fault> { let count = if last { self.0.len() } else { self.count()? }; self.take(count) }
    fn thermo<T: Float>(&mut self) -> Result<Vec<Nasa7<T>>, Fault> {
        let count = self.count()?; if count > self.0.len() / 17 { return Err(Fault::BadCall("short species list")); }
        (0..count).map(|_| { let low_t = self.scalar()?; let mid = self.scalar()?; let high_t = self.scalar()?;
            let mut low = [T::ZERO; 7]; let mut high = low;
            for v in &mut low { *v = self.scalar()?; } for v in &mut high { *v = self.scalar()?; }
            Ok(Nasa7::new(low_t, mid, high_t, low, high)?) }).collect()
    }
    fn options<T: Float>(&mut self) -> Result<Options<T>, Fault> { let mut v = Options::default(); v.tol = self.scalar()?; v.max_iter = u32::try_from(self.count()?).map_err(|_| Fault::BadCall("invalid iteration count"))?; Ok(v) }
    fn end(&self) -> Result<(), Fault> { if self.0.is_empty() { Ok(()) } else { Err(Fault::BadCall("extra arguments")) } }
}
/// Decodes a numbered call and returns core result fields followed by mutated slices.
/// # Errors
/// Returns `BadCall` for malformed records and `Core` for a core failure; clears output on failure.
#[rustfmt::skip]
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > LIMIT { return Err(Fault::BadCall("argument limit")); }
    let result = dispatch::<T>(function, &mut Reader(args), out);
    if result.is_err() { out.clear(); }
    result
}
#[rustfmt::skip]
fn rocket<T: Float>(v: core_api::Rocket<T>, out: &mut Vec<f64>) {
    out.extend([v.t_chamber,v.t_throat,v.pt_pc,v.t_exit,v.velocity_exit,v.area_ratio,v.cstar,v.cf,v.isp_vacuum].map(Float::to_f64));
}
#[rustfmt::skip]
fn equilibrium<T: Float>(v: core_api::Equilibrium<T>, out: &mut Vec<f64>) { out.extend([v.t.to_f64(), v.n_total.to_f64(), f64::from(v.iterations)]); }
#[rustfmt::skip]
fn tail<T: Float>(n: Vec<T>, work: Vec<T>, out: &mut Vec<f64>) { out.extend(n.into_iter().map(Float::to_f64)); out.extend(work.into_iter().map(Float::to_f64)); }
#[rustfmt::skip]
fn finite_input<T: Float>(r: &mut Reader<'_>) -> Result<core_api::rocket_finite_area::FiniteAreaInput<T>, Fault> { Ok(core_api::rocket_finite_area::FiniteAreaInput { h_r: r.scalar()?, pinj_ratio: r.scalar()?, pinj_pe: r.scalar()?, ac_at: r.scalar()? }) }
#[rustfmt::skip]
fn finite<T: Float>(v: core_api::rocket_finite_area::FiniteAreaRocket<T>, out: &mut Vec<f64>) {
    for s in [v.injector, v.combustor] { out.extend([s.t, s.p_ratio, s.velocity, s.n_total].map(Float::to_f64)); }
    out.push(v.p_inf_ratio.to_f64()); rocket(v.rocket, out);
}
#[rustfmt::skip]
fn dispatch<T: Float>(function: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        0 => { let elements = r.count()?; let species = r.count()?; r.end()?; let rows = elements.checked_add(1).ok_or(Fault::BadCall("workspace overflow"))?; rows.checked_mul(rows.checked_add(1).ok_or(Fault::BadCall("workspace overflow"))?).and_then(|v| species.checked_mul(2)?.checked_add(v)).ok_or(Fault::BadCall("workspace overflow"))?; let v = core_api::equilibrium_tp::equilibrium_work_len(elements, species); out.push(integer(v)); },
        1 => { let thermo = r.thermo::<T>()?; let n = r.list::<T>(false)?; let t = r.scalar::<T>()?; r.end()?; out.push(core_api::mixture::mixture_cp_r(&thermo, &n, t)?.to_f64()); },
        2 => { let thermo = r.thermo::<T>()?; let n = r.list::<T>(false)?; let t = r.scalar::<T>()?; r.end()?; out.push(core_api::mixture::mixture_h_r(&thermo, &n, t)?.to_f64()); },
        3 => { let thermo = r.thermo::<T>()?; let n = r.list::<T>(false)?; let t = r.scalar::<T>()?; let p_ratio = r.scalar::<T>()?; r.end()?; out.push(core_api::mixture::mixture_s_r(&thermo, &n, t, p_ratio)?.to_f64()); },
        4 => { let thermo = r.thermo::<T>()?; let n = r.list::<T>(false)?; let h_r = r.scalar::<T>()?; r.end()?; out.push(core_api::mixture::temperature_from_enthalpy(&thermo, &n, h_r)?.to_f64()); },
        5 => { let thermo = r.thermo::<T>()?; let n = r.list::<T>(false)?; let s_r = r.scalar::<T>()?; let p_ratio = r.scalar::<T>()?; r.end()?; out.push(core_api::mixture::temperature_from_entropy(&thermo, &n, s_r, p_ratio)?.to_f64()); },
        6 => { let thermo = r.thermo::<T>()?; let formula = r.list::<T>(false)?; let b = r.list::<T>(false)?; let system = System::new(&thermo, &formula, &b)?; let t = r.scalar::<T>()?; let p_ratio = r.scalar::<T>()?; let options = r.options::<T>()?; let mut n = r.list::<T>(false)?; let mut work = r.list::<T>(true)?; r.end()?; let v = core_api::equilibrium_tp::equilibrium_tp(&system, t, p_ratio, &options, &mut n, &mut work)?; out.extend([v.t.to_f64(), v.n_total.to_f64(), f64::from(v.iterations)]); out.extend(n.into_iter().map(Float::to_f64)); out.extend(work.into_iter().map(Float::to_f64)); },
        7 => { let thermo = r.thermo::<T>()?; let formula = r.list::<T>(false)?; let b = r.list::<T>(false)?; let system = System::new(&thermo, &formula, &b)?; let h_r = r.scalar::<T>()?; let p_ratio = r.scalar::<T>()?; let options = r.options::<T>()?; let mut n = r.list::<T>(false)?; let mut work = r.list::<T>(true)?; r.end()?; let v = core_api::equilibrium_hs::equilibrium_hp(&system, h_r, p_ratio, &options, &mut n, &mut work)?; out.extend([v.t.to_f64(), v.n_total.to_f64(), f64::from(v.iterations)]); out.extend(n.into_iter().map(Float::to_f64)); out.extend(work.into_iter().map(Float::to_f64)); },
        8 => { let thermo = r.thermo::<T>()?; let formula = r.list::<T>(false)?; let b = r.list::<T>(false)?; let system = System::new(&thermo, &formula, &b)?; let s_r = r.scalar::<T>()?; let p_ratio = r.scalar::<T>()?; let options = r.options::<T>()?; let mut n = r.list::<T>(false)?; let mut work = r.list::<T>(true)?; r.end()?; let v = core_api::equilibrium_hs::equilibrium_sp(&system, s_r, p_ratio, &options, &mut n, &mut work)?; out.extend([v.t.to_f64(), v.n_total.to_f64(), f64::from(v.iterations)]); out.extend(n.into_iter().map(Float::to_f64)); out.extend(work.into_iter().map(Float::to_f64)); },
        9 => { let n = r.count()?; n.checked_mul(n).ok_or(Fault::BadCall("matrix overflow"))?; let mut a = r.list::<T>(false)?; let mut b = r.list::<T>(true)?; r.end()?; core_api::linalg::solve_dense(n, &mut a, &mut b)?; out.extend(a.into_iter().map(Float::to_f64)); out.extend(b.into_iter().map(Float::to_f64)); },
        10 => { let thermo = r.thermo::<T>()?; let n = r.list::<T>(false)?; let t = r.scalar::<T>()?; r.end()?; out.push(core_api::flame::mixture_u_r(&thermo, &n, t)?.to_f64()); },
        11 => { let thermo = r.thermo::<T>()?; let reactants = r.list::<T>(false)?; let t_reactants = r.scalar::<T>()?; let products = r.list::<T>(true)?; r.end()?; out.push(core_api::flame::flame_temperature_hp(&thermo, &reactants, t_reactants, &products)?.to_f64()); },
        12 => { let thermo = r.thermo::<T>()?; let reactants = r.list::<T>(false)?; let t_reactants = r.scalar::<T>()?; let products = r.list::<T>(true)?; r.end()?; out.push(core_api::flame::flame_temperature_uv(&thermo, &reactants, t_reactants, &products)?.to_f64()); },
        13 => { let reactants = r.list::<T>(false)?; let t_reactants = r.scalar::<T>()?; let products = r.list::<T>(false)?; let t_products = r.scalar::<T>()?; r.end()?; out.push(core_api::flame::explosion_pressure_ratio(&reactants, t_reactants, &products, t_products)?.to_f64()); },
        14 => { let thermo = r.thermo::<T>()?; let reactants = r.list::<T>(false)?; let t_reactants = r.scalar::<T>()?; let products = r.list::<T>(false)?; let heat_loss_r = r.scalar::<T>()?; r.end()?; out.push(core_api::flame::flame_temperature_hp_loss(&thermo, &reactants, t_reactants, &products, heat_loss_r)?.to_f64()); },
        15 => { let thermo = r.thermo::<T>()?; let reactants = r.list::<T>(false)?; let products = r.list::<T>(false)?; let t_flame = r.scalar::<T>()?; r.end()?; out.push(core_api::flame::preheat_temperature_hp(&thermo, &reactants, &products, t_flame)?.to_f64()); },
        16 => { let gamma = r.scalar::<T>()?; let q_rt = r.scalar::<T>()?; r.end()?; out.extend(core_api::flame::cj_detonation(gamma, q_rt)?.map(Float::to_f64)); },
        17 => { let formula = r.list::<T>(false)?; let n = r.list::<T>(false)?; let mut b = r.list::<T>(true)?; r.end()?; core_api::reaction::element_totals(&formula, &n, &mut b)?; out.extend(b.into_iter().map(Float::to_f64)); },
        18 => { let valence = r.list::<T>(false)?; let fuel = r.list::<T>(false)?; let oxidizer = r.list::<T>(true)?; r.end()?; out.push(core_api::reaction::stoichiometric_ratio(&valence, &fuel, &oxidizer)?.to_f64()); },
        19 => { let valence = r.list::<T>(false)?; let fuel = r.list::<T>(false)?; let oxidizer = r.list::<T>(false)?; let ratio = r.scalar::<T>()?; r.end()?; out.push(core_api::reaction::equivalence_ratio(&valence, &fuel, &oxidizer, ratio)?.to_f64()); },
        20 => { let thermo = r.thermo::<T>()?; let nu = r.list::<T>(false)?; let t = r.scalar::<T>()?; r.end()?; out.push(core_api::reaction::reaction_h_r(&thermo, &nu, t)?.to_f64()); },
        21 => { let thermo = r.thermo::<T>()?; let nu = r.list::<T>(false)?; let t = r.scalar::<T>()?; r.end()?; out.push(core_api::reaction::reaction_ln_kp(&thermo, &nu, t)?.to_f64()); },
        22 => { let thermo = r.thermo::<T>()?; let nu = r.list::<T>(false)?; let t = r.scalar::<T>()?; r.end()?; out.push(core_api::reaction::reaction_s_r(&thermo, &nu, t)?.to_f64()); },
        23 => { let thermo = r.thermo::<T>()?; let nu = r.list::<T>(false)?; let t = r.scalar::<T>()?; r.end()?; out.push(core_api::reaction::reaction_cp_r(&thermo, &nu, t)?.to_f64()); },
        24 => { let thermo = r.thermo::<T>()?; let nu = r.list::<T>(false)?; let t = r.scalar::<T>()?; let p_ref = r.scalar::<T>()?; r.end()?; out.push(core_api::reaction::reaction_ln_kc(&thermo, &nu, t, p_ref)?.to_f64()); },
        25 => { let a = r.scalar::<T>()?; let b = r.scalar::<T>()?; let ea_r = r.scalar::<T>()?; let t = r.scalar::<T>()?; r.end()?; out.push(core_api::reaction::arrhenius_rate(a, b, ea_r, t)?.to_f64()); },
        26 => { let kf = r.scalar::<T>()?; let ln_kc = r.scalar::<T>()?; r.end()?; out.push(core_api::reaction::reverse_rate_constant(kf, ln_kc)?.to_f64()); },
        27 => { let kf = r.scalar::<T>()?; let kr = r.scalar::<T>()?; let conc = r.list::<T>(false)?; let nu = r.list::<T>(true)?; r.end()?; out.push(core_api::reaction::rate_of_progress(kf, kr, &conc, &nu)?.to_f64()); },
        28 => { let thermo = r.thermo::<T>()?; let n = r.list::<T>(false)?; let t = r.scalar::<T>()?; r.end()?; out.push(core_api::rocket_frozen::frozen_gamma(&thermo, &n, t)?.to_f64()); },
        29 => { let thermo = r.thermo::<T>()?; let n = r.list::<T>(false)?; let molar_mass = r.list::<T>(false)?; let t = r.scalar::<T>()?; r.end()?; out.push(core_api::rocket_frozen::frozen_sound_speed(&thermo, &n, &molar_mass, t)?.to_f64()); },
        30 => { let thermo = r.thermo::<T>()?; let n = r.list::<T>(false)?; let molar_mass = r.list::<T>(false)?; let t_c = r.scalar::<T>()?; let pc_pe = r.scalar::<T>()?; r.end()?; rocket(core_api::rocket_frozen::rocket_frozen(&thermo, &n, &molar_mass, t_c, pc_pe)?, out); },
        31 => { let gamma = r.scalar::<T>()?; let r_specific = r.scalar::<T>()?; let t_c = r.scalar::<T>()?; r.end()?; out.push(core_api::rocket_gamma::characteristic_velocity(gamma, r_specific, t_c)?.to_f64()); },
        32 => { let gamma = r.scalar::<T>()?; let pe_pc = r.scalar::<T>()?; let ambient = r.scalar::<T>()?; let area_ratio = r.scalar::<T>()?; r.end()?; out.push(core_api::rocket_gamma::thrust_coefficient(gamma, pe_pc, ambient, area_ratio)?.to_f64()); },
        33 => { let gamma = r.scalar::<T>()?; let r_specific = r.scalar::<T>()?; let t_c = r.scalar::<T>()?; let pe_pc = r.scalar::<T>()?; r.end()?; out.push(core_api::rocket_gamma::exhaust_velocity(gamma, r_specific, t_c, pe_pc)?.to_f64()); },
        34 => { let gamma = r.scalar::<T>()?; let mach = r.scalar::<T>()?; r.end()?; out.push(core_api::rocket_gamma::area_ratio_from_mach(gamma, mach)?.to_f64()); },
        35 => { let gamma = r.scalar::<T>()?; let mach = r.scalar::<T>()?; r.end()?; out.push(core_api::rocket_gamma::pressure_ratio_from_mach(gamma, mach)?.to_f64()); },
        36 => { let gamma = r.scalar::<T>()?; let area_ratio = r.scalar::<T>()?; let supersonic = r.flag()?; r.end()?; out.push(core_api::rocket_gamma::mach_from_area_ratio(gamma, area_ratio, supersonic)?.to_f64()); },
        37 => { let gamma = r.scalar::<T>()?; let mach = r.scalar::<T>()?; r.end()?; out.extend(core_api::rocket_gamma::normal_shock(gamma, mach)?.map(Float::to_f64)); },
        38 => { let gamma = r.scalar::<T>()?; let p2_p1 = r.scalar::<T>()?; r.end()?; out.push(core_api::rocket_gamma::mach_from_shock_pressure_ratio(gamma, p2_p1)?.to_f64()); },
        39 => { let thermo = r.thermo::<T>()?; let formula = r.list::<T>(false)?; let b = r.list::<T>(false)?; let system = System::new(&thermo, &formula, &b)?; let molar_mass = r.list::<T>(false)?; let h_r = r.scalar::<T>()?; let pc_ratio = r.scalar::<T>()?; let pc_pe = r.scalar::<T>()?; let options = r.options::<T>()?; let mut n = r.list::<T>(false)?; let mut work = r.list::<T>(true)?; r.end()?; rocket(core_api::rocket_shifting::rocket_shifting(&system, &molar_mass, h_r, pc_ratio, pc_pe, &options, &mut n, &mut work)?, out); out.extend(n.into_iter().map(Float::to_f64)); out.extend(work.into_iter().map(Float::to_f64)); },
        40 => { let k0 = r.scalar::<T>()?; let kinf = r.scalar::<T>()?; let m = r.scalar::<T>()?; r.end()?; out.push(core_api::falloff::falloff_rate_lindemann(k0, kinf, m)?.to_f64()); },
        41 => { let k0 = r.scalar::<T>()?; let kinf = r.scalar::<T>()?; let m = r.scalar::<T>()?; let t = r.scalar::<T>()?; let a = r.scalar::<T>()?; let t3 = r.scalar::<T>()?; let t1 = r.scalar::<T>()?; let t2 = r.scalar::<T>()?; let has_t2 = r.flag()?; r.end()?; out.push(core_api::falloff::falloff_rate_troe(k0, kinf, m, t, [a, t3, t1], has_t2.then_some(t2))?.to_f64()); },
        42 => { let k0 = r.scalar::<T>()?; let kinf = r.scalar::<T>()?; let m = r.scalar::<T>()?; let t = r.scalar::<T>()?; let a = r.scalar::<T>()?; let b = r.scalar::<T>()?; let c = r.scalar::<T>()?; let d = r.scalar::<T>()?; let e = r.scalar::<T>()?; r.end()?; out.push(core_api::falloff::falloff_rate_sri(k0, kinf, m, t, [a, b, c, d, e])?.to_f64()); },
        43 => { let thermo = r.thermo::<T>()?; let formula = r.list::<T>(false)?; let b = r.list::<T>(false)?; let system = System::new(&thermo, &formula, &b)?; let gas = r.count()?; let t = r.scalar::<T>()?; let p_ratio = r.scalar::<T>()?; let options = r.options::<T>()?; let mut n = r.list::<T>(false)?; let mut work = r.list::<T>(true)?; r.end()?; let v = core_api::equilibrium_condensed::equilibrium_condensed_tp(&system, gas, t, p_ratio, &options, &mut n, &mut work)?; equilibrium(v, out); tail(n, work, out); },
        44 => { let thermo = r.thermo::<T>()?; let formula = r.list::<T>(false)?; let b = r.list::<T>(false)?; let system = System::new(&thermo, &formula, &b)?; let t = r.scalar::<T>()?; let p_ratio = r.scalar::<T>()?; let options = r.options::<T>()?; let mut n = r.list::<T>(false)?; let mut work = r.list::<T>(true)?; r.end()?; let v = core_api::equilibrium_derivatives::equilibrium_derivatives(&system, t, p_ratio, &options, &mut n, &mut work)?; equilibrium(v.equilibrium, out); out.extend([v.cp_r, v.cv_r, v.dlnv_dlnt, v.dlnv_dlnp, v.gamma, v.gamma_s].map(Float::to_f64)); tail(n, work, out); },
        45 => { let thermo = r.thermo::<T>()?; let formula = r.list::<T>(false)?; let b = r.list::<T>(false)?; let system = System::new(&thermo, &formula, &b)?; let charges = r.list::<T>(false)?; let electron = r.count()?; let t = r.scalar::<T>()?; let p_ratio = r.scalar::<T>()?; let options = r.options::<T>()?; let mut n = r.list::<T>(false)?; let mut work = r.list::<T>(true)?; r.end()?; let v = core_api::equilibrium_ions::equilibrium_ions_tp(&system, &charges, electron, t, p_ratio, &options, &mut n, &mut work)?; equilibrium(v, out); tail(n, work, out); },
        46 => { let thermo = r.thermo::<T>()?; let formula = r.list::<T>(false)?; let b = r.list::<T>(false)?; let system = System::new(&thermo, &formula, &b)?; let t = r.scalar::<T>()?; let p_ratio = r.scalar::<T>()?; let options = r.options::<T>()?; let mut n = r.list::<T>(false)?; let mut work = r.list::<T>(true)?; r.end()?; let v = core_api::equilibrium_newton::equilibrium_newton_tp(&system, t, p_ratio, &options, &mut n, &mut work)?; equilibrium(v, out); tail(n, work, out); },
        47 => { let thermo = r.thermo::<T>()?; let formula = r.list::<T>(false)?; let b = r.list::<T>(false)?; let system = System::new(&thermo, &formula, &b)?; let h_r = r.scalar::<T>()?; let p_ratio = r.scalar::<T>()?; let t_start = r.scalar::<T>()?; let options = r.options::<T>()?; let mut n = r.list::<T>(false)?; let mut work = r.list::<T>(true)?; r.end()?; let v = core_api::equilibrium_newton::equilibrium_newton_hp(&system, h_r, p_ratio, t_start, &options, &mut n, &mut work)?; equilibrium(v, out); tail(n, work, out); },
        48 => { let thermo = r.thermo::<T>()?; let formula = r.list::<T>(false)?; let b = r.list::<T>(false)?; let system = System::new(&thermo, &formula, &b)?; let s_r = r.scalar::<T>()?; let p_ratio = r.scalar::<T>()?; let t_start = r.scalar::<T>()?; let options = r.options::<T>()?; let mut n = r.list::<T>(false)?; let mut work = r.list::<T>(true)?; r.end()?; let v = core_api::equilibrium_newton::equilibrium_newton_sp(&system, s_r, p_ratio, t_start, &options, &mut n, &mut work)?; equilibrium(v, out); tail(n, work, out); },
        49 => { let thermo = r.thermo::<T>()?; let formula = r.list::<T>(false)?; let b = r.list::<T>(false)?; let system = System::new(&thermo, &formula, &b)?; let t = r.scalar::<T>()?; let p_ratio = r.scalar::<T>()?; let molar_mass = r.list::<T>(false)?; let options = r.options::<T>()?; let mut n = r.list::<T>(false)?; let mut work = r.list::<T>(true)?; r.end()?; let v = core_api::equilibrium_derivatives::equilibrium_sound_speed(&system, t, p_ratio, &molar_mass, &options, &mut n, &mut work)?; out.push(v.to_f64()); tail(n, work, out); },
        50 => { let gamma = r.scalar::<T>()?; let mach = r.scalar::<T>()?; r.end()?; out.extend(core_api::reflected_shock::reflected_shock(gamma, mach)?.map(Float::to_f64)); },
        51 => { let thermo = r.thermo::<T>()?; let formula = r.list::<T>(false)?; let b = r.list::<T>(false)?; let system = System::new(&thermo, &formula, &b)?; let molar_mass = r.list::<T>(false)?; let input = finite_input::<T>(r)?; let mut n_inj = r.list::<T>(false)?; let mut n_comb = r.list::<T>(false)?; let mut n_exit = r.list::<T>(false)?; let mut work = r.list::<T>(true)?; r.end()?; let v = core_api::rocket_finite_area::rocket_finite_area(&system, &molar_mass, input, &mut n_inj, &mut n_comb, &mut n_exit, &mut work)?; finite(v, out); out.extend(n_inj.into_iter().chain(n_comb).chain(n_exit).chain(work).map(Float::to_f64)); },
        52 => { let thermo = r.thermo::<T>()?; let formula = r.list::<T>(false)?; let b = r.list::<T>(false)?; let system = System::new(&thermo, &formula, &b)?; let molar_mass = r.list::<T>(false)?; let input = finite_input::<T>(r)?; let options = r.options::<T>()?; let mut n_inj = r.list::<T>(false)?; let mut n_comb = r.list::<T>(false)?; let mut n_exit = r.list::<T>(false)?; let mut work = r.list::<T>(true)?; r.end()?; let v = core_api::rocket_finite_area::rocket_finite_area_with_options(&system, &molar_mass, input, &options, &mut n_inj, &mut n_comb, &mut n_exit, &mut work)?; finite(v, out); out.extend(n_inj.into_iter().chain(n_comb).chain(n_exit).chain(work).map(Float::to_f64)); },
        _ => return Err(Fault::BadCall("unknown function")),
    }
    Ok(())
}
#[rustfmt::skip]
fn params(function: u32) -> &'static [&'static [&'static str]] {
    match function {
        0 => &[&["elements"], &["species"], &["out"]], 1 | 2 | 10 | 28 => &[&["thermo"], &["thermo_len"], &["n"], &["n_len"], &["t"], &["out"]], 3 => &[&["thermo"], &["thermo_len"], &["n"], &["n_len"], &["t"], &["p_ratio"], &["out"]], 4 => &[&["thermo"], &["thermo_len"], &["n"], &["n_len"], &["h_r"], &["out"]],
        5 => &[&["thermo"], &["thermo_len"], &["n"], &["n_len"], &["s_r"], &["p_ratio"], &["out"]], 6 | 44 | 46 => &[&["system", "thermo", "formula", "b"], &["t"], &["p_ratio"], &["options", "tol", "max_iter"], &["n"], &["n_len"], &["work"], &["work_len"], &["out"]], 7 => &[&["system", "thermo", "formula", "b"], &["h_r"], &["p_ratio"], &["options", "tol", "max_iter"], &["n"], &["n_len"], &["work"], &["work_len"], &["out"]], 8 => &[&["system", "thermo", "formula", "b"], &["s_r"], &["p_ratio"], &["options", "tol", "max_iter"], &["n"], &["n_len"], &["work"], &["work_len"], &["out"]],
        9 => &[&["n"], &["a"], &["a_len"], &["b"], &["b_len"]], 11 | 12 => &[&["thermo"], &["thermo_len"], &["reactants"], &["reactants_len"], &["t_reactants"], &["products"], &["products_len"], &["out"]], 13 => &[&["reactants"], &["reactants_len"], &["t_reactants"], &["products"], &["products_len"], &["t_products"], &["out"]], 14 => &[&["thermo"], &["thermo_len"], &["reactants"], &["reactants_len"], &["t_reactants"], &["products"], &["products_len"], &["heat_loss_r"], &["out"]],
        15 => &[&["thermo"], &["thermo_len"], &["reactants"], &["reactants_len"], &["products"], &["products_len"], &["t_flame"], &["out"]], 16 => &[&["gamma"], &["q_rt"], &["out"]], 17 => &[&["formula"], &["formula_len"], &["n"], &["n_len"], &["b"], &["b_len"]], 18 => &[&["valence"], &["valence_len"], &["fuel"], &["fuel_len"], &["oxidizer"], &["oxidizer_len"], &["out"]],
        19 => &[&["valence"], &["valence_len"], &["fuel"], &["fuel_len"], &["oxidizer"], &["oxidizer_len"], &["ratio"], &["out"]], 20..=23 => &[&["thermo"], &["thermo_len"], &["nu"], &["nu_len"], &["t"], &["out"]], 24 => &[&["thermo"], &["thermo_len"], &["nu"], &["nu_len"], &["t"], &["p_ref"], &["out"]], 25 => &[&["a"], &["b"], &["ea_r"], &["t"], &["out"]],
        26 => &[&["kf"], &["ln_kc"], &["out"]], 27 => &[&["kf"], &["kr"], &["conc"], &["conc_len"], &["nu"], &["nu_len"], &["out"]], 29 => &[&["thermo"], &["thermo_len"], &["n"], &["n_len"], &["molar_mass"], &["molar_mass_len"], &["t"], &["out"]], 30 => &[&["thermo"], &["thermo_len"], &["n"], &["n_len"], &["molar_mass"], &["molar_mass_len"], &["t_c"], &["pc_pe"], &["out"]],
        31 => &[&["gamma"], &["r_specific"], &["t_c"], &["out"]], 32 => &[&["gamma"], &["pe_pc"], &["pa_pc"], &["area_ratio"], &["out"]], 33 => &[&["gamma"], &["r_specific"], &["t_c"], &["pe_pc"], &["out"]], 34 | 35 | 37 | 50 => &[&["gamma"], &["mach"], &["out"]],
        36 => &[&["gamma"], &["area_ratio"], &["supersonic"], &["out"]], 38 => &[&["gamma"], &["p2_p1"], &["out"]], 39 => &[&["system", "thermo", "formula", "b"], &["molar_mass"], &["molar_mass_len"], &["h_r"], &["pc_ratio"], &["pc_pe"], &["options", "tol", "max_iter"], &["n"], &["n_len"], &["work"], &["work_len"], &["out"]],
        40 => &[&["k0"], &["kinf"], &["m"], &["out"]], 41 => &[&["k0"], &["kinf"], &["m"], &["t"], &["a"], &["t3"], &["t1"], &["t2"], &["has_t2"], &["out"]],
        42 => &[&["k0"], &["kinf"], &["m"], &["t"], &["a"], &["b"], &["c"], &["d"], &["e"], &["out"]],
        43 => &[&["system", "thermo", "formula", "b"], &["gas_species"], &["t"], &["p_ratio"], &["options", "tol", "max_iter"], &["n"], &["n_len"], &["work"], &["work_len"], &["out"]],
        45 => &[&["system", "thermo", "formula", "b"], &["charges"], &["charges_len"], &["electron"], &["t"], &["p_ratio"], &["options", "tol", "max_iter"], &["n"], &["n_len"], &["work"], &["work_len"], &["out"]],
        47 => &[&["system", "thermo", "formula", "b"], &["h_r"], &["p_ratio"], &["t_start"], &["options", "tol", "max_iter"], &["n"], &["n_len"], &["work"], &["work_len"], &["out"]],
        48 => &[&["system", "thermo", "formula", "b"], &["s_r"], &["p_ratio"], &["t_start"], &["options", "tol", "max_iter"], &["n"], &["n_len"], &["work"], &["work_len"], &["out"]],
        49 => &[&["system", "thermo", "formula", "b"], &["t"], &["p_ratio"], &["molar_mass"], &["molar_mass_len"], &["options", "tol", "max_iter"], &["n"], &["n_len"], &["work"], &["work_len"], &["out"]],
        51 => &[&["system", "thermo", "formula", "b"], &["molar_mass"], &["molar_mass_len"], &["input", "h_r", "pinj_ratio", "pinj_pe", "ac_at"], &["n_injector"], &["n_injector_len"], &["n_combustor"], &["n_combustor_len"], &["n_exit"], &["n_exit_len"], &["work"], &["work_len"], &["out"]],
        52 => &[&["system", "thermo", "formula", "b"], &["molar_mass"], &["molar_mass_len"], &["input", "h_r", "pinj_ratio", "pinj_pe", "ac_at"], &["options", "tol", "max_iter"], &["n_injector"], &["n_injector_len"], &["n_combustor"], &["n_combustor_len"], &["n_exit"], &["n_exit_len"], &["work"], &["work_len"], &["out"]],
        _ => &[],
    }
}
#[rustfmt::skip]
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|s| { let mut state = s.borrow_mut(); let State {args, out, detail} = &mut *state;
        *detail = match call::<T>(function, args, out) {
            Ok(()) => RmCombustionErrorDetail::default(),
            Err(Fault::Core(e)) => capi::fault_of(&e, params(function)).detail(),
            Err(Fault::BadCall(reason)) => { let mut d = RmCombustionErrorDetail {code: RM_COMBUSTION_WASM_BAD_CALL, ..RmCombustionErrorDetail::default()};
                for (v,b) in d.reason.iter_mut().zip(reason.bytes()) { *v = core::ffi::c_char::from_ne_bytes([b]); } d }
        }; detail.code
    })
}
#[rustfmt::skip]
fn integer(value: usize) -> f64 { let bits = u64::try_from(value).unwrap_or(u64::MAX); if bits > 9_007_199_254_740_991 { f64::from_bits(bits) } else { value.to_string().parse().unwrap_or(0.0) } }
#[rustfmt::skip]
fn address<T>(p: *const T) -> u32 { u32::try_from(p as usize).unwrap_or(0) }
/// Allocates zeroed argument slots; returns zero and status 100 above the limit.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_combustion_wasm_args(count: u32) -> u32 {
    STATE.with(|s| { let mut s = s.borrow_mut(); s.args.clear(); s.out.clear(); s.detail = RmCombustionErrorDetail::default();
        if usize::try_from(count).map_or(true, |n| n > LIMIT) { s.detail.code = 100; return 0; }
        s.args.resize(usize::try_from(count).unwrap_or(0), 0.0); address(s.args.as_ptr()) })
}
#[rustfmt::skip]
macro_rules! export { ($doc:literal, $name:ident, ($($p:ident: $ty:ty),*), $out:ty, $body:expr) => {
    #[doc = $doc]
    #[unsafe(no_mangle)]
    pub extern "C" fn $name($($p: $ty),*) -> $out { $body }
}; }
export!("Runs with f64 core arguments.", rm_combustion_wasm_call, (function: u32), i32, run::<f64>(function));
export!("Runs an uncertain call in f64: one measured number for each input.", rm_combustion_wasm_call_u, (function: u32), i32, uncertain::run::<f64>(function));
export!("Runs an uncertain call in f32.", rm_combustion_wasm_call_u_f32, (function: u32), i32, uncertain::run::<f32>(function));
export!(
    "Returns the address of the text lines of the last uncertain call.",
    rm_combustion_wasm_text_ptr,
    (),
    u32,
    uncertain::text_ptr()
);
export!("Rounds floating arguments to f32 and runs the f32 core.", rm_combustion_wasm_call_f32, (function: u32), i32, run::<f32>(function));
#[rustfmt::skip]
export!("Returns the result address.", rm_combustion_wasm_result_ptr, (), u32, STATE.with(|s| address(s.borrow().out.as_ptr())));
#[rustfmt::skip]
export!("Returns the result slot count.", rm_combustion_wasm_result_len, (), u32, STATE.with(|s| u32::try_from(s.borrow().out.len()).unwrap_or(0)));
#[rustfmt::skip]
export!("Returns the C diagnostic record address.", rm_combustion_wasm_error_ptr, (), u32, STATE.with(|s| address(core::ptr::from_ref(&s.borrow().detail))));
#[rustfmt::skip]
export!("Returns the function count.", rm_combustion_wasm_function_count, (), u32, 53);
export!("Returns a static name, or zero for an unknown number.", rm_combustion_wasm_function_name, (function: u32), u32, usize::try_from(function).ok().and_then(|n| FUNCTION_NAMES.get(n)).map_or(0, |n| address(n.as_ptr())));
export!("Returns a static C status name.", rm_combustion_wasm_status_name, (status: i32), u32, if status == 100 { address(c"bad_call".as_ptr()) } else if status & 255 == 9 { address(c"bad_std_dev".as_ptr()) } else if status & 255 == 10 { address(c"bad_correlation".as_ptr()) } else if status & 255 == 11 { address(c"unavailable".as_ptr()) } else { address(capi::rm_combustion_error_kind_name(status)) });
#[rustfmt::skip]
export!("Returns the core version string.", rm_combustion_wasm_version, (), u32, address(capi::rm_combustion_version()));
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    fn record(species: usize, c: [f64; 7], formula: &[f64], b: &[f64]) -> Vec<f64> {
        let mut v = vec![f64::from(u32::try_from(species).unwrap())];
        for _ in 0..species { v.extend([200.0, 1000.0, 6000.0]); v.extend(c); v.extend(c); }
        v.push(f64::from(u32::try_from(formula.len()).unwrap())); v.extend(formula); v.push(f64::from(u32::try_from(b.len()).unwrap())); v.extend(b); v
    }
    fn bits(v: &[f64]) -> Vec<u64> { v.iter().map(|x| x.to_bits()).collect() }
    fn run_f64(function: u32, args: &[f64]) -> Result<Vec<f64>, Fault> { let mut out = Vec::new(); call::<f64>(function, args, &mut out)?; Ok(out) }
    #[test]
    fn given_new_functions_when_called_then_bits_equal_core() {
        let c = [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0];
        let opt = Options::<f64>::default(); let o = [opt.tol, f64::from(opt.max_iter)];
        let eq = |v: core_api::Equilibrium<f64>| vec![v.t, v.n_total, f64::from(v.iterations)];
        // 43 condensed, 49 sound speed: two gas species, one element.
        let sp = [Nasa7::new(200.0, 1000.0, 6000.0, c, c).unwrap(); 2];
        let sys = System::new(&sp, &[1.0, 1.0], &[1.0]).unwrap();
        let mut a = record(2, c, &[1.0, 1.0], &[1.0]); a.extend([2.0, 1200.0, 1.0]); a.extend(o); a.extend([2.0, 0.0, 0.0]);
        let (mut n, mut w) = ([0.0; 2], vec![0.0; core_api::equilibrium_condensed::equilibrium_condensed_work_len(1, 2)]);
        let mut args = a.clone(); args.extend(vec![0.0; w.len()]);
        let mut expected = eq(core_api::equilibrium_condensed::equilibrium_condensed_tp(&sys, 2, 1200.0, 1.0, &opt, &mut n, &mut w).unwrap()); expected.extend(n); expected.extend(w);
        assert_eq!(bits(&run_f64(43, &args).unwrap()), bits(&expected));
        let mut a = record(2, c, &[1.0, 1.0], &[1.0]); a.extend([1500.0, 1.0, 2.0, 0.02, 0.02]); a.extend(o); a.extend([2.0, 0.0, 0.0]);
        let (mut n, mut w) = ([0.0; 2], vec![0.0; core_api::equilibrium_derivatives::equilibrium_derivatives_work_len(1, 2)]);
        a.extend(vec![0.0; w.len()]);
        let mut expected = vec![core_api::equilibrium_derivatives::equilibrium_sound_speed(&sys, 1500.0, 1.0, &[0.02, 0.02], &opt, &mut n, &mut w).unwrap()]; expected.extend(n); expected.extend(w);
        assert_eq!(bits(&run_f64(49, &a).unwrap()), bits(&expected));
        // 45 ions: neutral, cation and electron.
        let c2 = [2.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let sp = [Nasa7::new(200.0, 1000.0, 6000.0, c2, c2).unwrap(); 3];
        let sys = System::new(&sp, &[1.0, 1.0, 0.0], &[1.0]).unwrap();
        let mut a = record(3, c2, &[1.0, 1.0, 0.0], &[1.0]); a.extend([3.0, 0.0, 1.0, -1.0, 2.0, 1500.0, 1.0]); a.extend(o); a.extend([3.0, 0.0, 0.0, 0.0]);
        let (mut n, mut w) = ([0.0; 3], vec![0.0; core_api::equilibrium_ions::equilibrium_ions_work_len(1, 3)]);
        a.extend(vec![0.0; w.len()]);
        let mut expected = eq(core_api::equilibrium_ions::equilibrium_ions_tp(&sys, &[0.0, 1.0, -1.0], 2, 1500.0, 1.0, &opt, &mut n, &mut w).unwrap()); expected.extend(n); expected.extend(w);
        assert_eq!(bits(&run_f64(45, &a).unwrap()), bits(&expected));
        // 51 and 52 finite-area rocket: one species.
        let sp = [Nasa7::new(200.0, 1000.0, 6000.0, [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]).unwrap()];
        let sys = System::new(&sp, &[1.0], &[1.0]).unwrap();
        let input = core_api::rocket_finite_area::FiniteAreaInput { h_r: 10500.0, pinj_ratio: 10.0, pinj_pe: 10.0, ac_at: 2.0 };
        let base = record(1, [3.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], &[1.0], &[1.0]);
        let (mut x, mut y, mut z, mut w) = ([0.0], [0.0], [0.0], vec![0.0; 8]);
        let v = core_api::rocket_finite_area::rocket_finite_area(&sys, &[0.028], input, &mut x, &mut y, &mut z, &mut w).unwrap();
        let mut expected = Vec::new(); finite(v, &mut expected); expected.extend([x[0], y[0], z[0]]); expected.extend(w.iter().copied());
        let mut a = base.clone(); a.extend([1.0, 0.028, 10500.0, 10.0, 10.0, 2.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0]); a.extend(vec![0.0; 8]);
        assert_eq!(bits(&run_f64(51, &a).unwrap()), bits(&expected));
        let (mut x, mut y, mut z, mut w) = ([0.0], [0.0], [0.0], vec![0.0; 8]);
        let v = core_api::rocket_finite_area::rocket_finite_area_with_options(&sys, &[0.028], input, &opt, &mut x, &mut y, &mut z, &mut w).unwrap();
        let mut expected = Vec::new(); finite(v, &mut expected); expected.extend([x[0], y[0], z[0]]); expected.extend(w.iter().copied());
        let mut a = base; a.extend([1.0, 0.028, 10500.0, 10.0, 10.0, 2.0]); a.extend(o); a.extend([1.0, 0.0, 1.0, 0.0, 1.0, 0.0]); a.extend(vec![0.0; 8]);
        assert_eq!(bits(&run_f64(52, &a).unwrap()), bits(&expected));
    }
    #[test]
    fn given_invalid_input_when_new_function_called_then_core_error() {
        assert!(matches!(run_f64(50, &[1.0, 2.0]), Err(Fault::Core(Error::InvalidInput { name: "gamma", .. }))));
        assert!(matches!(run_f64(50, &[1.4]), Err(Fault::BadCall(_))));
        assert!(matches!(run_f64(46, &[]), Err(Fault::BadCall(_))));
    }
    #[test]
    fn given_bad_calls_when_run_then_empty_results() {
        assert_eq!(usize::try_from(rm_combustion_wasm_function_count()), Ok(FUNCTION_NAMES.len()));
        for function in [0, 53, u32::MAX] {
            STATE.with(|s| s.borrow_mut().out.push(1.0));
            assert_eq!(run::<f64>(function), 100);
            STATE.with(|s| assert_eq!(s.borrow().out.len(), 0));
        }
    }
    #[test]
    fn given_c_exports_when_counted_then_names_match() {
        let source = include_str!("../../capi/src/lib.rs");
        let names: Vec<_> = source.lines().filter(|s| s.starts_with("export!(")).map(|s| s.split_once("\", ").map_or("", |(_, rest)| rest).split(", ").next().unwrap_or("").trim_start_matches("rm_combustion_")).filter(|name| FUNCTION_NAMES.iter().any(|n| n.to_bytes() == name.as_bytes())).collect();
        assert_eq!(names.len(), FUNCTION_NAMES.len());
        for actual in FUNCTION_NAMES { assert!(names.iter().any(|name| name.as_bytes() == actual.to_bytes()), "{actual:?}"); }
    }
    fn verify<T: Float>(function: u32, args: &[f64], expected: &[f64]) {
        STATE.with(|s| s.borrow_mut().args = args.to_vec());
        let status = if size_of::<T>() == size_of::<f64>() { rm_combustion_wasm_call(function) } else { rm_combustion_wasm_call_f32(function) };
        assert_eq!(status, 0, "function {function}");
        STATE.with(|s| assert_eq!(s.borrow().out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), "function {function}"));
    }
    fn valid<T: Float>() -> Result<(), Fault> {
        use core_api::{flame::*, reaction::*, rocket_gamma::*};
        let f = T::from_f64; let coefficients = [f(3.5), T::ZERO, T::ZERO, T::ZERO, T::ZERO, T::ZERO, f(10.0)];
        let sp = [Nasa7::new(f(200.0), f(1000.0), f(6000.0), coefficients, coefficients)?];
        let mut record = vec![1.0, 200.0, 1000.0, 6000.0]; for _ in 0..2 { record.extend(coefficients.map(Float::to_f64)); }
        let n = [T::ONE]; let mass = [f(0.02)]; let formula = [f(2.0)]; let totals = [f(2.0)];
        let system = System::new(&sp, &formula, &totals)?; let options = Options::default();
        let mut sys = record.clone(); sys.extend([1.0, 2.0, 1.0, 2.0]);
        macro_rules! check { ($id:expr, $prefix:expr, $args:expr, $value:expr) => {{ let mut args = $prefix.to_vec(); args.extend($args); verify::<T>($id, &args, &[$value?.to_f64()]); }}; }
        verify::<T>(0, &[1.0, 1.0], &[f64::from(u32::try_from(core_api::equilibrium_work_len(1,1)).map_err(|_| Fault::BadCall("test count"))?)]);
        check!(1, record, [1.0, 1.0, 1500.0], core_api::mixture_cp_r(&sp,&n,f(1500.0)));
        check!(2, record, [1.0, 1.0, 1500.0], core_api::mixture_h_r(&sp,&n,f(1500.0)));
        check!(3, record, [1.0, 1.0, 1500.0, 1.0], core_api::mixture_s_r(&sp,&n,f(1500.0),T::ONE));
        let h = core_api::mixture_h_r(&sp,&n,f(1500.0))?; let entropy = core_api::mixture_s_r(&sp,&n,f(1500.0),T::ONE)?;
        check!(4, record, [1.0,1.0,h.to_f64()], core_api::temperature_from_enthalpy(&sp,&n,h));
        check!(5, record, [1.0,1.0,entropy.to_f64(),1.0], core_api::temperature_from_entropy(&sp,&n,entropy,T::ONE));
        for id in 6..=8 { let target = match id { 6 => f(1500.0), 7 => h, _ => entropy }; let mut moles = n; let mut work = [T::ZERO;8];
            let value = match id { 6 => core_api::equilibrium_tp(&system,target,T::ONE,&options,&mut moles,&mut work)?, 7 => core_api::equilibrium_hp(&system,target,T::ONE,&options,&mut moles,&mut work)?, _ => core_api::equilibrium_sp(&system,target,T::ONE,&options,&mut moles,&mut work)? };
            let mut args = sys.clone(); args.extend([target.to_f64(),1.0,options.tol.to_f64(),200.0,1.0,1.0]); args.extend([0.0;8]);
            let mut expected = vec![value.t.to_f64(),value.n_total.to_f64(),f64::from(value.iterations)]; expected.extend(moles.map(Float::to_f64)); expected.extend(work.map(Float::to_f64)); verify::<T>(id,&args,&expected);
        }
        let mut matrix = [f(2.0)]; let mut rhs = [f(4.0)]; core_api::solve_dense(1,&mut matrix,&mut rhs)?; verify::<T>(9,&[1.0,1.0,2.0,4.0],&[matrix.first().ok_or(Fault::BadCall("matrix"))?.to_f64(),rhs.first().ok_or(Fault::BadCall("rhs"))?.to_f64()]);
        check!(10,record,[1.0,1.0,1500.0],mixture_u_r(&sp,&n,f(1500.0)));
        check!(11,record,[1.0,1.0,1500.0,1.0],flame_temperature_hp(&sp,&n,f(1500.0),&n));
        check!(12,record,[1.0,1.0,1500.0,1.0],flame_temperature_uv(&sp,&n,f(1500.0),&n));
        check!(13,[],[1.0,1.0,1500.0,1.0,1.0,1800.0],explosion_pressure_ratio(&n,f(1500.0),&n,f(1800.0)));
        check!(14,record,[1.0,1.0,1500.0,1.0,1.0,20.0],flame_temperature_hp_loss(&sp,&n,f(1500.0),&n,f(20.0)));
        check!(15,record,[1.0,1.0,1.0,1.0,1500.0],preheat_temperature_hp(&sp,&n,&n,f(1500.0)));
        verify::<T>(16,&[1.4,2.0],&cj_detonation(f(1.4),f(2.0))?.map(Float::to_f64));
        let mut b = [T::ZERO]; element_totals(&formula,&n,&mut b)?; verify::<T>(17,&[1.0,2.0,1.0,1.0,0.0],&b.map(Float::to_f64));
        let valence = [T::ONE,f(-1.0)]; let fuel = [T::ONE,T::ZERO]; let oxidizer = [T::ZERO,T::ONE];
        check!(18,[],[2.0,1.0,-1.0,2.0,1.0,0.0,0.0,1.0],stoichiometric_ratio(&valence,&fuel,&oxidizer));
        check!(19,[],[2.0,1.0,-1.0,2.0,1.0,0.0,2.0,0.0,1.0,0.8],equivalence_ratio(&valence,&fuel,&oxidizer,f(0.8)));
        check!(20,record,[1.0,1.0,1500.0],reaction_h_r(&sp,&n,f(1500.0)));
        check!(21,record,[1.0,1.0,1500.0],reaction_ln_kp(&sp,&n,f(1500.0)));
        check!(22,record,[1.0,1.0,1500.0],reaction_s_r(&sp,&n,f(1500.0)));
        check!(23,record,[1.0,1.0,1500.0],reaction_cp_r(&sp,&n,f(1500.0)));
        check!(24,record,[1.0,1.0,1500.0,100_000.0],reaction_ln_kc(&sp,&n,f(1500.0),f(100_000.0)));
        check!(25,[],[2.0,0.4,1000.0,1500.0],arrhenius_rate(f(2.0),f(0.4),f(1000.0),f(1500.0)));
        check!(26,[],[2.0,0.4],reverse_rate_constant(f(2.0),f(0.4)));
        check!(27,[],[2.0,0.4,1.0,0.2,-1.0],rate_of_progress(f(2.0),f(0.4),&[f(0.2)],&[f(-1.0)]));
        check!(28,record,[1.0,1.0,1500.0],core_api::frozen_gamma(&sp,&n,f(1500.0)));
        check!(29,record,[1.0,1.0,1.0,0.02,1500.0],core_api::frozen_sound_speed(&sp,&n,&mass,f(1500.0)));
        let frozen = core_api::rocket_frozen(&sp,&n,&mass,f(3000.0),f(10.0))?; let expected = [frozen.t_chamber,frozen.t_throat,frozen.pt_pc,frozen.t_exit,frozen.velocity_exit,frozen.area_ratio,frozen.cstar,frozen.cf,frozen.isp_vacuum].map(Float::to_f64); let mut args = record.clone(); args.extend([1.0,1.0,1.0,0.02,3000.0,10.0]); verify::<T>(30,&args,&expected);
        check!(31,[],[1.4,300.0,3000.0],characteristic_velocity(f(1.4),f(300.0),f(3000.0)));
        check!(32,[],[1.4,0.1,0.0,2.0],thrust_coefficient(f(1.4),f(0.1),T::ZERO,f(2.0)));
        check!(33,[],[1.4,300.0,3000.0,0.1],exhaust_velocity(f(1.4),f(300.0),f(3000.0),f(0.1)));
        check!(34,[],[1.4,2.0],area_ratio_from_mach(f(1.4),f(2.0)));
        check!(35,[],[1.4,2.0],pressure_ratio_from_mach(f(1.4),f(2.0)));
        check!(36,[],[1.4,2.0,1.0],mach_from_area_ratio(f(1.4),f(2.0),true));
        verify::<T>(37,&[1.4,2.0],&normal_shock(f(1.4),f(2.0))?.map(Float::to_f64));
        check!(38,[],[1.4,2.0],mach_from_shock_pressure_ratio(f(1.4),f(2.0)));
        check!(40,[],[1.0,1.0,1.0],core_api::falloff::falloff_rate_lindemann(T::ONE,T::ONE,T::ONE));
        check!(41,[],[1.5e3,2.0e6,40.0,1000.0,0.6,100.0,2000.0,5000.0,1.0],core_api::falloff::falloff_rate_troe(f(1.5e3),f(2.0e6),f(40.0),f(1000.0),[f(0.6),f(100.0),f(2000.0)],Some(f(5000.0))));
        check!(41,[],[1.5e3,2.0e6,40.0,1000.0,0.6,100.0,2000.0,0.0,0.0],core_api::falloff::falloff_rate_troe(f(1.5e3),f(2.0e6),f(40.0),f(1000.0),[f(0.6),f(100.0),f(2000.0)],None));
        check!(42,[],[1.5e3,2.0e6,40.0,1000.0,0.54,201.0,1024.0,1.0,0.0],core_api::falloff::falloff_rate_sri(f(1.5e3),f(2.0e6),f(40.0),f(1000.0),[f(0.54),f(201.0),f(1024.0),T::ONE,T::ZERO]));
        let mut moles = n; let mut work = [T::ZERO;8]; let h = core_api::mixture_h_r(&sp,&n,f(3000.0))?;
        let value = core_api::rocket_shifting(&system,&mass,h,T::ONE,f(10.0),&options,&mut moles,&mut work)?;
        let mut expected = [value.t_chamber,value.t_throat,value.pt_pc,value.t_exit,value.velocity_exit,value.area_ratio,value.cstar,value.cf,value.isp_vacuum].map(Float::to_f64).to_vec(); expected.extend(moles.map(Float::to_f64)); expected.extend(work.map(Float::to_f64));
        let mut args = sys; args.extend([1.0,0.02,h.to_f64(),1.0,10.0,options.tol.to_f64(),200.0,1.0,1.0]); args.extend([0.0;8]); verify::<T>(39,&args,&expected);
        Ok(())
    }
    #[test]
    fn given_valid_calls_when_f64_then_core_bits() -> Result<(), Fault> { valid::<f64>() }
    #[test]
    fn given_valid_calls_when_f32_then_core_bits() -> Result<(), Fault> { valid::<f32>() }

    #[test]
    fn given_module_errors_when_run_then_c_code_and_field() {
        let mut sp = vec![1.0,200.0,1000.0,6000.0]; for _ in 0..2 { sp.extend([3.5,0.0,0.0,0.0,0.0,0.0,10.0]); }
        let mut sys = sp.clone(); sys.extend([1.0,2.0,1.0,2.0]);
        let mut eq = sys.clone(); eq.extend([-1.0,1.0,1e-8,200.0,1.0,1.0]); eq.extend([0.0;8]);
        let mut hp = eq.clone(); if let Some(target) = hp.get_mut(sys.len()) { *target = f64::NAN; }
        let mut shifting = sys; shifting.extend([1.0,-0.02,10000.0,1.0,10.0,1e-8,200.0,1.0,1.0]); shifting.extend([0.0;8]);
        let mut mixture = sp.clone(); mixture.extend([1.0,1.0,-1.0]);
        let mut flame = sp; flame.extend([1.0,1.0,-1.0,1.0]);
        for (id,args,code,field) in [(1,mixture.clone(),1281,"t"),(6,eq.clone(),513,"t"),(7,hp,513,"h_r"),(9,vec![1.0,1.0,0.0,1.0],5,""),(11,flame,1281,"t_reactants"),(25,vec![1.0,0.0,1.0,-1.0],1025,"t"),(28,mixture,1281,"t"),(31,vec![1.0,300.0,3000.0],257,"gamma"),(39,shifting,513,"molar_mass")] {
            for precision in [false,true] { STATE.with(|s| s.borrow_mut().args = args.clone()); let status = if precision { rm_combustion_wasm_call_f32(id) } else { rm_combustion_wasm_call(id) }; assert_eq!(status,code,"function {id}");
                STATE.with(|s| { let s = s.borrow(); assert_eq!(s.detail.code,code); assert_eq!(s.detail.field.iter().take_while(|v| **v != 0).map(|v| v.to_ne_bytes()[0]).collect::<Vec<_>>(),field.as_bytes()); assert_eq!(s.out.len(),0); }); }
        }
    }
    #[test]
    fn given_malformed_records_when_called_then_bad_call() {
        for (id,args) in [(0,vec![1.0]),(0,vec![1.0,1.0,1.0]),(1,vec![1.0]),(9,vec![1.0,0.5]),(36,vec![1.4,2.0,2.0]),(40,vec![])] {
            let mut out = vec![1.0]; assert!(matches!(call::<f64>(id,&args,&mut out),Err(Fault::BadCall(_)))); assert_eq!(out.len(),0);
        }
        assert_eq!(rm_combustion_wasm_args(16_777_217),0); STATE.with(|s| { assert_eq!(s.borrow().detail.code,100); assert_eq!(s.borrow().out.len(),0); });
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn given_wide_integers_when_both_precisions_then_bits_preserved() { let species = usize::try_from(1_u64 << 54).unwrap(); let args = [0.0, f64::from_bits(1_u64 << 54)]; let expected = [f64::from_bits(u64::try_from(core_api::equilibrium_work_len(0,species)).unwrap())]; verify::<f64>(0,&args,&expected); verify::<f32>(0,&args,&expected); }

}
