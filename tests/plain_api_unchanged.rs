//! Pins the plain (no uncertainty) calls. `tests/data/plain_api.txt` holds each public Rust
//! signature, each function of the C header and the result bits of each public scalar function at
//! three points, for `f64` and `f32`. To write the data again (only when a change is meant), run
//! from the repository root:
//!
//! `cargo test --offline --locked --test plain_api_write -- --ignored`
//!
//! This test never writes the data. A new function is allowed; a changed or missing one fails.

mod plain_api;

use std::collections::HashMap;

/// Key and value of a line. A signature has the key file and name; other lines have all fields
/// but the last one as key.
fn split(line: &str) -> (String, String) {
    let fields: Vec<&str> = line.split('\t').collect();
    let key_len = if fields.first() == Some(&"sig") {
        3
    } else if fields.first() == Some(&"c") {
        2
    } else {
        fields.len().saturating_sub(1)
    };
    let key = fields
        .iter()
        .take(key_len)
        .copied()
        .collect::<Vec<_>>()
        .join("\t");
    let value = fields
        .iter()
        .skip(key_len)
        .copied()
        .collect::<Vec<_>>()
        .join("\t");
    (key, value)
}

#[test]
fn plain_calls_are_unchanged() -> Result<(), Box<dyn core::error::Error>> {
    // Given the pinned data, when the sources and results are read again, then each pinned item is
    // present and equal; the failure names the function.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let pinned = std::fs::read_to_string(root.join("tests/data/plain_api.txt"))?;
    let current: HashMap<String, String> = plain_api::all_lines(root)?
        .iter()
        .map(|l| split(l))
        .collect();
    let mut bad = Vec::new();
    let mut count = 0_usize;
    for line in pinned.lines().filter(|l| !l.is_empty()) {
        count += 1;
        let (key, value) = split(line);
        match current.get(&key) {
            None => bad.push(format!("missing: {key}")),
            Some(now) if *now != value => {
                bad.push(format!("changed: {key}\n  pinned {value}\n  now    {now}"));
            }
            Some(_) => {}
        }
    }
    assert!(count > 100, "the data file is too short: {count} lines");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    Ok(())
}

#[test]
fn a_changed_item_is_found() {
    // Given two lines of one item, when split, then the keys are equal and the values differ.
    let (k1, v1) = split("res\tf64\tarrhenius_rate\t0\t3ff0000000000000");
    let (k2, v2) = split("res\tf64\tarrhenius_rate\t0\t4000000000000000");
    assert_eq!(k1, k2);
    assert_ne!(v1, v2);
    let (s1, _) = split("sig\tfalloff.rs\tfalloff_rate_troe\tpub fn a()");
    assert_eq!(s1, "sig\tfalloff.rs\tfalloff_rate_troe");
}
