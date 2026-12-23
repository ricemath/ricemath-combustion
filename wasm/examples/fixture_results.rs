//! Native replay of every fixture row through the numbered `call`.
//!
//! Stdout: one `R` line per row (tab separated: type, function, case, arguments, results, status,
//! detail field), then `END <count>`. Numbers are 16 hex digits of `to_bits`, joined by commas
//! (`-` for none). The status is the C error kind (0, 1 to 5, or 100); the detail is the name of
//! the input field or `-`. A row without an error must give `Ok`; a row with an error must give
//! the error of its column; a `BadCall` is a failure (stderr, exit 1).

use core::fmt::Write as _;
use std::io::Write as _;
use std::process::ExitCode;

use ricemath_combustion::equilibrium_derivatives::equilibrium_derivatives_work_len;
use ricemath_combustion::{Error, Options, equilibrium_work_len};
use ricemath_combustion_wasm::{FUNCTION_NAMES, Fault, call};

const SPECIES: &str = include_str!("../../tests/fixtures/species.tsv");
const FILES: [(&str, &str); 16] = [
    (
        "f32",
        include_str!("../../tests/data/reflected_shock_f32.tsv"),
    ),
    (
        "f64",
        include_str!("../../tests/data/equilibrium_newton.tsv"),
    ),
    (
        "f64",
        include_str!("../../tests/data/equilibrium_derivatives.tsv"),
    ),
    ("f64", include_str!("../../tests/data/reflected_shock.tsv")),
    ("f64", include_str!("../../tests/fixtures/cases.tsv")),
    ("f32", include_str!("../../tests/fixtures/cases_f32.tsv")),
    ("f64", include_str!("../../tests/data/cjdetonation.tsv")),
    ("f32", include_str!("../../tests/data/cjdetonation_f32.tsv")),
    ("f64", include_str!("../../tests/data/flameloss.tsv")),
    ("f32", include_str!("../../tests/data/flameloss_f32.tsv")),
    ("f64", include_str!("../../tests/data/kinetics.tsv")),
    ("f32", include_str!("../../tests/data/kinetics_f32.tsv")),
    ("f64", include_str!("../../tests/data/normalshock.tsv")),
    ("f32", include_str!("../../tests/data/normalshock_f32.tsv")),
    ("f64", include_str!("../../tests/data/rxthermo.tsv")),
    ("f32", include_str!("../../tests/data/rxthermo_f32.tsv")),
];

/// The argument layout of each function, in the order of the numbered record.
fn layout(function: &str) -> Option<&'static str> {
    Some(match function {
        "equilibrium_work_len" => "C:n_elements C:n_species",
        "solve_dense" => "C:size L:a E:b",
        "mixture_cp_r" | "mixture_h_r" | "mixture_u_r" | "frozen_gamma" => "T L:n N:t",
        "mixture_s_r" => "T L:n N:t N:p_ratio",
        "temperature_from_enthalpy" => "T L:n N:h_r",
        "temperature_from_entropy" => "T L:n N:s_r N:p_ratio",
        "equilibrium_tp" => "S N:t N:p_ratio O Z:n E:work",
        "equilibrium_hp" => "S N:h_r N:p_ratio O Z:n E:work",
        "equilibrium_sp" => "S N:s_r N:p_ratio O Z:n E:work",
        "flame_temperature_hp" | "flame_temperature_uv" => "T L:reactants N:t_reactants E:products",
        "explosion_pressure_ratio" => "L:reactants N:t_reactants L:products N:t_products",
        "flame_temperature_hp_loss" => "T L:reactants N:t_reactants L:products N:heat_loss_r",
        "preheat_temperature_hp" => "T L:reactants L:products N:t_flame",
        "cj_detonation" => "N:gamma N:q_rt",
        "element_totals" => "F L:n Y",
        "stoichiometric_ratio" => "L:valence L:fuel E:oxidizer",
        "equivalence_ratio" => "L:valence L:fuel L:oxidizer N:ratio",
        "reaction_h_r" | "reaction_ln_kp" | "reaction_s_r" | "reaction_cp_r" => "T L:nu N:t",
        "reaction_ln_kc" => "T L:nu N:t N:p_ref",
        "arrhenius_rate" => "N:a N:b N:ea_r N:t",
        "reverse_rate_constant" => "N:kf N:ln_kc",
        "rate_of_progress" => "N:kf N:kr L:conc E:nu",
        "frozen_sound_speed" => "T L:n L:molar_mass N:t",
        "rocket_frozen" => "T L:n L:molar_mass N:t_c N:pc_pe",
        "characteristic_velocity" => "N:gamma N:r_specific N:t_c",
        "thrust_coefficient" => "N:gamma N:pe_pc N:pa_pc N:area_ratio",
        "exhaust_velocity" => "N:gamma N:r_specific N:t_c N:pe_pc",
        "area_ratio_from_mach"
        | "pressure_ratio_from_mach"
        | "normal_shock"
        | "reflected_shock" => "N:gamma N:mach",
        "mach_from_area_ratio" => "N:gamma N:area_ratio N:supersonic",
        "mach_from_shock_pressure_ratio" => "N:gamma N:p2_p1",
        "equilibrium_newton_tp" | "equilibrium_derivatives" => "S N:t N:p_ratio O Z:n D:work",
        "equilibrium_newton_hp" => "S N:h_r N:p_ratio N:t_start O Z:n D:work",
        "equilibrium_newton_sp" => "S N:s_r N:p_ratio N:t_start O Z:n D:work",
        "rocket_shifting" => "S L:molar_mass N:h_r N:pc_ratio N:pc_pe O Z:n E:work",
        _ => return None,
    })
}

