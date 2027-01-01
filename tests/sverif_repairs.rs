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
    ] {
        for typ in ["f64", "f32"] {
            assert!(
                (3..=6).contains(counts.get(&(name, typ)).unwrap_or(&0)),
                "{name} {typ}"
            );
        }
    }
}
