//! Replays fixture rows through the core crate and the exported C functions and compares bits.
#![cfg(test)]

use ricemath_combustion::{Error, Float};
use ricemath_combustion_capi::{
    RmCombustionDetonation, RmCombustionErrorDetail, RmCombustionShock,
    rm_combustion_area_ratio_from_mach, rm_combustion_area_ratio_from_mach_f32,
    rm_combustion_arrhenius_rate, rm_combustion_arrhenius_rate_f32,
    rm_combustion_characteristic_velocity, rm_combustion_characteristic_velocity_f32,
    rm_combustion_cj_detonation, rm_combustion_cj_detonation_f32, rm_combustion_equivalence_ratio,
    rm_combustion_equivalence_ratio_f32, rm_combustion_exhaust_velocity,
    rm_combustion_exhaust_velocity_f32, rm_combustion_mach_from_area_ratio,
    rm_combustion_mach_from_area_ratio_f32, rm_combustion_mach_from_shock_pressure_ratio,
    rm_combustion_mach_from_shock_pressure_ratio_f32, rm_combustion_normal_shock,
    rm_combustion_normal_shock_f32, rm_combustion_pressure_ratio_from_mach,
    rm_combustion_pressure_ratio_from_mach_f32, rm_combustion_rate_of_progress,
    rm_combustion_rate_of_progress_f32, rm_combustion_reverse_rate_constant,
    rm_combustion_reverse_rate_constant_f32, rm_combustion_stoichiometric_ratio,
    rm_combustion_stoichiometric_ratio_f32, rm_combustion_thrust_coefficient,
    rm_combustion_thrust_coefficient_f32, rm_combustion_element_totals,
    rm_combustion_element_totals_f32, rm_combustion_equilibrium_work_len,
    rm_combustion_equilibrium_work_len_f32, rm_combustion_solve_dense,
    rm_combustion_solve_dense_f32,
};
use std::collections::BTreeMap;

const F64_FILES: [(&str, &str); 6] = [
    ("cases.tsv", include_str!("../../tests/fixtures/cases.tsv")),
    (
        "cjdetonation.tsv",
        include_str!("../../tests/data/cjdetonation.tsv"),
    ),
    (
        "kinetics.tsv",
        include_str!("../../tests/data/kinetics.tsv"),
    ),
    (
        "normalshock.tsv",
        include_str!("../../tests/data/normalshock.tsv"),
    ),
    (
        "flameloss.tsv",
        include_str!("../../tests/data/flameloss.tsv"),
    ),
    (
        "rxthermo.tsv",
        include_str!("../../tests/data/rxthermo.tsv"),
    ),
];
const F32_FILES: [(&str, &str); 6] = [
    (
        "cases_f32.tsv",
        include_str!("../../tests/fixtures/cases_f32.tsv"),
    ),
    (
        "cjdetonation_f32.tsv",
        include_str!("../../tests/data/cjdetonation_f32.tsv"),
    ),
    (
        "kinetics_f32.tsv",
        include_str!("../../tests/data/kinetics_f32.tsv"),
    ),
    (
        "normalshock_f32.tsv",
        include_str!("../../tests/data/normalshock_f32.tsv"),
    ),
    (
        "flameloss_f32.tsv",
        include_str!("../../tests/data/flameloss_f32.tsv"),
    ),
    (
        "rxthermo_f32.tsv",
        include_str!("../../tests/data/rxthermo_f32.tsv"),
    ),
];

/// Return code of a core error kind at a C argument position (0 based): `(position + 1) * 256 + kind`.
const fn code(kind: i32, position: i32) -> i32 {
    (position + 1) * 256 + kind
}
const INVALID: i32 = 1;