/// A species of `species.tsv`: name, the 17 record values, the formula.
type Species = (String, Vec<f64>, Vec<(String, f64)>);

/// One fixture row: its function, case label, variant, error column and named inputs.
struct Row {
    function: String,
    case: String,
    variant: String,
    error: String,
    inputs: Vec<(String, String)>,
}

fn num(text: &str) -> Result<f64, String> {
    text.parse()
        .map_err(|e| format!("bad number {text:?}: {e}"))
}

fn list(text: &str) -> Result<Vec<f64>, String> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    text.split(',').map(num).collect()
}

fn count(value: usize) -> Result<f64, String> {
    Ok(f64::from(u32::try_from(value).map_err(|e| e.to_string())?))
}

impl Row {
    fn text(&self, key: &str) -> Result<&str, String> {
        let found = self.inputs.iter().find(|(k, _)| k == key);
        found
            .map(|(_, v)| v.as_str())
            .ok_or_else(|| format!("{} {}: no input {key}", self.function, self.case))
    }

    fn names(&self, key: &str) -> Result<Vec<&str>, String> {
        Ok(self.text(key)?.split(',').collect())
    }

    /// The caller-given species record: `t_low t_mid t_high low[7] high[7]` for each species.
    fn thermo(&self, table: &[Species]) -> Result<Vec<f64>, String> {
        let mut slots = Vec::new();
        for name in self.names("species")? {
            let species = table
                .iter()
                .find(|s| s.0 == name)
                .ok_or(format!("no species {name}"))?;
            slots.extend(species.1.iter());
        }
        Ok(slots)
    }

    /// The formula matrix, one row for each element.
    fn formula(&self, table: &[Species]) -> Result<Vec<f64>, String> {
        let species = self.names("species")?;
        let mut out = Vec::new();
        for element in self.names("elements")? {
            for name in &species {
                let s = table
                    .iter()
                    .find(|s| s.0 == *name)
                    .ok_or(format!("no species {name}"))?;
                out.push(
                    s.2.iter()
                        .find(|(e, _)| e == element)
                        .map_or(0.0, |(_, k)| *k),
                );
            }
        }
        Ok(out)
    }

