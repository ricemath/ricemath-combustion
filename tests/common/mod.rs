//! The fixture reader, the species table and the replay helper, shared by every test file
//! (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/cases.tsv` (f64) or
//! `cases_f32.tsv` (f32). The checks of the routes O, X and P are written in the header of
//! each fixture file and in the doc of [`replay`]. The helper collects every failed check and
//! panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs` proves
//! that the helper rejects wrong results.
//!
//! A function under test is a closure `|case| -> Result<Vec<(String, T)>, Error>`: it reads
//! the inputs of the row with the accessors of [`Case`], applies the change that the column
//! `variant` names (error rows), calls the function and returns its outputs by name (`value`,
//! `t`, `n:<species>`, `n_total`, `x:<i>`, `b:<element>`, or a field of `Rocket`).
//!
//! Every test file calls [`replay`], and [`replay`] uses every item of this module (it reads
//! the inputs of each row with every accessor), so no item here is unused in a test file
//! (lint standard v1 has no `allow`).
#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

use ricemath_combustion::{Error, Float, Nasa7};

/// The functions of the plan: both fixture files hold rows of each.
pub(crate) const PLAN: [&str; 39] = [
    "nasa7_cp_r",
    "nasa7_h_rt",
    "nasa7_s_r",
    "nasa7_g_rt",
    "nasa7_new",
    "solve_dense",
    "mixture_cp_r",
    "mixture_h_r",
    "mixture_s_r",
    "temperature_from_enthalpy",
    "temperature_from_entropy",
    "nasa9_cp_r",
    "nasa9_h_rt",
    "nasa9_s_r",
    "nasa9_g_rt",
    "nasa9_new",
    "element_totals",
    "stoichiometric_ratio",
    "equivalence_ratio",
    "reaction_h_r",
    "reaction_ln_kp",
    "equilibrium_tp",
    "equilibrium_work_len",
    "equilibrium_hp",
    "equilibrium_sp",
    "mixture_u_r",
    "flame_temperature_hp",
    "flame_temperature_uv",
    "explosion_pressure_ratio",
    "characteristic_velocity",
    "area_ratio_from_mach",
    "pressure_ratio_from_mach",
    "mach_from_area_ratio",
    "exhaust_velocity",
    "thrust_coefficient",
    "frozen_gamma",
    "frozen_sound_speed",
    "rocket_frozen",
    "rocket_shifting",
];

/// The path of a fixture file.
fn fixture(name: &str) -> PathBuf {
    [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect()
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// A comma list of numbers; an empty field gives an empty list.
fn list(field: &str) -> Vec<f64> {
    if field.is_empty() {
        return Vec::new();
    }
    field.split(',').map(num).collect()
}

/// One species of `tests/fixtures/species.tsv` (synthetic data, f64 coefficients).
#[derive(Clone, Debug)]
pub(crate) struct Raw {
    /// The species name.
    pub(crate) name: String,
    /// `nasa7` or `nasa9`.
    pub(crate) kind: String,
    /// The atoms of each element (`X`, `Y`, `Z`).
    pub(crate) formula: Vec<(String, f64)>,
    /// The molar mass in kg/mol.
    pub(crate) molar_mass: f64,
    /// The interval bounds in K (`nasa7`: `t_low, t_mid, t_high`).
    pub(crate) t: Vec<f64>,
    /// The coefficients of each interval (7 or 9 values).
    pub(crate) coef: Vec<Vec<f64>>,
}

/// Every species of `tests/fixtures/species.tsv` (read once).
pub(crate) fn species_table() -> &'static [Raw] {
    static TABLE: OnceLock<Vec<Raw>> = OnceLock::new();
    TABLE.get_or_init(read_species)
}

/// Reads `tests/fixtures/species.tsv`.
fn read_species() -> Vec<Raw> {
    let path = fixture("species.tsv");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let head = lines.next().expect("species.tsv: no column line");
    assert_eq!(head, "name\tkind\tformula\tmolar_mass\tt\tcoef");
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 6, "species.tsv: bad row {l:?}");
            let formula = f[2]
                .split(',')
                .map(|p| {
                    let (e, k) = p.split_once(':').expect("element:count");
                    (e.to_string(), num(k))
                })
                .collect();
            Raw {
                name: f[0].to_string(),
                kind: f[1].to_string(),
                formula,
                molar_mass: num(f[3]),
                t: list(f[4]),
                coef: f[5].split('|').map(list).collect(),
            }
        })
        .collect()
}

/// The species of that name.
pub(crate) fn raw(name: &str) -> &'static Raw {
    species_table()
        .iter()
        .find(|r| r.name == name)
        .unwrap_or_else(|| panic!("species.tsv: no species {name}"))
}