/// Expected C code: function, core error name, code (explicit; not taken from `error_code`).
const CODES: &[(&str, &str, i32)] = &[
    (
        "characteristic_velocity",
        "InvalidInput:gamma",
        code(INVALID, 0),
    ),
    (
        "characteristic_velocity",
        "InvalidInput:r_specific",
        code(INVALID, 1),
    ),
    (
        "characteristic_velocity",
        "InvalidInput:t_c",
        code(INVALID, 2),
    ),
    ("thrust_coefficient", "InvalidInput:gamma", code(INVALID, 0)),
    ("thrust_coefficient", "InvalidInput:pe_pc", code(INVALID, 1)),
    ("thrust_coefficient", "InvalidInput:pa_pc", code(INVALID, 2)),
    (
        "thrust_coefficient",
        "InvalidInput:area_ratio",
        code(INVALID, 3),
    ),
    ("exhaust_velocity", "InvalidInput:gamma", code(INVALID, 0)),
    (
        "exhaust_velocity",
        "InvalidInput:r_specific",
        code(INVALID, 1),
    ),
    ("exhaust_velocity", "InvalidInput:t_c", code(INVALID, 2)),
    ("exhaust_velocity", "InvalidInput:pe_pc", code(INVALID, 3)),
    (
        "area_ratio_from_mach",
        "InvalidInput:gamma",
        code(INVALID, 0),
    ),
    (
        "area_ratio_from_mach",
        "InvalidInput:mach",
        code(INVALID, 1),
    ),
    (
        "pressure_ratio_from_mach",
        "InvalidInput:gamma",
        code(INVALID, 0),
    ),
    (
        "pressure_ratio_from_mach",
        "InvalidInput:mach",
        code(INVALID, 1),
    ),
    (
        "mach_from_area_ratio",
        "InvalidInput:gamma",
        code(INVALID, 0),
    ),
    (
        "mach_from_area_ratio",
        "InvalidInput:area_ratio",
        code(INVALID, 1),
    ),
    ("normal_shock", "InvalidInput:gamma", code(INVALID, 0)),
    ("normal_shock", "InvalidInput:mach", code(INVALID, 1)),
    (
        "mach_from_shock_pressure_ratio",
        "InvalidInput:gamma",
        code(INVALID, 0),
    ),
    (
        "mach_from_shock_pressure_ratio",
        "InvalidInput:p2_p1",
        code(INVALID, 1),
    ),
    ("cj_detonation", "InvalidInput:gamma", code(INVALID, 0)),
    ("cj_detonation", "InvalidInput:q_rt", code(INVALID, 1)),
    ("arrhenius_rate", "InvalidInput:a", code(INVALID, 0)),
    ("arrhenius_rate", "InvalidInput:b", code(INVALID, 1)),
    ("arrhenius_rate", "InvalidInput:ea_r", code(INVALID, 2)),
    ("arrhenius_rate", "InvalidInput:t", code(INVALID, 3)),
    ("reverse_rate_constant", "InvalidInput:kf", code(INVALID, 0)),
    (
        "reverse_rate_constant",
        "InvalidInput:ln_kc",
        code(INVALID, 1),
    ),
    (
        "stoichiometric_ratio",
        "InvalidInput:valence",
        code(INVALID, 0),
    ),
    (
        "stoichiometric_ratio",
        "InvalidInput:fuel",
        code(INVALID, 2),
    ),
    (
        "stoichiometric_ratio",
        "InvalidInput:oxidizer",
        code(INVALID, 4),
    ),
    (
        "equivalence_ratio",
        "InvalidInput:valence",
        code(INVALID, 0),
    ),
    ("equivalence_ratio", "InvalidInput:fuel", code(INVALID, 2)),
    (
        "equivalence_ratio",
        "InvalidInput:oxidizer",
        code(INVALID, 4),
    ),
    ("equivalence_ratio", "InvalidInput:ratio", code(INVALID, 6)),
    ("stoichiometric_ratio", "NoSolution", 3),
    ("equivalence_ratio", "NoSolution", 3),
    ("rate_of_progress", "InvalidInput:kf", code(INVALID, 0)),
    ("rate_of_progress", "InvalidInput:kr", code(INVALID, 1)),
    ("rate_of_progress", "InvalidInput:conc", code(INVALID, 2)),
    ("rate_of_progress", "InvalidInput:nu", code(INVALID, 4)),
    ("solve_dense", "InvalidInput:a", code(INVALID, 1)),
    ("solve_dense", "InvalidInput:b", code(INVALID, 3)),
    ("solve_dense", "Singular", 5),
    ("element_totals", "InvalidInput:n", code(INVALID, 2)),
];

