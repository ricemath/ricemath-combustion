//! Regression checks for the repaired independent-verification evidence.
use std::{collections::BTreeMap, fs, path::Path};

#[test]
fn fresh_inventory_has_each_added_function_in_both_precisions() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let points = fs::read_to_string(root.join("tests/sverif/generated/fresh_points.tsv")).unwrap();
    let mut counts = BTreeMap::new();
    for row in points.lines().filter(|row| !row.starts_with('#')).skip(1) {
        let cells: Vec<_> = row.split('\t').collect();
        *counts.entry((cells[0], cells[1])).or_insert(0) += 1;
    }
    for name in [
        "solve_dense",
        "element_totals",
        "stoichiometric_ratio",
        "thrust_coefficient",
        "pressure_ratio_from_mach",
        "mach_from_area_ratio",
        "frozen_gamma",
        "frozen_sound_speed",
        "equilibrium_tp",
        "equilibrium_hp",
        "equilibrium_sp",
        "nasa7_properties",
        "nasa9_properties",
    ] {
        for typ in ["f64", "f32"] {
            assert!(
                (3..=6).contains(counts.get(&(name, typ)).unwrap_or(&0)),
                "{name} {typ}"
            );
        }
    }
}

#[test]
fn every_unproved_statement_has_a_followup_disposition() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/sverif").is_dir() {
        println!("SVERIF document audit skipped: docs/sverif is absent from this package");
        return;
    }
    let report = fs::read_to_string(root.join("docs/sverif/report.md")).unwrap();
    let followups = fs::read_to_string(root.join("docs/sverif/followups.md")).unwrap();
    for row in report.lines().filter(|row| row.starts_with("| D")) {
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        if matches!(cells[2], "SKIPPED" | "no") {
            let prefix = format!("| {} |", cells[1]);
            let disposition = followups
                .lines()
                .find(|line| line.starts_with(&prefix))
                .unwrap_or_else(|| panic!("{} lacks a disposition", cells[1]));
            let fields: Vec<_> = disposition.split('|').map(str::trim).collect();
            assert!(matches!(fields[2], "repaired" | "open"), "{disposition}");
            assert!(fields[3].len() > 40, "{disposition}");
        }
    }
    assert!(followups.contains("F1"));
}
