//! Crate-root API coverage and reproducible replay reports.
mod common;
mod data_common;
mod report_extra;
use common::{Case, Report};
use ricemath_combustion::{
    Error, Float, Nasa7, Nasa9, Options, Rocket, System, Thermo, area_ratio_from_mach,
    characteristic_velocity, element_totals, equilibrium_hp, equilibrium_sp, equilibrium_tp,
    equilibrium_work_len, equivalence_ratio, exhaust_velocity, explosion_pressure_ratio,
    flame_temperature_hp, flame_temperature_uv, frozen_gamma, frozen_sound_speed,
    mach_from_area_ratio, mixture_cp_r, mixture_h_r, mixture_s_r, mixture_u_r,
    pressure_ratio_from_mach, reaction_h_r, reaction_ln_kp, rocket_frozen, rocket_shifting,
    solve_dense, stoichiometric_ratio, temperature_from_enthalpy, temperature_from_entropy,
    thrust_coefficient,
};
use std::{fs, path::PathBuf, sync::OnceLock};
fn array<T: Float, const N: usize>(v: &[f64]) -> [T; N] {
    let mut a = [T::ZERO; N];
    for (x, &y) in a.iter_mut().zip(v) {
        *x = T::from_f64(y);
    }
    a
}
fn thermo_row<T: Float>(sp: &impl Thermo<T>, c: &Case) -> Result<Vec<(String, T)>, Error> {
    let t = c.num("t");
    let v = match c.function.as_str() {
        "nasa7_cp_r" | "nasa9_cp_r" => sp.cp_r(t)?,
        "nasa7_h_rt" | "nasa9_h_rt" => sp.h_rt(t)?,
        "nasa7_s_r" | "nasa9_s_r" => sp.s_r(t)?,
        _ => sp.g_rt(t)?,
    };
    Ok(vec![("value".into(), v)])
}
fn nasa7_new_row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let r = common::raw(c.text("species"));
    let mut t: Vec<T> = r.t.iter().map(|&v| T::from_f64(v)).collect();
    let mut low = array(&r.coef[0]);
    let mut high = array(&r.coef[1]);
    let inf = T::MAX + T::MAX;
    match c.variant.as_str() {
        "t_low_zero" => t[0] = T::ZERO,
        "t_mid_not_above_t_low" => t[1] = t[0],
        "t_high_not_above_t_mid" => t[2] = t[1],
        "t_high_infinite" => t[2] = inf,
        "low_nan" => low[3] = T::NAN,
        "high_infinite" => high[0] = inf,
        other => panic!("unknown variant {other}"),
    }
    Nasa7::new(t[0], t[1], t[2], low, high).map(|_| Vec::new())
}
fn data<T: Float>(r: &common::Raw) -> (Vec<T>, Vec<[T; 9]>) {
    let bounds = r.t.iter().map(|&v| T::from_f64(v)).collect();
    let coefficients = r.coef.iter().map(|r| array(r)).collect();
    (bounds, coefficients)
}
fn nasa9<T: Float>(r: &common::Raw) -> Result<Nasa9<T>, Error> {
    let (bounds, coefficients) = data(r);
    Nasa9::new(&bounds, &coefficients)
}
fn nasa9_new_row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let (mut bounds, mut coefficients) = data(common::raw(c.text("species")));
    match c.variant.as_str() {
        "no_interval" => {
            coefficients.clear();
            bounds.truncate(1);
        }
        "four_intervals" => {
            coefficients.resize(4, [T::ZERO; 9]);
            bounds = [1.0, 2.0, 3.0, 4.0, 5.0].map(T::from_f64).to_vec();
        }
        "bounds_not_rising" => bounds[1] = bounds[0],
        "t_low_zero" => bounds[0] = T::ZERO,
        "coefficient_nan" => coefficients[0][0] = T::NAN,
        other => panic!("unknown variant {other}"),
    }
    Nasa9::new(&bounds, &coefficients).map(|_| Vec::new())
}
fn dense_row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let n = c.count("size");
    let mut a = c.list::<T>("a");
    let mut b = c.list::<T>("b");
    solve_dense(n, &mut a, &mut b)?;
    Ok(b.into_iter()
        .enumerate()
        .map(|(i, v)| (format!("x:{i}"), v))
        .collect())
}
fn tp_row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let thermo = c.thermo();
    let mut formula = c.formula();
    if c.variant == "short_formula" {
        formula.pop();
    }
    let b = c.list("b");
    let system = System::new(&thermo, &formula, &b)?;
    let names = c.names("species");
    let mut n = vec![T::ZERO; names.len()];
    if c.variant == "short_n" {
        n.pop();
    }
    let len = equilibrium_work_len(system.elements(), system.species())
        - usize::from(c.variant == "short_work");
    let mut work = vec![T::ZERO; len];
    let mut options = Options::default();
    if c.variant == "max_iter_1" {
        options.max_iter = 1;
    }
    if c.function == "rocket_shifting" {
        let r = rocket_shifting(
            &system,
            &c.list("molar_mass"),
            c.num("h_r"),
            c.num("pc_ratio"),
            c.num("pc_pe"),
            &Options::default(),
            &mut n,
            &mut work,
        )?;
        return Ok(rocket_outputs(r));
    }
    let p = c.num("p_ratio");
    let result = match c.function.as_str() {
        "equilibrium_tp" => equilibrium_tp(&system, c.num("t"), p, &options, &mut n, &mut work)?,
        "equilibrium_hp" => equilibrium_hp(&system, c.num("h_r"), p, &options, &mut n, &mut work)?,
        _ => equilibrium_sp(&system, c.num("s_r"), p, &options, &mut n, &mut work)?,
    };
    let mut out: Vec<_> = names
        .iter()
        .zip(n)
        .map(|(name, nj)| (format!("n:{name}"), nj))
        .collect();
    out.push(("n_total".to_string(), result.n_total));
    out.push(("t".into(), result.t));
    Ok(out)
}
fn rocket_outputs<T>(r: Rocket<T>) -> Vec<(String, T)> {
    [
        ("t_chamber", r.t_chamber),
        ("t_throat", r.t_throat),
        ("pt_pc", r.pt_pc),
        ("t_exit", r.t_exit),
        ("velocity_exit", r.velocity_exit),
        ("area_ratio", r.area_ratio),
        ("cstar", r.cstar),
        ("cf", r.cf),
        ("isp_vacuum", r.isp_vacuum),
    ]
    .into_iter()
    .map(|(k, v)| (k.into(), v))
    .collect()
}
macro_rules! scalar_rows {
    ($c:ident; $($name:ident => $key:literal, $value:expr;)*) => {
        fn scalar_row<T: Float>($c: &Case) -> Result<Vec<(String, T)>, Error> {
            let (key, value) = match $c.function.as_str() {
                $(stringify!($name) => ($key, $value?),)*
                other => panic!("unknown function {other}"),
            };
            Ok(vec![(key.into(), value)])
        }
    };
}
scalar_rows! { c;
    mixture_cp_r => "value", mixture_cp_r(&c.thermo::<T>(), &c.list("n"), c.num("t"));
    mixture_h_r => "value", mixture_h_r(&c.thermo::<T>(), &c.list("n"), c.num("t"));
    mixture_s_r => "value", mixture_s_r(&c.thermo::<T>(), &c.list("n"), c.num("t"), c.num("p_ratio"));
    mixture_u_r => "value", mixture_u_r(&c.thermo::<T>(), &c.list("n"), c.num("t"));
    temperature_from_enthalpy => "t", temperature_from_enthalpy(&c.thermo::<T>(), &c.list("n"), c.num("h_r"));
    temperature_from_entropy => "t", temperature_from_entropy(&c.thermo::<T>(), &c.list("n"), c.num("s_r"), c.num("p_ratio"));
    reaction_h_r => "value", reaction_h_r(&c.thermo::<T>(), &c.list("nu"), c.num("t"));
    reaction_ln_kp => "value", reaction_ln_kp(&c.thermo::<T>(), &c.list("nu"), c.num("t"));
    stoichiometric_ratio => "value", stoichiometric_ratio(&c.list::<T>("valence"), &c.list("fuel"), &c.list("oxidizer"));
    equivalence_ratio => "value", equivalence_ratio(&c.list::<T>("valence"), &c.list("fuel"), &c.list("oxidizer"), c.num("ratio"));
    explosion_pressure_ratio => "value", explosion_pressure_ratio(&c.list::<T>("reactants"), c.num("t_reactants"), &c.list("products"), c.num("t_products"));
    flame_temperature_hp => "t", flame_temperature_hp(&c.thermo::<T>(), &c.list("reactants"), c.num("t_reactants"), &c.list("products"));
    flame_temperature_uv => "t", flame_temperature_uv(&c.thermo::<T>(), &c.list("reactants"), c.num("t_reactants"), &c.list("products"));
    frozen_gamma => "value", frozen_gamma(&c.thermo::<T>(), &c.list("n"), c.num("t"));
    frozen_sound_speed => "value", frozen_sound_speed(&c.thermo::<T>(), &c.list("n"), &c.list("molar_mass"), c.num("t"));
    characteristic_velocity => "value", characteristic_velocity(c.num::<T>("gamma"), c.num("r_specific"), c.num("t_c"));
    area_ratio_from_mach => "value", area_ratio_from_mach(c.num::<T>("gamma"), c.num("mach"));
    pressure_ratio_from_mach => "value", pressure_ratio_from_mach(c.num::<T>("gamma"), c.num("mach"));
    mach_from_area_ratio => "value", mach_from_area_ratio(c.num::<T>("gamma"), c.num("area_ratio"), c.flag("supersonic"));
    exhaust_velocity => "value", exhaust_velocity(c.num::<T>("gamma"), c.num("r_specific"), c.num("t_c"), c.num("pe_pc"));
    thrust_coefficient => "value", thrust_coefficient(c.num::<T>("gamma"), c.num("pe_pc"), c.num("pa_pc"), c.num("area_ratio"));
}
fn row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    match c.function.as_str() {
        "nasa7_new" => nasa7_new_row(c),
        "nasa9_new" => nasa9_new_row(c),
        f if f.starts_with("nasa7_") => {
            thermo_row(&common::nasa7::<T>(common::raw(c.text("species"))), c)
        }
        f if f.starts_with("nasa9_") => thermo_row(&nasa9::<T>(common::raw(c.text("species")))?, c),
        "solve_dense" => dense_row(c),
        "equilibrium_tp" | "equilibrium_hp" | "equilibrium_sp" | "rocket_shifting" => tp_row(c),
        "equilibrium_work_len" => {
            let len = equilibrium_work_len(c.count("n_elements"), c.count("n_species"));
            let value = f64::from(u32::try_from(len).expect("work length fits u32"));
            Ok(vec![("value".into(), T::from_f64(value))])
        }
        "element_totals" => {
            let elements = c.names("elements");
            let mut b = vec![T::ZERO; elements.len()];
            element_totals(&c.formula(), &c.list("n"), &mut b)?;
            Ok(elements
                .iter()
                .zip(b)
                .map(|(e, v)| (format!("b:{e}"), v))
                .collect())
        }
        "rocket_frozen" => Ok(rocket_outputs(rocket_frozen(
            &c.thermo::<T>(),
            &c.list("n"),
            &c.list("molar_mass"),
            c.num("t_c"),
            c.num("pc_pe"),
        )?)),
        _ => scalar_row(c),
    }
}
fn reports() -> &'static [(&'static str, &'static str, Report)] {
    static REPORTS: OnceLock<Vec<(&str, &str, Report)>> = OnceLock::new();
    REPORTS.get_or_init(|| {
        let mut out = Vec::new();
        for f in common::PLAN {
            out.push((f, "f64", common::replay::<f64, _>(f, row)));
        }
        for f in common::PLAN {
            out.push((f, "f32", common::replay::<f32, _>(f, row)));
        }
        out
    })
}
fn all_reports() -> Vec<(&'static str, &'static str, Report)> {
    let mut out = reports().to_vec();
    out.extend(report_extra::extra_reports());
    out
}
fn report_text() -> String {
    let lines: Vec<_> = all_reports().iter().map(|(f, t, r)| format!(
        "    {{\"function\": \"{f}\", \"type\": \"{t}\", \"rows\": {}, \"error_rows\": {}, \"x_rows\": {}, \"worst\": {:.3}}}",
        r.rows, r.error_rows, r.x_rows, r.worst,
    )).collect();
    format!("{{\n  \"functions\": [\n{}\n  ]\n}}\n", lines.join(",\n"))
}
#[test]
fn validation_report_matches() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("docs/validation-report.json");
    let text = report_text();
    if std::env::var("COMBUSTION_WRITE_REPORT").as_deref() == Ok("1") {
        fs::write(path, text).expect("write validation report");
    } else {
        let saved = fs::read_to_string(path).expect("read validation report");
        assert_eq!(text, saved);
    }
}
#[test]
fn counts_and_worst_errors_match_fixtures() {
    assert_eq!(reports().len(), 78);
    for (kind, fixture, total) in [("f64", "cases.tsv", 1258), ("f32", "cases_f32.tsv", 1245)] {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(fixture);
        let text = fs::read_to_string(path).expect("read fixture");
        let rows: Vec<Vec<&str>> = text
            .lines()
            .filter(|l| !l.starts_with('#'))
            .skip(1)
            .map(|l| l.split('\t').collect())
            .collect();
        let mut sum = 0;
        for (function, _, r) in reports().iter().filter(|(_, t, _)| *t == kind) {
            let selected: Vec<_> = rows.iter().filter(|row| row[0] == *function).collect();
            assert_eq!(r.rows, selected.len(), "{function} {kind}");
            let errors = selected.iter().filter(|row| row[5] != "-").count();
            let xs = selected.iter().filter(|row| row[11] != "-").count();
            assert_eq!((r.error_rows, r.x_rows), (errors, xs));
            let max_k = selected
                .iter()
                .filter(|row| row[5] == "-")
                .map(|row| row[10].parse::<f64>().expect("fixture k"))
                .fold(0.0, f64::max);
            assert!(
                r.worst.is_finite() && r.worst <= max_k,
                "{function} {kind}: {r:?}"
            );
            sum += r.rows;
        }
        assert_eq!(sum, total);
    }
}