/// The synthetic species table of the fixtures: name and formula (`X:2,Y:1`).
const SPECIES: &str = include_str!("../../tests/fixtures/species.tsv");

/// The formula matrix of `species` over `elements`, one row per element (the layout of
/// `element_totals`).
fn formula_matrix(species: &str, elements: &str) -> Vec<f64> {
    let table: BTreeMap<&str, &str> = SPECIES
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .filter_map(|l| {
            let mut f = l.split('\t');
            Some((f.next()?, f.nth(1)?))
        })
        .collect();
    let mut m = Vec::new();
    for e in elements.split(',') {
        for s in species.split(',') {
            let formula = table.get(s).unwrap_or_else(|| panic!("no species {s}"));
            let count = formula
                .split(',')
                .filter_map(|p| p.split_once(':'))
                .find(|(name, _)| *name == e)
                .map_or(0.0, |(_, c)| c.parse().unwrap_or(f64::NAN));
            m.push(count);
        }
    }
    m
}

/// Bits of an output as 64-bit words.
trait Bits {
    fn bits(&self) -> Vec<u64>;
}
/// A recognizable value that a C function must leave in place on an error.
trait Sentinel {
    fn sentinel() -> Self;
}
macro_rules! out_types {
    ($($t:ident),*) => {$(
        impl Bits for $t { fn bits(&self) -> Vec<u64> { vec![u64::from(self.to_bits())] } }
        impl Sentinel for $t { fn sentinel() -> Self { 12345.678 } }
        impl Bits for [$t; 4] { fn bits(&self) -> Vec<u64> { self.iter().map(|v| u64::from(v.to_bits())).collect() } }
        impl Bits for [$t; 5] { fn bits(&self) -> Vec<u64> { self.iter().map(|v| u64::from(v.to_bits())).collect() } }
        impl Bits for RmCombustionDetonation<$t> {
            fn bits(&self) -> Vec<u64> { [self.mach, self.p_ratio, self.rho_ratio, self.t_ratio].bits() }
        }
        impl Sentinel for RmCombustionDetonation<$t> {
            fn sentinel() -> Self { Self { mach: 12345.678, p_ratio: 12345.678, rho_ratio: 12345.678, t_ratio: 12345.678 } }
        }
        impl Bits for RmCombustionShock<$t> {
            fn bits(&self) -> Vec<u64> { [self.mach, self.p_ratio, self.rho_ratio, self.t_ratio, self.p0_ratio].bits() }
        }
        impl Sentinel for RmCombustionShock<$t> {
            fn sentinel() -> Self { Self { mach: 12345.678, p_ratio: 12345.678, rho_ratio: 12345.678, t_ratio: 12345.678, p0_ratio: 12345.678 } }
        }
    )*};
}
out_types!(f32, f64);

macro_rules! sel {
    (f64; $a:path, $b:path) => {
        $a
    };
    (f32; $a:path, $b:path) => {
        $b
    };
}
macro_rules! core_arg {
    (v, $x:expr, $t:ident) => {
        <$t as Float>::from_f64($x)
    };
    (flag, $x:expr, $t:ident) => {
        ($x - 1.0).abs() < 0.5
    };
}
macro_rules! c_arg {
    (v, $x:expr, $t:ident) => {
        <$t as Float>::from_f64($x)
    };
    (flag, $x:expr, $t:ident) => {
        i32::from(($x - 1.0).abs() < 0.5)
    };
}
macro_rules! out_ty {
    (scalar, $t:ident) => { $t };
    (det, $t:ident) => { RmCombustionDetonation<$t> };
    (shock, $t:ident) => { RmCombustionShock<$t> };
}

