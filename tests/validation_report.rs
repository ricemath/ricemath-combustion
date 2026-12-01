//! Crate-root API coverage and reproducible replay reports.
mod common;
use common::{Case, Report};
use ricemath_combustion::{
    Error, Float, Nasa7, Nasa9, Options, System, Thermo, area_ratio_from_mach,
    characteristic_velocity, element_totals, equilibrium_hp, equilibrium_sp, equilibrium_tp,
    equilibrium_work_len, equivalence_ratio, exhaust_velocity, explosion_pressure_ratio,
    flame_temperature_hp, flame_temperature_uv, frozen_gamma, frozen_sound_speed,
    mach_from_area_ratio, mixture_cp_r, mixture_h_r, mixture_s_r, mixture_u_r,
    pressure_ratio_from_mach, reaction_h_r, reaction_ln_kp, rocket_frozen, rocket_shifting,
    solve_dense, stoichiometric_ratio, temperature_from_enthalpy, temperature_from_entropy,
    thrust_coefficient,
};
use std::{fs, path::PathBuf, sync::OnceLock};
fn nasa7_row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let sp: Nasa7<T> = common::nasa7(common::raw(c.text("species")));
    let t = c.num::<T>("t");
    let v = match c.function.as_str() {
        "nasa7_cp_r" => sp.cp_r(t)?,
        "nasa7_h_rt" => sp.h_rt(t)?,
        "nasa7_s_r" => sp.s_r(t)?,
        _ => sp.g_rt(t)?,
    };
    Ok(vec![("value".to_string(), v)])
}
fn nasa7_new_row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let r = common::raw(c.text("species"));
    let mut t: Vec<T> = r.t.iter().map(|&v| T::from_f64(v)).collect();
    let mut low = [T::ZERO; 7];
    let mut high = [T::ZERO; 7];
    for (x, &y) in low.iter_mut().zip(&r.coef[0]) {
        *x = T::from_f64(y);
    }
    for (x, &y) in high.iter_mut().zip(&r.coef[1]) {
        *x = T::from_f64(y);
    }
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
    let coefficients = r
        .coef
        .iter()
        .map(|row| {
            let mut a = [T::ZERO; 9];
            for (x, &y) in a.iter_mut().zip(row) {
                *x = T::from_f64(y);
            }
            a
        })
        .collect();
    (bounds, coefficients)
}
fn nasa9<T: Float>(r: &common::Raw) -> Result<Nasa9<T>, Error> {
    let (bounds, coefficients) = data(r);
    Nasa9::new(&bounds, &coefficients)
}
fn nasa9_row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let sp: Nasa9<T> = nasa9(common::raw(c.text("species")))?;
    let t = c.num::<T>("t");
    let v = match c.function.as_str() {
        "nasa9_cp_r" => sp.cp_r(t)?,
        "nasa9_h_rt" => sp.h_rt(t)?,
        "nasa9_s_r" => sp.s_r(t)?,
        _ => sp.g_rt(t)?,
    };
    Ok(vec![("value".to_string(), v)])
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
    Ok(b.iter()
        .enumerate()
        .map(|(i, &v)| (format!("x:{i}"), v))
        .collect())
}
fn mixture_row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let sp: Vec<Nasa7<T>> = c.thermo();
    let n = c.list::<T>("n");
    let (key, v) = match c.function.as_str() {
        "mixture_cp_r" => ("value", mixture_cp_r(&sp, &n, c.num("t"))?),
        "mixture_h_r" => ("value", mixture_h_r(&sp, &n, c.num("t"))?),
        "mixture_s_r" => ("value", mixture_s_r(&sp, &n, c.num("t"), c.num("p_ratio"))?),
        "temperature_from_enthalpy" => ("t", temperature_from_enthalpy(&sp, &n, c.num("h_r"))?),
        _ => (
            "t",
            temperature_from_entropy(&sp, &n, c.num("s_r"), c.num("p_ratio"))?,
        ),
    };
    Ok(vec![(key.to_string(), v)])
}
fn reaction_row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    if c.function == "element_totals" {
        let elements = c.names("elements");
        let mut b = vec![T::ZERO; elements.len()];
        element_totals(&c.formula(), &c.list("n"), &mut b)?;
        return Ok(elements
            .iter()
            .zip(b)
            .map(|(e, v)| (format!("b:{e}"), v))
            .collect());
    }
    let value = if c.function == "stoichiometric_ratio" || c.function == "equivalence_ratio" {
        let (v, f, o) = (c.list("valence"), c.list("fuel"), c.list("oxidizer"));
        if c.function == "stoichiometric_ratio" {
            stoichiometric_ratio(&v, &f, &o)?
        } else {
            equivalence_ratio(&v, &f, &o, c.num("ratio"))?
        }
    } else {
        let sp: Vec<Nasa7<T>> = c.thermo();
        if c.function == "reaction_h_r" {
            reaction_h_r(&sp, &c.list("nu"), c.num("t"))?
        } else {
            reaction_ln_kp(&sp, &c.list("nu"), c.num("t"))?
        }
    };
    Ok(vec![("value".to_string(), value)])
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
    let (t, p) = (c.num("t"), c.num("p_ratio"));
    let result = equilibrium_tp(&system, t, p, &options, &mut n, &mut work)?;
    let mut out: Vec<(String, T)> = names
        .iter()
        .zip(&n)
        .map(|(name, &nj)| (format!("n:{name}"), nj))
        .collect();
    out.push(("n_total".to_string(), result.n_total));
    let _ = c.index;
    Ok(out)
}
fn hs_row<T: Float>(c: &Case, entropy: bool) -> Result<Vec<(String, T)>, Error> {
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
    let options = Options::default();
    let p = c.num("p_ratio");
    let r = if entropy {
        equilibrium_sp(&system, c.num("s_r"), p, &options, &mut n, &mut work)?
    } else {
        equilibrium_hp(&system, c.num("h_r"), p, &options, &mut n, &mut work)?
    };
    let mut out = vec![("t".to_string(), r.t)];
    out.extend(
        names
            .iter()
            .zip(&n)
            .map(|(name, &nj)| (format!("n:{name}"), nj)),
    );
    out.push(("n_total".to_string(), r.n_total));
    let _ = c.index;
    Ok(out)
}
fn flame_row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    if c.function == "explosion_pressure_ratio" {
        return Ok(vec![(
            "value".to_string(),
            explosion_pressure_ratio(
                &c.list::<T>("reactants"),
                c.num("t_reactants"),
                &c.list("products"),
                c.num("t_products"),
            )?,
        )]);
    }
    let sp: Vec<Nasa7<T>> = c.thermo();
    let (key, value) = match c.function.as_str() {
        "mixture_u_r" => ("value", mixture_u_r(&sp, &c.list("n"), c.num("t"))?),
        "flame_temperature_hp" => (
            "t",
            flame_temperature_hp(
                &sp,
                &c.list("reactants"),
                c.num("t_reactants"),
                &c.list("products"),
            )?,
        ),
        _ => (
            "t",
            flame_temperature_uv(
                &sp,
                &c.list("reactants"),
                c.num("t_reactants"),
                &c.list("products"),
            )?,
        ),
    };
    Ok(vec![(key.to_string(), value)])
}
fn frozen_row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let sp = c.thermo::<T>();
    let n = c.list("n");
    if c.function == "frozen_gamma" {
        return Ok(vec![("value".into(), frozen_gamma(&sp, &n, c.num("t"))?)]);
    }
    let mass = c.list("molar_mass");
    if c.function == "frozen_sound_speed" {
        return Ok(vec![(
            "value".into(),
            frozen_sound_speed(&sp, &n, &mass, c.num("t"))?,
        )]);
    }
    let r = rocket_frozen(&sp, &n, &mass, c.num("t_c"), c.num("pc_pe"))?;
    Ok([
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
    .collect())
}
fn shifting_row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    let thermo = c.thermo::<T>();
    let formula = c.formula();
    let b = c.list("b");
    let system = System::new(&thermo, &formula, &b)?;
    let mut n = vec![T::ZERO; system.species()];
    let mut work = vec![T::ZERO; equilibrium_work_len(system.elements(), system.species())];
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
    Ok([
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
    .collect())
}
fn row<T: Float>(c: &Case) -> Result<Vec<(String, T)>, Error> {
    match c.function.as_str() {
        "nasa7_new" => nasa7_new_row(c),
        "nasa9_new" => nasa9_new_row(c),
        f if f.starts_with("nasa7_") => nasa7_row(c),
        f if f.starts_with("nasa9_") => nasa9_row(c),
        "solve_dense" => dense_row(c),
        "mixture_cp_r"
        | "mixture_h_r"
        | "mixture_s_r"
        | "temperature_from_enthalpy"
        | "temperature_from_entropy" => mixture_row(c),
        "element_totals"
        | "stoichiometric_ratio"
        | "equivalence_ratio"
        | "reaction_h_r"
        | "reaction_ln_kp" => reaction_row(c),
        "equilibrium_tp" => tp_row(c),
        "equilibrium_hp" | "equilibrium_sp" => hs_row(c, c.function == "equilibrium_sp"),
        "mixture_u_r"
        | "flame_temperature_hp"
        | "flame_temperature_uv"
        | "explosion_pressure_ratio" => flame_row(c),
        "frozen_gamma" | "frozen_sound_speed" | "rocket_frozen" => frozen_row(c),
        "rocket_shifting" => shifting_row(c),
        f => {
            let value = match f {
                "equilibrium_work_len" => T::from_f64(f64::from(
                    u32::try_from(equilibrium_work_len(
                        c.count("n_elements"),
                        c.count("n_species"),
                    ))
                    .expect("work length fits u32"),
                )),
                "characteristic_velocity" => {
                    characteristic_velocity(c.num("gamma"), c.num("r_specific"), c.num("t_c"))?
                }
                "area_ratio_from_mach" => area_ratio_from_mach(c.num("gamma"), c.num("mach"))?,
                "pressure_ratio_from_mach" => {
                    pressure_ratio_from_mach(c.num("gamma"), c.num("mach"))?
                }
                "mach_from_area_ratio" => {
                    mach_from_area_ratio(c.num("gamma"), c.num("area_ratio"), c.flag("supersonic"))?
                }
                "exhaust_velocity" => exhaust_velocity(
                    c.num("gamma"),
                    c.num("r_specific"),
                    c.num("t_c"),
                    c.num("pe_pc"),
                )?,
                "thrust_coefficient" => thrust_coefficient(
                    c.num("gamma"),
                    c.num("pe_pc"),
                    c.num("pa_pc"),
                    c.num("area_ratio"),
                )?,
                other => panic!("unknown function {other}"),
            };
            Ok(vec![("value".into(), value)])
        }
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
fn report_text() -> String {
    let lines: Vec<_> = reports().iter().map(|(f, t, r)| format!(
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
        assert_eq!(
            text,
            fs::read_to_string(path).expect("read validation report")
        );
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
            assert_eq!(
                r.error_rows,
                selected.iter().filter(|row| row[5] != "-").count()
            );
            assert_eq!(
                r.x_rows,
                selected.iter().filter(|row| row[11] != "-").count()
            );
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