    /// The argument record of the row. The variants cut a list or change the options.
    fn args(&self, layout: &str, table: &[Species], f32_file: bool) -> Result<Vec<f64>, String> {
        let mut out = Vec::new();
        let species = self.names("species").map_or(0, |v| v.len());
        let elements = self.names("elements").map_or(0, |v| v.len());
        let mut formula = if self.inputs.iter().any(|(k, _)| k == "elements") {
            self.formula(table)?
        } else {
            Vec::new()
        };
        if self.variant == "short_formula" {
            formula.pop();
        }
        let with_count = |out: &mut Vec<f64>, v: &[f64]| -> Result<(), String> {
            out.push(count(v.len())?);
            out.extend(v);
            Ok(())
        };
        for token in layout.split(' ') {
            let (kind, key) = token.split_once(':').unwrap_or((token, ""));
            match kind {
                "T" | "S" => {
                    out.push(count(species)?);
                    out.extend(self.thermo(table)?);
                    if kind == "S" {
                        with_count(&mut out, &formula)?;
                        with_count(&mut out, &list(self.text("b")?)?)?;
                    }
                }
                "F" => with_count(&mut out, &formula)?,
                "L" => with_count(&mut out, &list(self.text(key)?)?)?,
                "E" if key == "work" => {
                    let len = equilibrium_work_len(elements, species)
                        - usize::from(self.variant == "short_work");
                    out.extend(vec![0.0; len]);
                }
                "D" => out.extend(vec![
                    0.0;
                    equilibrium_derivatives_work_len(elements, species)
                ]),
                "E" => out.extend(list(self.text(key)?)?),
                "Z" => with_count(
                    &mut out,
                    &vec![0.0; species - usize::from(self.variant == "short_n")],
                )?,
                "Y" => out.extend(vec![0.0; elements]),
                "N" | "C" => out.push(num(self.text(key)?)?),
                "O" => {
                    let (tol, max_iter) = if f32_file {
                        (
                            f64::from(Options::<f32>::default().tol),
                            Options::<f32>::default().max_iter,
                        )
                    } else {
                        (
                            Options::<f64>::default().tol,
                            Options::<f64>::default().max_iter,
                        )
                    };
                    out.push(tol);
                    out.push(f64::from(if self.variant == "max_iter_1" {
                        1
                    } else {
                        max_iter
                    }));
                }
                _ => return Err(format!("bad layout token {token}")),
            }
        }
        Ok(out)
    }
}

/// The species of `species.tsv`: name, the 17 record values, the formula.
fn read_species() -> Result<Vec<Species>, String> {
    let mut out = Vec::new();
    for line in SPECIES.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let (&name, &kind, &formula, &t, &coef) = (
            f.first().ok_or("row")?,
            f.get(1).ok_or("row")?,
            f.get(2).ok_or("row")?,
            f.get(4).ok_or("row")?,
            f.get(5).ok_or("row")?,
        );
        if kind != "nasa7" {
            continue;
        }
        let mut record = list(t)?;
        for part in coef.split('|') {
            record.extend(list(part)?);
        }
        let mut atoms = Vec::new();
        for p in formula.split(',') {
            let (e, k) = p.split_once(':').ok_or("element:count")?;
            atoms.push((e.to_string(), num(k)?));
        }
        out.push((name.to_string(), record, atoms));
    }
    Ok(out)
}

fn read_rows(text: &str) -> Result<Vec<Row>, String> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<&str> = lines.next().ok_or("no column line")?.split('\t').collect();
    let mut rows = Vec::new();
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let get = |name: &str| {
            columns
                .iter()
                .position(|c| *c == name)
                .and_then(|i| f.get(i))
                .copied()
        };
        let function = get("function").ok_or("no function")?.to_string();
        let mut inputs = Vec::new();
        let case = if let Some(text) = get("inputs") {
            for p in text.split(';') {
                let (k, v) = p.split_once('=').ok_or("key=value")?;
                inputs.push((k.to_string(), v.to_string()));
            }
            get("case").unwrap_or("-").to_string()
        } else {
            let (gamma, input) = (
                get("gamma").ok_or("gamma")?,
                get("input").or(get("mach")).ok_or("input")?,
            );
            let key = if function == "normal_shock" || function == "reflected_shock" {
                "mach"
            } else {
                "p2_p1"
            };
            inputs.push(("gamma".to_string(), gamma.to_string()));
            inputs.push((key.to_string(), input.to_string()));
            format!("{gamma}:{input}")
        };
        rows.push(Row {
            function,
            case,
            variant: get("variant").unwrap_or("-").to_string(),
            error: get("error").unwrap_or("-").to_string(),
            inputs,
        });
    }
    Ok(rows)
}

