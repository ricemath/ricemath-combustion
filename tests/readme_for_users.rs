//! Checks that README.md, the crates.io page, starts with text for Rust users only.

const README: &str = include_str!("../README.md");

fn position(heading: &str) -> usize {
    README
        .lines()
        .scan(0, |offset, line| {
            let start = *offset;
            *offset += line.len() + 1;
            Some((start, line))
        })
        .find_map(|(start, line)| (line == heading).then_some(start))
        .unwrap_or_else(|| panic!("missing heading {heading}"))
}

// Given README.md, when its first line is read, then it is the crate name only.
#[test]
fn first_line_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-combustion"));
}

// Given README.md, when the paragraph after the title is read, then it describes the calculations.
#[test]
fn introduction_describes_the_crate() {
    let intro = README.split("\n\n").nth(1).unwrap();
    assert!(!intro.starts_with('#'));
    assert!(intro.contains("calculates"));
}

// Given README.md, when the headings are found, then Install, Example and Citations come in this order.
#[test]
fn headings_are_in_order() {
    let install = position("## Install");
    let example = position("## Example");
    let citations = position("## Citations and licence");
    assert!(install < example && example < citations);
    assert!(README.contains("cargo add ricemath-combustion"));
    assert!(README[install..example].contains("cargo add ricemath-combustion"));
}

// Given README.md, when it is searched, then it has no text about the work on the repository.
#[test]
fn no_repository_work_text() {
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

// Given README.md, when Other languages exists, then it follows Example and each language has a header.
#[test]
fn other_languages_follow_the_example() {
    if !README.lines().any(|line| line == "## Other languages") {
        return;
    }
    let other = position("## Other languages");
    assert!(position("## Example") < other);
    let mut previous = other;
    for (header, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let start = position(header);
        assert!(start > previous, "{header} out of order");
        previous = start;
        let section = README[start..].split("\n### ").next().unwrap();
        let section = section.split("\n## ").next().unwrap();
        assert!(
            section.contains(&format!("]({document})")),
            "{header} has no link"
        );
        assert!(
            section.contains("Status: complete, not yet published.")
                || section.contains("Status: partial."),
            "{header} has no status"
        );
    }
}
