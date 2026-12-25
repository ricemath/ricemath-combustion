//! Coverage of the COBOL folder: every double form with an uncertainty in the C header has a
//! copybook group and a replay branch in `cobol/test/check_uncertain.cob`.
//! A copy of the folder without one of the functions makes this test fail and name it.

use std::fs;
use std::path::PathBuf;

/// Names in the C header that COBOL does not take, each with its reason.
const EXCEPTIONS: &[(&str, &str)] = &[(
    "*_f32",
    "single precision: COBOL has COMP-2 (double) only, the double form is in the folder",
)];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Names `<name>` of every `rm_combustion_<name>_propagate(` in the header text.
fn header_names(header: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in header.split("rm_combustion_").skip(1) {
        if let Some(end) = part.find("_propagate(") {
            let name = &part[..end];
            if name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            {
                out.push(name.to_string());
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

fn is_excepted(name: &str) -> bool {
    EXCEPTIONS
        .iter()
        .any(|(pat, _)| match pat.strip_prefix('*') {
            Some(suffix) => name.ends_with(suffix),
            None => name == *pat,
        })
}

/// Names from the header that have no copybook group or no replay branch.
fn missing(header: &str, copybook: &str, test_src: &str) -> Vec<String> {
    header_names(header)
        .into_iter()
        .filter(|n| !is_excepted(n))
        .filter(|n| {
            let group = format!("RM-{}-U.", n.to_uppercase().replace('_', "-"));
            let branch = format!("WHEN \"{n}\"");
            !(copybook.contains(&group) && test_src.contains(&branch))
        })
        .collect()
}

#[test]
fn cobol_folder_has_every_uncertain_double_form() {
    let header = fs::read_to_string(root().join("capi/include/ricemath_combustion_uncertain.h"))
        .expect("read the C uncertain header");
    let copybook = fs::read_to_string(root().join("cobol/copybooks/ricemath-uncertain.cpy"))
        .expect("read the COBOL copybook");
    let test_src = fs::read_to_string(root().join("cobol/test/check_uncertain.cob"))
        .expect("read the COBOL uncertain test");
    let gaps = missing(&header, &copybook, &test_src);
    assert!(
        gaps.is_empty(),
        "COBOL folder lacks the uncertain form of: {gaps:?}"
    );
    assert!(
        header_names(&header).len() > 20,
        "the header scan found too few names"
    );
}

#[test]
fn a_folder_without_falloff_sri_names_it() {
    let header = fs::read_to_string(root().join("capi/include/ricemath_combustion_uncertain.h"))
        .expect("read the C uncertain header");
    let copybook = fs::read_to_string(root().join("cobol/copybooks/ricemath-uncertain.cpy"))
        .expect("read the COBOL copybook");
    let test_src = fs::read_to_string(root().join("cobol/test/check_uncertain.cob"))
        .expect("read the COBOL uncertain test");
    let copy_without = test_src.replace("WHEN \"falloff_rate_sri\"", "WHEN \"removed\"");
    let gaps = missing(&header, &copybook, &copy_without);
    assert_eq!(gaps, vec!["falloff_rate_sri".to_string()]);
}