/// One fixture row: the function, its numeric inputs and whether the fixture expects an error.
struct Row {
    func: String,
    inputs: BTreeMap<String, f64>,
    /// Comma separated list inputs (`valence=1.0,-2.0`); a single number is a list of one.
    lists: BTreeMap<String, Vec<f64>>,
    fixture_error: bool,
    at: String,
    /// The text of each input (`species=X2,Y2`), for inputs that are not numbers.
    text: BTreeMap<String, String>,
}
impl Row {
    fn get(&self, key: &str) -> f64 {
        *self
            .inputs
            .get(key)
            .unwrap_or_else(|| panic!("{}: no input {key}", self.at))
    }
}
impl Row {
    fn list(&self, key: &str) -> Vec<f64> {
        self.lists
            .get(key)
            .unwrap_or_else(|| panic!("{}: no list input {key}", self.at))
            .clone()
    }
    /// A list input that may be empty (`a=`).
    fn list_or_empty(&self, key: &str) -> Vec<f64> {
        self.lists.get(key).cloned().unwrap_or_default()
    }
    fn text(&self, key: &str) -> &str {
        self.text
            .get(key)
            .unwrap_or_else(|| panic!("{}: no input {key}", self.at))
    }
}
/// Both results of one row.
struct Pair {
    core: Result<Vec<u64>, String>,
    code: i32,
    out: Vec<u64>,
    sentinel: Vec<u64>,
    field: String,
}

/// The one table: core path, C names (f64 and f32), inputs with their kinds, output kind.
macro_rules! with_table {
    ($m:ident, $name:ident, $t:ident) => {
        $m! { $name, $t;
            "characteristic_velocity" => ricemath_combustion::rocket_gamma::characteristic_velocity,
                rm_combustion_characteristic_velocity, rm_combustion_characteristic_velocity_f32,
                [gamma: v, r_specific: v, t_c: v], scalar;
            "thrust_coefficient" => ricemath_combustion::rocket_gamma::thrust_coefficient,
                rm_combustion_thrust_coefficient, rm_combustion_thrust_coefficient_f32,
                [gamma: v, pe_pc: v, pa_pc: v, area_ratio: v], scalar;
            "exhaust_velocity" => ricemath_combustion::rocket_gamma::exhaust_velocity,
                rm_combustion_exhaust_velocity, rm_combustion_exhaust_velocity_f32,
                [gamma: v, r_specific: v, t_c: v, pe_pc: v], scalar;
            "area_ratio_from_mach" => ricemath_combustion::rocket_gamma::area_ratio_from_mach,
                rm_combustion_area_ratio_from_mach, rm_combustion_area_ratio_from_mach_f32,
                [gamma: v, mach: v], scalar;
            "pressure_ratio_from_mach" => ricemath_combustion::rocket_gamma::pressure_ratio_from_mach,
                rm_combustion_pressure_ratio_from_mach, rm_combustion_pressure_ratio_from_mach_f32,
                [gamma: v, mach: v], scalar;
            "mach_from_area_ratio" => ricemath_combustion::rocket_gamma::mach_from_area_ratio,
                rm_combustion_mach_from_area_ratio, rm_combustion_mach_from_area_ratio_f32,
                [gamma: v, area_ratio: v, supersonic: flag], scalar;
            "normal_shock" => ricemath_combustion::rocket_gamma::normal_shock,
                rm_combustion_normal_shock, rm_combustion_normal_shock_f32,
                [gamma: v, mach: v], shock;
            "mach_from_shock_pressure_ratio" => ricemath_combustion::rocket_gamma::mach_from_shock_pressure_ratio,
                rm_combustion_mach_from_shock_pressure_ratio, rm_combustion_mach_from_shock_pressure_ratio_f32,
                [gamma: v, p2_p1: v], scalar;
            "cj_detonation" => ricemath_combustion::flame::cj_detonation,
                rm_combustion_cj_detonation, rm_combustion_cj_detonation_f32,
                [gamma: v, q_rt: v], det;
            "arrhenius_rate" => ricemath_combustion::reaction::arrhenius_rate,
                rm_combustion_arrhenius_rate, rm_combustion_arrhenius_rate_f32,
                [a: v, b: v, ea_r: v, t: v], scalar;
            "reverse_rate_constant" => ricemath_combustion::reaction::reverse_rate_constant,
                rm_combustion_reverse_rate_constant, rm_combustion_reverse_rate_constant_f32,
                [kf: v, ln_kc: v], scalar;
        }
    };
}