/// The NASA 7-term data of a species, rounded to `T` (exact for the f32 fixtures: the
/// generator rounds the same way).
pub(crate) fn nasa7<T: Float>(r: &Raw) -> Nasa7<T> {
    assert_eq!(r.kind, "nasa7", "{} is not a nasa7 species", r.name);
    let arr = |v: &[f64]| -> [T; 7] {
        let mut a = [T::ZERO; 7];
        for (x, &y) in a.iter_mut().zip(v) {
            *x = T::from_f64(y);
        }
        a
    };
    let t: Vec<T> = r.t.iter().map(|&v| T::from_f64(v)).collect();
    Nasa7::new(t[0], t[1], t[2], arr(&r.coef[0]), arr(&r.coef[1])).expect("valid nasa7 data")
}

/// One row of a fixture file.
#[derive(Clone, Debug)]
pub(crate) struct Case {
    /// Column `function`.
    pub(crate) function: String,
    /// Column `case`: the name of the case.
    pub(crate) label: String,
    /// Column `variant`: `-`, or the change of the inputs for an error row.
    pub(crate) variant: String,
    inputs: Vec<(String, String)>,
    /// Column `index`: the output that the row checks.
    pub(crate) index: String,
    /// Column `error`: `-` or the error that the row must give.
    pub(crate) error: String,
    /// Column `o`: the oracle value (NaN for an error row).
    pub(crate) o: f64,
    unit_eps: bool,
    scale: f64,
    k: f64,
    x: Option<f64>,
}

impl Case {
    /// The text of an input (panics when the row has no such input).
    pub(crate) fn text(&self, key: &str) -> &str {
        self.inputs.iter().find(|(k, _)| k == key).map_or_else(
            || panic!("{} {}: no input {key}", self.function, self.label),
            |(_, v)| v.as_str(),
        )
    }

    /// True when the row has the input.
    pub(crate) fn has(&self, key: &str) -> bool {
        self.inputs.iter().any(|(k, _)| k == key)
    }

    /// A numeric input in the type.
    pub(crate) fn num<T: Float>(&self, key: &str) -> T {
        T::from_f64(num(self.text(key)))
    }

    /// A list input in the type.
    pub(crate) fn list<T: Float>(&self, key: &str) -> Vec<T> {
        list(self.text(key)).into_iter().map(T::from_f64).collect()
    }

    /// An integer input (`size`, `n_elements`, `n_species`).
    pub(crate) fn count(&self, key: &str) -> usize {
        self.text(key).parse().expect("an integer input")
    }

    /// A 0/1 input (`supersonic`).
    pub(crate) fn flag(&self, key: &str) -> bool {
        self.text(key) == "1"
    }

    /// A list of names (`species`, `elements`).
    pub(crate) fn names(&self, key: &str) -> Vec<String> {
        self.text(key).split(',').map(str::to_string).collect()
    }

    /// The NASA 7-term data of the species of the input `species`.
    pub(crate) fn thermo<T: Float>(&self) -> Vec<Nasa7<T>> {
        self.names("species")
            .iter()
            .map(|n| nasa7::<T>(raw(n)))
            .collect()
    }

    /// The formula matrix of the inputs `elements` and `species`, row by row (one row for
    /// each element).
    pub(crate) fn formula<T: Float>(&self) -> Vec<T> {
        let species: Vec<&Raw> = self.names("species").iter().map(|n| raw(n)).collect();
        let mut out = Vec::new();
        for e in self.names("elements") {
            for s in &species {
                let k = s
                    .formula
                    .iter()
                    .find(|(x, _)| *x == e)
                    .map_or(0.0, |(_, k)| *k);
                out.push(T::from_f64(k));
            }
        }
        out
    }
}

/// The column names in the order of the reader.
const COLUMNS: [&str; 12] = [
    "function", "case", "variant", "inputs", "index", "error", "o", "o_dec", "unit", "scale", "k",
    "x",
];

/// Reads `tests/fixtures/cases.tsv` (f64) or `cases_f32.tsv` (f32), with the file checks.
fn read<T: Float>() -> (String, Vec<Case>) {
    let name = if T::MANTISSA_DIGITS == 53 {
        "cases.tsv"
    } else {
        "cases_f32.tsv"
    };
    let path = fixture(name);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<&str> = lines.next().expect("no column line").split('\t').collect();
    assert_eq!(columns, COLUMNS, "{name}: columns");
    let cases: Vec<Case> = lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), COLUMNS.len(), "{name}: bad row {l:?}");
            let inputs = f[3]
                .split(';')
                .map(|p| {
                    let (k, v) = p.split_once('=').expect("key=value");
                    (k.to_string(), v.to_string())
                })
                .collect();
            Case {
                function: f[0].to_string(),
                label: f[1].to_string(),
                variant: f[2].to_string(),
                inputs,
                index: f[4].to_string(),
                error: f[5].to_string(),
                o: num(f[6]),
                unit_eps: f[8] == "eps",
                scale: num(f[9]),
                k: num(f[10]),
                x: (f[11] != "-").then(|| num(f[11])),
            }
        })
        .collect();
    check_file(name, &cases);
    (name.to_string(), cases)
}

