//! Checks that README.md, the crates.io page, starts with text for Rust users only.

use std::path::Path;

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
    let intro = README.split("\n\n").nth(2).unwrap();
    assert!(!intro.starts_with('#'));
    assert!(intro.contains("calculates"));
}

// Given README.md, when the headings are found, then they come in the order of the page plan.
#[test]
fn headings_are_in_order() {
    let mut previous = 0;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let start = position(heading);
        assert!(start > previous, "{heading} out of order");
        previous = start;
    }
    assert!(
        README[position("## Install")..position("## Quick start")]
            .contains("cargo add ricemath-combustion")
    );
}

// Given README.md, when its start is read, then the Languages line comes before Install.
#[test]
fn languages_line_comes_before_install() {
    let languages = README.find("**Languages:**").unwrap();
    assert!(languages < position("## Install"));
    assert!(!README.contains("## Other languages"));
}

// Given README.md, when it is searched, then it has dated release notes and the footer.
#[test]
fn has_release_notes_and_footer() {
    let notes = &README[position("## Release notes")..];
    assert!(notes.contains("(2026-12-07)") && notes.contains("(2026-12-08)"));
    for text in [
        "justanyone.com",
        "Copyright (c) 2026",
        "LICENSE-MIT",
        "LICENSE-APACHE",
    ] {
        assert!(README.contains(text), "missing {text}");
    }
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

// Given README.md and the crate root, when compared, then each function has a section with every part.
#[test]
fn each_function_has_a_full_section() {
    let lib = include_str!("../src/lib.rs");
    let functions = &README[position("## Functions")..position("## Errors")];
    let mut names = Vec::new();
    for block in lib.split("pub use ").skip(1) {
        let block = block.split(';').next().unwrap();
        let block = block.split("::").nth(1).unwrap_or(block);
        names.extend(
            block
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .filter(|w| w.contains('_') && w.chars().all(|c| !c.is_ascii_uppercase())),
        );
    }
    assert!(names.contains(&"solve_dense"));
    // Generated forms inherit the README section of their plain function.
    let generated = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated");
    let forms: Vec<String> = std::fs::read_dir(generated)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| std::fs::read_to_string(entry.path()).ok())
        .flat_map(|source| {
            source
                .lines()
                .filter_map(|line| line.strip_prefix("pub fn "))
                .filter_map(|line| line.split('(').next())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect();
    for name in names
        .into_iter()
        .filter(|name| !forms.iter().any(|f| f == name))
    {
        let start = functions
            .find(&format!("### `{name}`\n"))
            .unwrap_or_else(|| panic!("no section for {name}"));
        let section = functions[start..].split("\n### ").next().unwrap();
        let section = section.split("\n## ").next().unwrap();
        for part in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            assert!(section.contains(part), "{name} lacks {part}");
        }
    }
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
        "not yet published",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}
