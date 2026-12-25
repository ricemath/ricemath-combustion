//! Given the function sections of `docs/pages/functions.md`, when compared with
//! `docs/validation-report.json`, then each function is in the report or in `NOT_IN_REPORT`.
use std::{collections::BTreeSet, fs, path::PathBuf};

/// Documented functions with no reference rows, each with the reason. A function here must not
/// be in the report. A function with a reference error outside its tolerance goes here with the
/// words "open fault" and the numbers (none today).
const NOT_IN_REPORT: [(&str, &str); 6] = [
    (
        "System::new",
        "constructor of a checked container; only input checks, no reference rows",
    ),
    (
        "Options::validate",
        "input check of the options; only error-name tests, no reference rows",
    ),
    (
        "equilibrium_condensed_work_len",
        "buffer size helper; checked by its own size test",
    ),
    (
        "equilibrium_ions_work_len",
        "buffer size helper; checked by its own size test",
    ),
    (
        "equilibrium_newton_work_len",
        "buffer size helper; checked by its own size test",
    ),
    (
        "equilibrium_derivatives_work_len",
        "buffer size helper; checked by its own size test",
    ),
];

fn read(path: &str) -> String {
    fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path)).expect("read file")
}

/// The report name of a documented function (`Nasa7::new` is `nasa7_new` in the report).
fn report_name(heading: &str) -> String {
    match heading.split_once("::") {
        Some((ty, f)) if ty.starts_with("Nasa") => format!("{}_{f}", ty.to_lowercase()),
        _ => heading.to_string(),
    }
}

fn documented() -> Vec<String> {
    read("docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|h| h.trim().trim_matches('`').to_string())
        .collect()
}

fn reported() -> BTreeSet<String> {
    read("docs/validation-report.json")
        .split("\"function\": \"")
        .skip(1)
        .filter_map(|s| s.split('"').next().map(str::to_string))
        .collect()
}

#[test]
fn each_documented_function_is_reported_or_listed() {
    let report = reported();
    let listed: BTreeSet<_> = NOT_IN_REPORT.iter().map(|(n, _)| *n).collect();
    let docs = documented();
    assert!(
        docs.len() >= 40,
        "found {} documented functions",
        docs.len()
    );
    for name in &docs {
        assert!(
            report.contains(&report_name(name)) != listed.contains(name.as_str()),
            "{name}: must be in the report or in NOT_IN_REPORT, not both and not neither"
        );
    }
}

#[test]
fn not_in_report_names_are_documented_and_have_reasons() {
    let docs = documented();
    for (name, reason) in NOT_IN_REPORT {
        assert!(docs.iter().any(|d| d == name), "{name} is not documented");
        assert!(reason.len() >= 10, "{name}: reason too short");
        assert!(
            !reported().contains(&report_name(name)),
            "{name} is in the report too"
        );
    }
}

#[test]
fn every_report_function_has_an_f64_entry() {
    let text = read("docs/validation-report.json");
    for name in reported() {
        assert!(
            text.contains(&format!("\"function\": \"{name}\", \"type\": \"f64\"")),
            "{name}: no f64 entry"
        );
    }
}