fn status_of(e: &Error) -> (u32, &'static str) {
    match *e {
        Error::InvalidInput { name, .. } => (1, name),
        Error::OutOfRange { name } => (2, name),
        Error::NoSolution { .. } => (3, "-"),
        Error::NoConvergence { .. } => (4, "-"),
        Error::Singular => (5, "-"),
        _ => (8, "-"),
    }
}

fn error_matches(want: &str, got: &Error) -> bool {
    // The normal-shock files name only the field.
    let bare = matches!(want, "gamma" | "mach" | "p2_p1");
    if let Some(w) = want.strip_prefix("InvalidInput:").or(bare.then_some(want)) {
        return matches!(got, Error::InvalidInput { name, .. } if *name == w);
    }
    if let Some(w) = want.strip_prefix("OutOfRange:") {
        return matches!(got, Error::OutOfRange { name } if *name == w);
    }
    matches!(
        (want, got),
        ("NoSolution", Error::NoSolution { .. })
            | ("NoConvergence", Error::NoConvergence { .. })
            | ("Singular", Error::Singular)
    )
}

fn hex(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".to_string();
    }
    let mut text = String::new();
    for (i, v) in values.iter().enumerate() {
        let _ = write!(
            text,
            "{}{:016x}",
            if i == 0 { "" } else { "," },
            v.to_bits()
        );
    }
    text
}

/// Functions that only the WebAssembly and Excel replays know; the other languages do not have them yet.
const WASM_ONLY: [&str; 6] = [
    "reflected_shock",
    "equilibrium_newton_tp",
    "equilibrium_newton_hp",
    "equilibrium_newton_sp",
    "equilibrium_derivatives",
    "equilibrium_sound_speed",
];

fn replay(out: &mut impl std::io::Write, all: bool) -> Result<usize, String> {
    let table = read_species()?;
    let mut total = 0;
    for (ty, text) in FILES {
        for row in read_rows(text)? {
            // The functions of the plan that the module does not have (NASA polynomials) are skipped.
            let Some(layout) = layout(&row.function) else {
                continue;
            };
            if !all && WASM_ONLY.contains(&row.function.as_str()) {
                continue;
            }
            let number = FUNCTION_NAMES
                .iter()
                .position(|n| n.to_bytes() == row.function.as_bytes())
                .ok_or("function number")?;
            let args = row.args(layout, &table, ty == "f32")?;
            let mut results = Vec::new();
            let number = u32::try_from(number).map_err(|e| e.to_string())?;
            let got = if ty == "f32" {
                call::<f32>(number, &args, &mut results)
            } else {
                call::<f64>(number, &args, &mut results)
            };
            let (status, detail) = match (&got, row.error.as_str()) {
                (Ok(()), "-") => (0, "-"),
                (Err(Fault::Core(e)), want) if want != "-" && error_matches(want, e) => {
                    status_of(e)
                }
                _ => {
                    return Err(format!(
                        "{ty} {} {} {} {:?}: expected {}, got {got:?}",
                        row.function, row.case, row.variant, row.inputs, row.error
                    ));
                }
            };
            writeln!(
                out,
                "R\t{ty}\t{}\t{}\t{}\t{}\t{status}\t{detail}",
                row.function,
                row.case,
                hex(&args),
                hex(&results)
            )
            .map_err(|e| e.to_string())?;
            total += 1;
        }
    }
    Ok(total)
}

fn main() -> ExitCode {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let all = std::env::args().any(|a| a == "--all");
    match replay(&mut out, all) {
        Ok(total) => match writeln!(out, "END {total}").and_then(|()| out.flush()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                let _ = writeln!(std::io::stderr().lock(), "fixture_results: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            let _ = writeln!(std::io::stderr().lock(), "fixture_results: {e}");
            ExitCode::FAILURE
        }
    }
}