macro_rules! calls {
    ($name:ident, $t:ident; $($f:literal => $core:path, $c64:path, $c32:path, [$($arg:ident: $kind:ident),*], $out:ident;)*) => {
        /// Calls the core function and the C function of the row; `None` when the function is not in the table.
        fn $name(row: &Row) -> Option<Pair> {
            match row.func.as_str() {
                $($f => {
                    let core = $core($(core_arg!($kind, row.get(stringify!($arg)), $t)),*)
                        .map(|v| v.bits()).map_err(|e| core_name(&e));
                    let mut out = <out_ty!($out, $t) as Sentinel>::sentinel();
                    let sentinel = out.bits();
                    let mut detail = RmCombustionErrorDetail::default();
                    // SAFETY: every pointer is a live local; the C function writes only through them.
                    let code = unsafe {
                        (sel!($t; $c64, $c32))($(c_arg!($kind, row.get(stringify!($arg)), $t),)* &raw mut out, &raw mut detail)
                    };
                    let field = detail.field.iter().take_while(|c| **c != 0)
                        .map(|c| char::from(c.to_ne_bytes()[0])).collect();
                    Some(Pair { core, code, out: out.bits(), sentinel, field })
                })*
                _ => None,
            }
        }
    };
}
/// Functions with slice inputs: the core call and the C call of each, in C argument order.
macro_rules! list_calls {
    ($name:ident, $t:ident) => {
        fn $name(row: &Row) -> Option<Pair> {
            let sc = |k: &str| <$t as Float>::from_f64(row.get(k));
            let ls = |k: &str| -> Vec<$t> {
                row.list(k).into_iter().map(<$t as Float>::from_f64).collect()
            };
            let mut out: $t = Sentinel::sentinel();
            let sentinel = out.bits();
            let mut detail = RmCombustionErrorDetail::default();
            let (core, code) = match row.func.as_str() {
                "stoichiometric_ratio" => {
                    let (v, f, o) = (ls("valence"), ls("fuel"), ls("oxidizer"));
                    let core = ricemath_combustion::reaction::stoichiometric_ratio(&v, &f, &o);
                    // SAFETY: every pointer is a live local or a slice of one, with its length.
                    let code = unsafe {
                        sel!($t; rm_combustion_stoichiometric_ratio, rm_combustion_stoichiometric_ratio_f32)(
                            v.as_ptr(), v.len(), f.as_ptr(), f.len(), o.as_ptr(), o.len(), &raw mut out, &raw mut detail)
                    };
                    (core, code)
                }
                "equivalence_ratio" => {
                    let (v, f, o, r) = (ls("valence"), ls("fuel"), ls("oxidizer"), sc("ratio"));
                    let core = ricemath_combustion::reaction::equivalence_ratio(&v, &f, &o, r);
                    // SAFETY: every pointer is a live local or a slice of one, with its length.
                    let code = unsafe {
                        sel!($t; rm_combustion_equivalence_ratio, rm_combustion_equivalence_ratio_f32)(
                            v.as_ptr(), v.len(), f.as_ptr(), f.len(), o.as_ptr(), o.len(), r, &raw mut out, &raw mut detail)
                    };
                    (core, code)
                }
                "rate_of_progress" => {
                    let (kf, kr, c, n) = (sc("kf"), sc("kr"), ls("conc"), ls("nu"));
                    let core = ricemath_combustion::reaction::rate_of_progress(kf, kr, &c, &n);
                    // SAFETY: every pointer is a live local or a slice of one, with its length.
                    let code = unsafe {
                        sel!($t; rm_combustion_rate_of_progress, rm_combustion_rate_of_progress_f32)(
                            kf, kr, c.as_ptr(), c.len(), n.as_ptr(), n.len(), &raw mut out, &raw mut detail)
                    };
                    (core, code)
                }
                _ => return None,
            };
            let field = detail.field.iter().take_while(|c| **c != 0)
                .map(|c| char::from(c.to_ne_bytes()[0])).collect();
            Some(Pair {
                core: core.map(|v| v.bits()).map_err(|e| core_name(&e)),
                code,
                out: out.bits(),
                sentinel,
                field,
            })
        }
    };
}
/// Functions with output buffers or a size output: `solve_dense` (in place), `element_totals`
/// and `equilibrium_work_len`. On an error the output buffer of `element_totals` keeps its
/// sentinel; the in-place buffers of `solve_dense` hold what the core leaves in its own.
macro_rules! buffer_calls {
    ($name:ident, $t:ident) => {
        fn $name(row: &Row) -> Option<Pair> {
            let ls = |k: &str| -> Vec<$t> {
                row.list_or_empty(k).into_iter().map(<$t as Float>::from_f64).collect()
            };
            let words = |v: &[$t]| -> Vec<u64> { v.iter().map(|x| u64::from(x.to_bits())).collect() };
            let mut detail = RmCombustionErrorDetail::default();
            let (core, code, out, sentinel) = match row.func.as_str() {
                "solve_dense" => {
                    let n = usize::try_from(row.text("size").parse::<u64>().unwrap_or(0)).unwrap_or(0);
                    let (mut a, mut b) = (ls("a"), ls("b"));
                    let (mut ca, mut cb) = (a.clone(), b.clone());
                    let core = ricemath_combustion::linalg::solve_dense(n, &mut a, &mut b)
                        .map(|()| [words(&a), words(&b)].concat());
                    // `a` and `b` are work memory of the elimination: on an error the C call
                    // must leave the bits that the core call leaves, not the input.
                    let sentinel = [words(&a), words(&b)].concat();
                    // SAFETY: every pointer is a live local vector with its length.
                    let code = unsafe {
                        sel!($t; rm_combustion_solve_dense, rm_combustion_solve_dense_f32)(
                            n, ca.as_mut_ptr(), ca.len(), cb.as_mut_ptr(), cb.len(), &raw mut detail)
                    };
                    (core, code, [words(&ca), words(&cb)].concat(), sentinel)
                }
                "element_totals" => {
                    let elements = row.text("elements");
                    let formula: Vec<$t> = formula_matrix(row.text("species"), elements)
                        .into_iter().map(<$t as Float>::from_f64).collect();
                    let n = ls("n");
                    let width = elements.split(',').count();
                    let mut b = vec![<$t as Float>::from_f64(0.0); width];
                    let mut cb = vec![<$t as Sentinel>::sentinel(); width];
                    let sentinel = words(&cb);
                    let core = ricemath_combustion::reaction::element_totals(&formula, &n, &mut b)
                        .map(|()| words(&b));
                    // SAFETY: every pointer is a live local vector with its length.
                    let code = unsafe {
                        sel!($t; rm_combustion_element_totals, rm_combustion_element_totals_f32)(
                            formula.as_ptr(), formula.len(), n.as_ptr(), n.len(),
                            cb.as_mut_ptr(), cb.len(), &raw mut detail)
                    };
                    (core, code, words(&cb), sentinel)
                }
                "equilibrium_work_len" => {
                    let size = |k: &str| usize::try_from(row.text(k).parse::<u64>().unwrap_or(0)).unwrap_or(0);
                    let (e, s) = (size("n_elements"), size("n_species"));
                    let core = ricemath_combustion::equilibrium_tp::equilibrium_work_len(e, s);
                    let mut out = usize::MAX;
                    let sentinel = vec![u64::try_from(out).unwrap_or(u64::MAX)];
                    // SAFETY: the pointers are live locals.
                    let code = unsafe {
                        sel!($t; rm_combustion_equilibrium_work_len, rm_combustion_equilibrium_work_len_f32)(
                            e, s, &raw mut out, &raw mut detail)
                    };
                    let word = |v: usize| vec![u64::try_from(v).unwrap_or(u64::MAX)];
                    (Ok(word(core)), code, word(out), sentinel)
                }
                _ => return None,
            };
            let field = detail.field.iter().take_while(|c| **c != 0)
                .map(|c| char::from(c.to_ne_bytes()[0])).collect();
            Some(Pair { core: core.map_err(|e| core_name(&e)), code, out, sentinel, field })
        }
    };
}
list_calls!(list_f64, f64);
list_calls!(list_f32, f32);
buffer_calls!(buffer_f64, f64);
buffer_calls!(buffer_f32, f32);
fn both_f64(row: &Row) -> Option<Pair> {
    call_f64(row)
        .or_else(|| list_f64(row))
        .or_else(|| buffer_f64(row))
}
fn both_f32(row: &Row) -> Option<Pair> {
    call_f32(row)
        .or_else(|| list_f32(row))
        .or_else(|| buffer_f32(row))
}
with_table!(calls, call_f64, f64);
with_table!(calls, call_f32, f32);

