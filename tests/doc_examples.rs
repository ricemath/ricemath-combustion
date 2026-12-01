//! Executable README examples and documentation acceptance checks.
use ricemath_combustion::Error;

// Given synthetic coefficients, when enthalpy is inverted, then temperature is recovered.
#[test]
fn readme_quick_start_block_1() -> Result<(), Error> {
    use ricemath_combustion::{Error, Nasa7, mixture_h_r, temperature_from_enthalpy};

    let c = [3.5, 5e-4, 0.0, 0.0, 0.0, -1200.0, 4.0];
    let species = [Nasa7::new(200.0_f64, 1000.0, 6000.0, c, c)?];
    let moles = [1.0];
    let target_temperature = 1800.0;
    let h_r = mixture_h_r(&species, &moles, target_temperature)?;
    let temperature = temperature_from_enthalpy(&species, &moles, h_r)?;
    assert!((temperature - target_temperature).abs() < 1e-9);
    Ok::<(), Error>(())
}

// Given root re-exports, when the index is read, then every free function has a row.
#[test]
fn readme_indexes_every_root_function() {
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    for export in root.split("pub use ").skip(1) {
        let statement = export.split(';').next().unwrap();
        let names = if let Some((_, names)) = statement.split_once('{') {
            names.trim_end_matches('}')
        } else {
            statement.rsplit("::").next().unwrap()
        };
        for name in names.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            if name.starts_with(|c: char| c.is_ascii_lowercase()) {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
}

// Given the README, when rendered in order, then its sections and example match the contract.
#[test]
fn readme_sections_and_rust_blocks_match() {
    let readme = include_str!("../README.md");
    let mut previous = 0;
    for heading in [
        "# ricemath-combustion\n",
        "## What you can compute",
        "## Install and compute a mixture temperature",
        "## Find a function",
        "## Handle errors and choose a float type",
        "## Check accuracy and validation",
        "## Citations and licence",
    ] {
        let position = readme.find(heading).unwrap();
        assert!(position >= previous, "section out of order: {heading}");
        previous = position;
    }
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1);
    let block = blocks.first().unwrap().split("```").next().unwrap();
    let source = include_str!("doc_examples.rs");
    let compact = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    assert!(compact(source).contains(&compact(block)), "example drift");
    assert_eq!(block.lines().count(), 10);
}

fn value<'a>(source: &'a str, key: &str) -> &'a str {
    source
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once('=')?;
            (name.trim() == key).then(|| value.trim())
        })
        .unwrap()
}

fn strings(value: &str) -> Vec<&str> {
    value
        .trim_matches(['[', ']'])
        .split(',')
        .map(|item| item.trim().trim_matches('"'))
        .filter(|s| !s.is_empty())
        .collect()
}

// Given package and repository metadata, when parsed, then search fields meet their limits.
#[test]
fn metadata_search_fields_meet_limits() {
    let cargo = include_str!("../Cargo.toml");
    let metadata = std::fs::read_to_string("docs/metadata.toml").unwrap();
    assert!(value(cargo, "description").trim_matches('"').len() <= 200);
    assert!(value(&metadata, "description").trim_matches('"').len() <= 350);
    for (source, key, limit) in [(cargo, "keywords", 5), (&metadata, "topics", 20)] {
        let entries = strings(value(source, key));
        assert!(!entries.is_empty() && entries.len() <= limit);
        assert!(entries.iter().all(|entry| {
            entry
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        }));
    }
    let categories = strings(value(cargo, "categories"));
    assert_ne!(categories.len(), 0);
    assert!(
        categories
            .iter()
            .all(|c| ["science", "mathematics", "no-std"].contains(c))
    );
    assert!((10..=20).contains(&strings(value(&metadata, "search_phrases")).len()));
}

// Given the first four guide pages, when read, then each has task sections and tested Rust.
#[test]
fn guide_pages_have_sections_and_matching_examples() {
    let source = include_str!("doc_examples.rs");
    let compact = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    for page in [
        "nasa-species-polynomials",
        "mixture-properties-and-temperature",
        "reaction-enthalpy-and-stoichiometry",
        "gas-phase-chemical-equilibrium",
    ] {
        let guide = std::fs::read_to_string(format!("docs/guide/{page}.md")).unwrap();
        assert!(guide.lines().count() <= 70, "page too long: {page}");
        for section in ["## Compute", "## Inputs", "## Handle errors", "## Accuracy", "## Pitfalls", "## Related"] {
            assert!(guide.contains(section), "missing {section}: {page}");
        }
        let blocks: Vec<_> = guide.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1, "expected one complete example: {page}");
        for block in blocks {
            let body = block.split("```").next().unwrap();
            assert!(compact(source).contains(&compact(body)), "example drift: {page}");
        }
    }
}