/// The file checks: every function of the plan has rows; value rows have a bound (`k` at
/// least 1, `scale` greater than 0, `o` finite); error rows have none; the accessors of
/// [`Case`] parse the inputs of every row.
fn check_file(name: &str, cases: &[Case]) {
    for function in PLAN {
        assert!(
            cases.iter().any(|c| c.function == function),
            "{name}: no rows of {function}"
        );
    }
    for c in cases {
        if c.error == "-" {
            assert!(
                c.k >= 1.0 && c.scale > 0.0 && c.o.is_finite() && c.index != "-",
                "{name}: {c:?}"
            );
        } else {
            assert!(
                c.o.is_nan() && c.k.is_nan() && c.x.is_none(),
                "{name}: {c:?}"
            );
        }
        check_inputs(name, c);
    }
}

/// Reads every input of a row with its accessor.
fn check_inputs(name: &str, c: &Case) {
    for (key, value) in &c.inputs {
        match key.as_str() {
            "species" => {
                let all7 = c.names(key).iter().all(|n| raw(n).kind == "nasa7");
                if all7 {
                    assert_eq!(c.thermo::<f64>().len(), c.names(key).len());
                }
                if c.has("molar_mass") && c.error == "-" {
                    let m = c.list::<f64>("molar_mass");
                    for (sp, v) in c.names(key).iter().zip(&m) {
                        let want = raw(sp).molar_mass;
                        assert!((v - want).abs() <= 1e-7 * want, "{name}: {c:?}");
                    }
                }
                if c.has("elements") && all7 {
                    let n = c.names("species").len() * c.names("elements").len();
                    assert_eq!(c.formula::<f64>().len(), n, "{name}: {c:?}");
                }
            }
            "elements" => {
                assert_ne!(c.names(key).len(), 0, "{name}: {c:?}");
            }
            "n_elements" | "n_species" | "size" => {
                assert!(c.count(key) < 100, "{name}: {c:?}");
            }
            "supersonic" => {
                assert!(c.flag(key) || value == "0", "{name}: {c:?}");
            }
            _ if value.contains(',') || value.is_empty() => {
                let _ = c.list::<f64>(key);
            }
            _ => {
                let _: f64 = c.num(key);
            }
        }
    }
}

/// True when `got` is the error that the column `error` names.
fn error_matches(want: &str, got: &Error) -> bool {
    if let Some(w) = want.strip_prefix("InvalidInput:") {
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

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error.
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest route O error, in units of `u * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}

/// Replays every row of `function` through `f(case)`.
///
/// - Column `error` not `-`: `f` must return that error.
/// - Route O: `|y - o| <= k * u * scale` with `y` the output named by the column `index`,
///   `u = EPSILON` of `T` for unit `eps` and `u = 1` for unit `tol`.
/// - Route X, where the row has an `x`: `|y - x| <= k * u * scale + |x - o|`.
pub(crate) fn replay<T, F>(function: &str, mut f: F) -> Report
where
    T: Float,
    F: FnMut(&Case) -> Result<Vec<(String, T)>, Error>,
{
    let (name, cases) = read::<T>();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for c in cases.iter().filter(|c| c.function == function) {
        report.rows += 1;
        let at = format!(
            "{name} {function} {} {} {:?} index={}",
            c.label, c.variant, c.inputs, c.index
        );
        let got = f(c);
        if c.error != "-" {
            report.error_rows += 1;
            if !got.as_ref().is_err_and(|e| error_matches(&c.error, e)) {
                failures.push(format!("{at}: expected {}, got {got:?}", c.error));
            }
            continue;
        }
        let out = match got {
            Ok(out) => out,
            Err(e) => {
                failures.push(format!("{at}: expected {:e}, got the error {e:?}", c.o));
                continue;
            }
        };
        let Some(y) = out
            .iter()
            .find(|(k, _)| *k == c.index)
            .map(|(_, v)| v.to_f64())
        else {
            failures.push(format!("{at}: no output {}", c.index));
            continue;
        };
        let u = if c.unit_eps { T::EPSILON.to_f64() } else { 1.0 };
        let bound = c.k * u * c.scale;
        report.worst = report.worst.max((y - c.o).abs() / (u * c.scale));
        if (y - c.o).abs() > bound || y.is_nan() {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {:e}, error {:e}, bound {bound:e}",
                c.o,
                (y - c.o).abs()
            ));
        }
        if let Some(x) = c.x {
            report.x_rows += 1;
            if (y - x).abs() > bound + (x - c.o).abs() {
                failures.push(format!("{at}: route X: got {y:e}, x {x:e}"));
            }
        }
    }
    assert!(report.rows > 0, "{name}: no rows of {function}");
    assert!(
        failures.is_empty(),
        "{name}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    eprintln!(
        "{name} {function}: rows {} error rows {} x rows {} worst {:.3}",
        report.rows, report.error_rows, report.x_rows, report.worst
    );
    report
}