fn core_name(e: &Error) -> String {
    match e {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::OutOfRange { name } => format!("OutOfRange:{name}"),
        Error::NoSolution { .. } => "NoSolution".to_string(),
        other => format!("{other:?}"),
    }
}

/// Parses one fixture file; rows of other shapes come back with an empty input map.
fn rows(file: &str, text: &str) -> Vec<Row> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.starts_with('#'));
    let header: Vec<&str> = lines
        .next()
        .map_or_else(Vec::new, |(_, l)| l.split('\t').collect());
    let col = |n: &str| header.iter().position(|h| *h == n);
    let (inputs, error) = (col("inputs"), col("error"));
    let (gamma, single) = (col("gamma"), col("input"));
    lines
        .map(|(n, line)| {
            let f: Vec<&str> = line.split('\t').collect();
            let func = f[0].to_string();
            let mut map = BTreeMap::new();
            let mut lists = BTreeMap::new();
            let mut text = BTreeMap::new();
            if let Some(i) = inputs {
                for pair in f[i].split(';').filter(|p| p.contains('=')) {
                    let (k, v) = pair.split_once('=').unwrap_or_default();
                    text.insert(k.to_string(), v.to_string());
                    let items: Vec<f64> = v.split(',').filter_map(|x| x.parse().ok()).collect();
                    if !items.is_empty() {
                        lists.insert(k.to_string(), items);
                    }
                    if let Ok(v) = v.parse::<f64>() {
                        map.insert(k.to_string(), v);
                    }
                }
            } else if let (Some(g), Some(s)) = (gamma, single) {
                let key = if func == "normal_shock" {
                    "mach"
                } else {
                    "p2_p1"
                };
                map.insert("gamma".to_string(), f[g].parse().unwrap_or(f64::NAN));
                map.insert(key.to_string(), f[s].parse().unwrap_or(f64::NAN));
            }
            let fixture_error = error.is_some_and(|e| f.get(e).is_some_and(|v| *v != "-"));
            Row {
                func,
                inputs: map,
                lists,
                fixture_error,
                at: format!("{file}:{}", n + 1),
                text,
            }
        })
        .collect()
}

