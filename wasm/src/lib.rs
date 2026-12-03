//! Numbered WebAssembly ABI for combustion thermochemistry.
use core::ffi::CStr;
use std::cell::RefCell;
use ricemath_combustion::{self as core_api, Error, Float, Nasa7, Options, System};
use ricemath_combustion_capi::{self as capi, RmCombustionErrorDetail};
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
impl From<Error> for Fault { fn from(e: Error) -> Self { Self::Core(e) } }
/// Stable function numbers, in C export declaration order.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 40] = [
    c"equilibrium_work_len",
    c"mixture_cp_r",
    c"mixture_h_r",
    c"mixture_s_r",
    c"temperature_from_enthalpy",
    c"temperature_from_entropy",
    c"equilibrium_tp",
    c"equilibrium_hp",
    c"equilibrium_sp",
    c"solve_dense",
    c"mixture_u_r",
    c"flame_temperature_hp",
    c"flame_temperature_uv",
    c"explosion_pressure_ratio",
    c"flame_temperature_hp_loss",
    c"preheat_temperature_hp",
    c"cj_detonation",
    c"element_totals",
    c"stoichiometric_ratio",
    c"equivalence_ratio",
    c"reaction_h_r",
    c"reaction_ln_kp",
    c"reaction_s_r",
    c"reaction_cp_r",
    c"reaction_ln_kc",
    c"arrhenius_rate",
    c"reverse_rate_constant",
    c"rate_of_progress",
    c"frozen_gamma",
    c"frozen_sound_speed",
    c"rocket_frozen",
    c"characteristic_velocity",
    c"thrust_coefficient",
    c"exhaust_velocity",
    c"area_ratio_from_mach",
    c"pressure_ratio_from_mach",
    c"mach_from_area_ratio",
    c"normal_shock",
    c"mach_from_shock_pressure_ratio",
    c"rocket_shifting",
];
#[derive(Default)]
struct State { args: Vec<f64>, out: Vec<f64>, detail: RmCombustionErrorDetail }
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }
struct Reader<'a>(&'a [f64]);
#[rustfmt::skip]
impl Reader<'_> {
    fn raw(&mut self) -> Result<f64, Fault> { let (v, rest) = self.0.split_first().ok_or(Fault::BadCall("missing argument"))?; self.0 = rest; Ok(*v) }
    fn scalar<T: Float>(&mut self) -> Result<T, Fault> { Ok(T::from_f64(self.raw()?)) }
    fn count(&mut self) -> Result<usize, Fault> { let v = self.raw()?; if !(0.0..=16_777_216.0).contains(&v) { return Err(Fault::BadCall("invalid count")); } v.to_string().parse().map_err(|_| Fault::BadCall("noninteger count")) }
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
fn dispatch<T: Float>(function: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        0 => { let elements = r.count()?; let species = r.count()?; r.end()?; let v = core_api::equilibrium_tp::equilibrium_work_len(elements, species); out.push(f64::from(u32::try_from(v).map_err(|_| Fault::BadCall("workspace overflow"))?)); },
        1 => { let thermo = r.thermo::<T>()?; let n = r.list::<T>(false)?; let t = r.scalar::<T>()?; r.end()?; out.push(core_api::mixture::mixture_cp_r(&thermo, &n, t)?.to_f64()); },
        2 => { let thermo = r.thermo::<T>()?; let n = r.list::<T>(false)?; let t = r.scalar::<T>()?; r.end()?; out.push(core_api::mixture::mixture_h_r(&thermo, &n, t)?.to_f64()); },
        3 => { let thermo = r.thermo::<T>()?; let n = r.list::<T>(false)?; let t = r.scalar::<T>()?; let p_ratio = r.scalar::<T>()?; r.end()?; out.push(core_api::mixture::mixture_s_r(&thermo, &n, t, p_ratio)?.to_f64()); },
        4 => { let thermo = r.thermo::<T>()?; let n = r.list::<T>(false)?; let h_r = r.scalar::<T>()?; r.end()?; out.push(core_api::mixture::temperature_from_enthalpy(&thermo, &n, h_r)?.to_f64()); },
        5 => { let thermo = r.thermo::<T>()?; let n = r.list::<T>(false)?; let s_r = r.scalar::<T>()?; let p_ratio = r.scalar::<T>()?; r.end()?; out.push(core_api::mixture::temperature_from_entropy(&thermo, &n, s_r, p_ratio)?.to_f64()); },
        6 => { let thermo = r.thermo::<T>()?; let formula = r.list::<T>(false)?; let b = r.list::<T>(false)?; let system = System::new(&thermo, &formula, &b)?; let t = r.scalar::<T>()?; let p_ratio = r.scalar::<T>()?; let options = r.options::<T>()?; let mut n = r.list::<T>(false)?; let mut work = r.list::<T>(true)?; r.end()?; let v = core_api::equilibrium_tp::equilibrium_tp(&system, t, p_ratio, &options, &mut n, &mut work)?; out.extend([v.t.to_f64(), v.n_total.to_f64(), f64::from(v.iterations)]); out.extend(n.into_iter().map(Float::to_f64)); out.extend(work.into_iter().map(Float::to_f64)); },
        7 => { let thermo = r.thermo::<T>()?; let formula = r.list::<T>(false)?; let b = r.list::<T>(false)?; let system = System::new(&thermo, &formula, &b)?; let h_r = r.scalar::<T>()?; let p_ratio = r.scalar::<T>()?; let options = r.options::<T>()?; let mut n = r.list::<T>(false)?; let mut work = r.list::<T>(true)?; r.end()?; let v = core_api::equilibrium_hs::equilibrium_hp(&system, h_r, p_ratio, &options, &mut n, &mut work)?; out.extend([v.t.to_f64(), v.n_total.to_f64(), f64::from(v.iterations)]); out.extend(n.into_iter().map(Float::to_f64)); out.extend(work.into_iter().map(Float::to_f64)); },
        8 => { let thermo = r.thermo::<T>()?; let formula = r.list::<T>(false)?; let b = r.list::<T>(false)?; let system = System::new(&thermo, &formula, &b)?; let s_r = r.scalar::<T>()?; let p_ratio = r.scalar::<T>()?; let options = r.options::<T>()?; let mut n = r.list::<T>(false)?; let mut work = r.list::<T>(true)?; r.end()?; let v = core_api::equilibrium_hs::equilibrium_sp(&system, s_r, p_ratio, &options, &mut n, &mut work)?; out.extend([v.t.to_f64(), v.n_total.to_f64(), f64::from(v.iterations)]); out.extend(n.into_iter().map(Float::to_f64)); out.extend(work.into_iter().map(Float::to_f64)); },
        9 => { let n = r.count()?; let mut a = r.list::<T>(false)?; let mut b = r.list::<T>(true)?; r.end()?; core_api::linalg::solve_dense(n, &mut a, &mut b)?; out.extend(a.into_iter().map(Float::to_f64)); out.extend(b.into_iter().map(Float::to_f64)); },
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
        32 => { let gamma = r.scalar::<T>()?; let pe_pc = r.scalar::<T>()?; let pa_pc = r.scalar::<T>()?; let area_ratio = r.scalar::<T>()?; r.end()?; out.push(core_api::rocket_gamma::thrust_coefficient(gamma, pe_pc, pa_pc, area_ratio)?.to_f64()); },
        33 => { let gamma = r.scalar::<T>()?; let r_specific = r.scalar::<T>()?; let t_c = r.scalar::<T>()?; let pe_pc = r.scalar::<T>()?; r.end()?; out.push(core_api::rocket_gamma::exhaust_velocity(gamma, r_specific, t_c, pe_pc)?.to_f64()); },
        34 => { let gamma = r.scalar::<T>()?; let mach = r.scalar::<T>()?; r.end()?; out.push(core_api::rocket_gamma::area_ratio_from_mach(gamma, mach)?.to_f64()); },
        35 => { let gamma = r.scalar::<T>()?; let mach = r.scalar::<T>()?; r.end()?; out.push(core_api::rocket_gamma::pressure_ratio_from_mach(gamma, mach)?.to_f64()); },
        36 => { let gamma = r.scalar::<T>()?; let area_ratio = r.scalar::<T>()?; let supersonic = r.flag()?; r.end()?; out.push(core_api::rocket_gamma::mach_from_area_ratio(gamma, area_ratio, supersonic)?.to_f64()); },
        37 => { let gamma = r.scalar::<T>()?; let mach = r.scalar::<T>()?; r.end()?; out.extend(core_api::rocket_gamma::normal_shock(gamma, mach)?.map(Float::to_f64)); },
        38 => { let gamma = r.scalar::<T>()?; let p2_p1 = r.scalar::<T>()?; r.end()?; out.push(core_api::rocket_gamma::mach_from_shock_pressure_ratio(gamma, p2_p1)?.to_f64()); },
        39 => { let thermo = r.thermo::<T>()?; let formula = r.list::<T>(false)?; let b = r.list::<T>(false)?; let system = System::new(&thermo, &formula, &b)?; let molar_mass = r.list::<T>(false)?; let h_r = r.scalar::<T>()?; let pc_ratio = r.scalar::<T>()?; let pc_pe = r.scalar::<T>()?; let options = r.options::<T>()?; let mut n = r.list::<T>(false)?; let mut work = r.list::<T>(true)?; r.end()?; rocket(core_api::rocket_shifting::rocket_shifting(&system, &molar_mass, h_r, pc_ratio, pc_pe, &options, &mut n, &mut work)?, out); out.extend(n.into_iter().map(Float::to_f64)); out.extend(work.into_iter().map(Float::to_f64)); },
        _ => return Err(Fault::BadCall("unknown function")),
    }
    Ok(())
}
#[rustfmt::skip]
fn params(function: u32) -> &'static [&'static [&'static str]] {
    match function {
        0 => &[&["elements"], &["species"], &["out"]],
        1 => &[&["thermo"], &["thermo_len"], &["n"], &["n_len"], &["t"], &["out"]],
        2 => &[&["thermo"], &["thermo_len"], &["n"], &["n_len"], &["t"], &["out"]],
        3 => &[&["thermo"], &["thermo_len"], &["n"], &["n_len"], &["t"], &["p_ratio"], &["out"]],
        4 => &[&["thermo"], &["thermo_len"], &["n"], &["n_len"], &["h_r"], &["out"]],
        5 => &[&["thermo"], &["thermo_len"], &["n"], &["n_len"], &["s_r"], &["p_ratio"], &["out"]],
        6 => &[&["system", "thermo", "formula", "b"], &["t"], &["p_ratio"], &["options", "tol", "max_iter"], &["n"], &["n_len"], &["work"], &["work_len"], &["out"]],
        7 => &[&["system", "thermo", "formula", "b"], &["h_r"], &["p_ratio"], &["options", "tol", "max_iter"], &["n"], &["n_len"], &["work"], &["work_len"], &["out"]],
        8 => &[&["system", "thermo", "formula", "b"], &["s_r"], &["p_ratio"], &["options", "tol", "max_iter"], &["n"], &["n_len"], &["work"], &["work_len"], &["out"]],
        9 => &[&["n"], &["a"], &["a_len"], &["b"], &["b_len"]],
        10 => &[&["thermo"], &["thermo_len"], &["n"], &["n_len"], &["t"], &["out"]],
        11 => &[&["thermo"], &["thermo_len"], &["reactants"], &["reactants_len"], &["t_reactants"], &["products"], &["products_len"], &["out"]],
        12 => &[&["thermo"], &["thermo_len"], &["reactants"], &["reactants_len"], &["t_reactants"], &["products"], &["products_len"], &["out"]],
        13 => &[&["reactants"], &["reactants_len"], &["t_reactants"], &["products"], &["products_len"], &["t_products"], &["out"]],
        14 => &[&["thermo"], &["thermo_len"], &["reactants"], &["reactants_len"], &["t_reactants"], &["products"], &["products_len"], &["heat_loss_r"], &["out"]],
        15 => &[&["thermo"], &["thermo_len"], &["reactants"], &["reactants_len"], &["products"], &["products_len"], &["t_flame"], &["out"]],
        16 => &[&["gamma"], &["q_rt"], &["out"]],
        17 => &[&["formula"], &["formula_len"], &["n"], &["n_len"], &["b"], &["b_len"]],
        18 => &[&["valence"], &["valence_len"], &["fuel"], &["fuel_len"], &["oxidizer"], &["oxidizer_len"], &["out"]],
        19 => &[&["valence"], &["valence_len"], &["fuel"], &["fuel_len"], &["oxidizer"], &["oxidizer_len"], &["ratio"], &["out"]],
        20 => &[&["thermo"], &["thermo_len"], &["nu"], &["nu_len"], &["t"], &["out"]],
        21 => &[&["thermo"], &["thermo_len"], &["nu"], &["nu_len"], &["t"], &["out"]],
        22 => &[&["thermo"], &["thermo_len"], &["nu"], &["nu_len"], &["t"], &["out"]],
        23 => &[&["thermo"], &["thermo_len"], &["nu"], &["nu_len"], &["t"], &["out"]],
        24 => &[&["thermo"], &["thermo_len"], &["nu"], &["nu_len"], &["t"], &["p_ref"], &["out"]],
        25 => &[&["a"], &["b"], &["ea_r"], &["t"], &["out"]],
        26 => &[&["kf"], &["ln_kc"], &["out"]],
        27 => &[&["kf"], &["kr"], &["conc"], &["conc_len"], &["nu"], &["nu_len"], &["out"]],
        28 => &[&["thermo"], &["thermo_len"], &["n"], &["n_len"], &["t"], &["out"]],
        29 => &[&["thermo"], &["thermo_len"], &["n"], &["n_len"], &["molar_mass"], &["molar_mass_len"], &["t"], &["out"]],
        30 => &[&["thermo"], &["thermo_len"], &["n"], &["n_len"], &["molar_mass"], &["molar_mass_len"], &["t_c"], &["pc_pe"], &["out"]],
        31 => &[&["gamma"], &["r_specific"], &["t_c"], &["out"]],
        32 => &[&["gamma"], &["pe_pc"], &["pa_pc"], &["area_ratio"], &["out"]],
        33 => &[&["gamma"], &["r_specific"], &["t_c"], &["pe_pc"], &["out"]],
        34 => &[&["gamma"], &["mach"], &["out"]],
        35 => &[&["gamma"], &["mach"], &["out"]],
        36 => &[&["gamma"], &["area_ratio"], &["supersonic"], &["out"]],
        37 => &[&["gamma"], &["mach"], &["out"]],
        38 => &[&["gamma"], &["p2_p1"], &["out"]],
        39 => &[&["system", "thermo", "formula", "b"], &["molar_mass"], &["molar_mass_len"], &["h_r"], &["pc_ratio"], &["pc_pe"], &["options", "tol", "max_iter"], &["n"], &["n_len"], &["work"], &["work_len"], &["out"]],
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
fn address<T>(p: *const T) -> u32 { u32::try_from(p as usize).unwrap_or(0) }
/// Allocates zeroed argument slots; returns zero and status 100 above the limit.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_combustion_wasm_args(count: u32) -> u32 {
    STATE.with(|s| { let mut s = s.borrow_mut(); s.args.clear(); s.out.clear(); s.detail = RmCombustionErrorDetail::default();
        if usize::try_from(count).map_or(true, |n| n > LIMIT) { s.detail.code = 100; return 0; }
        s.args.resize(usize::try_from(count).unwrap_or(0), 0.0); address(s.args.as_ptr()) })
}
/// Runs with f64 core arguments.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_combustion_wasm_call(function: u32) -> i32 { run::<f64>(function) }
/// Rounds floating arguments to f32 and runs the f32 core.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_combustion_wasm_call_f32(function: u32) -> i32 { run::<f32>(function) }
/// Returns the result address.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_combustion_wasm_result_ptr() -> u32 { STATE.with(|s| address(s.borrow().out.as_ptr())) }
/// Returns the result slot count.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_combustion_wasm_result_len() -> u32 { STATE.with(|s| u32::try_from(s.borrow().out.len()).unwrap_or(0)) }
/// Returns the C diagnostic record address.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_combustion_wasm_error_ptr() -> u32 { STATE.with(|s| address(core::ptr::from_ref(&s.borrow().detail))) }
/// Returns the function count.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_combustion_wasm_function_count() -> u32 { 40 }
/// Returns a static name, or zero for an unknown number.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_combustion_wasm_function_name(function: u32) -> u32 { usize::try_from(function).ok().and_then(|n| FUNCTION_NAMES.get(n)).map_or(0, |n| address(n.as_ptr())) }
/// Returns a static C status name.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_combustion_wasm_status_name(status: i32) -> u32 { if status == 100 { address(c"bad_call".as_ptr()) } else { address(capi::rm_combustion_error_kind_name(status)) } }
/// Returns the core version string.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_combustion_wasm_version() -> u32 { address(capi::rm_combustion_version()) }
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    #[test]
    fn given_bad_calls_when_run_then_empty_results() {
        for function in [0, 40, u32::MAX] {
            STATE.with(|s| s.borrow_mut().out.push(1.0));
            assert_eq!(run::<f64>(function), 100);
            STATE.with(|s| assert!(s.borrow().out.is_empty()));
        }
    }
    #[test]
    fn given_c_exports_when_counted_then_names_match() {
        let source = include_str!("../../capi/src/lib.rs");
        let names: Vec<_> = source.lines().filter(|s| s.starts_with("export!(")).map(|s| s.split(", ").nth(1).unwrap_or("").trim_start_matches("rm_combustion_")).collect();
        assert_eq!(names.len(), FUNCTION_NAMES.len());
        for (name, actual) in names.iter().zip(FUNCTION_NAMES) { assert_eq!(name.as_bytes(), actual.to_bytes()); }
    }
}