fn all_rows(files: &[(&str, &str)]) -> Vec<Row> {
    files
        .iter()
        .flat_map(|(name, text)| rows(name, text))
        .collect()
}

/// Replays the rows of a float type; returns the replayed and skipped counts.
fn replay(
    files: &[(&str, &str)],
    call: fn(&Row) -> Option<Pair>,
) -> (usize, BTreeMap<String, usize>) {
    let (mut done, mut skipped, mut diffs) = (0, BTreeMap::new(), Vec::new());
    for row in all_rows(files) {
        let Some(p) = call(&row) else {
            *skipped.entry(row.func.clone()).or_insert(0) += 1;
            continue;
        };
        done += 1;
        if row.fixture_error != p.core.is_err() {
            diffs.push(format!(
                "{}: {}: fixture and core disagree on the error",
                row.at, row.func
            ));
        }
        match &p.core {
            Ok(bits) => {
                if p.code != 0 || *bits != p.out {
                    diffs.push(format!(
                        "{}: {}: core {bits:?}, C code {} bits {:?}",
                        row.at, row.func, p.code, p.out
                    ));
                }
            }
            Err(name) => {
                let want = CODES
                    .iter()
                    .find(|(f, n, _)| *f == row.func && n == name)
                    .map(|e| e.2);
                let field = name.split_once(':').map_or("", |(_, f)| f);
                if want.is_none() {
                    diffs.push(format!(
                        "{}: {}: core error {name} is not in the table",
                        row.at, row.func
                    ));
                } else if want != Some(p.code) || p.out != p.sentinel || p.field != field {
                    diffs.push(format!(
                        "{}: {}: {name}: want {want:?}, C code {} field {:?} untouched {}",
                        row.at,
                        row.func,
                        p.code,
                        p.field,
                        p.out == p.sentinel
                    ));
                }
            }
        }
    }
    let skipped_rows: usize = skipped.values().sum();
    println!(
        "replayed {done} rows, skipped {skipped_rows} rows of {} other functions",
        skipped.len()
    );
    for (name, n) in &skipped {
        println!("  skipped {name}: {n}");
    }
    let total = diffs.len();
    assert!(
        diffs.is_empty(),
        "{total} differences, the first 20:\n{}",
        diffs
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
    (done, skipped)
}

#[test]
fn replay_f64() {
    let (done, _) = replay(&F64_FILES, both_f64);
    assert!(done > 0);
}

#[test]
fn replay_f32() {
    let (done, _) = replay(&F32_FILES, both_f32);
    assert!(done > 0);
}

/// Four functions of three modules (`rocket_gamma`, `flame`, `reaction`), 4 threads, 3 passes each.
#[test]
fn threads_match_serial_run() {
    let wanted = [
        "thrust_coefficient",
        "normal_shock",
        "cj_detonation",
        "arrhenius_rate",
    ];
    let rows: Vec<Row> = all_rows(&F64_FILES)
        .into_iter()
        .filter(|r| wanted.contains(&r.func.as_str()))
        .collect();
    let observed = |r: &Row| call_f64(r).map(|p| (p.code, p.out, p.field));
    let serial: Vec<_> = rows.iter().map(observed).collect();
    assert!(serial.len() > 100 && serial.iter().all(Option::is_some));
    let n = rows.len();
    let diffs: Vec<String> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..4)
            .map(|t| {
                let (rows, serial) = (&rows, &serial);
                s.spawn(move || {
                    let mut bad = Vec::new();
                    for _ in 0..3 {
                        for k in 0..n {
                            let i = (k + t * n / 4) % n;
                            if observed(&rows[i]) != serial[i] {
                                bad.push(format!(
                                    "thread {t}: {} differs from the serial run",
                                    rows[i].at
                                ));
                            }
                        }
                    }
                    bad
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap_or_default())
            .collect()
    });
    assert!(
        diffs.is_empty(),
        "{} differences:\n{}",
        diffs.len(),
        diffs
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
