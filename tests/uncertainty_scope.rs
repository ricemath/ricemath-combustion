//! Checks `docs/uncertainty-scope.md` against the public functions of `src/`.
//! The page is written by `tools/oracle/gen_uncertainty_scope.py`.

use std::fs;

/// Names of the `pub fn` items at column 0 of `src/*.rs`.
fn public_names() -> Result<Vec<String>, std::io::Error> {
    let mut names = Vec::new();
    for entry in fs::read_dir("src")?.filter_map(Result::ok) {
        let path = entry.path();
        if path.extension().is_none_or(|x| x != "rs") {
            continue;
        }
        for line in fs::read_to_string(&path)?.lines() {
            let rest = line
                .strip_prefix("pub fn ")
                .or_else(|| line.strip_prefix("pub const fn "));
            if let Some(rest) = rest {
                names.push(rest.split(['<', '(']).next().unwrap_or("").to_string());
            }
        }
    }
    names.sort();
    Ok(names)
}

#[test]
fn each_public_function_is_in_the_scope_table() -> Result<(), std::io::Error> {
    // Given the page, when compared with the public functions of src/, then each function has a
    // row that says "in scope" or "not in scope" with a reason.
    let doc = fs::read_to_string("docs/uncertainty-scope.md")?;
    let names = public_names()?;
    assert!(names.len() > 40, "too few functions found: {}", names.len());
    for name in names {
        let prefix = format!("| `{name}` | ");
        let row = doc.lines().find(|l| {
            l.starts_with(&prefix) && (l.contains("| in scope |") || l.contains("| not in scope |"))
        });
        let row = row.unwrap_or_else(|| panic!("no scope row for {name}"));
        let reason = row.rsplit('|').nth(1).unwrap_or("").trim();
        assert!(!reason.is_empty(), "no reason or limits for {name}");
    }
    Ok(())
}

#[test]
fn each_function_in_scope_has_a_seam_row_or_a_no_seam_note() -> Result<(), std::io::Error> {
    // Given the page, when read, then each function in scope has a seam row or is named as
    // having no seam, and each seam row has a result.
    let doc = fs::read_to_string("docs/uncertainty-scope.md")?;
    let seam_part = doc.split("## Seams").nth(1).unwrap_or("");
    for line in doc.lines().filter(|l| l.contains("| in scope |")) {
        let name = line.split('`').nth(1).unwrap_or("");
        assert!(
            seam_part.contains(&format!("`{name}`")),
            "no seam text for {name}"
        );
    }
    for line in seam_part.lines().filter(|l| l.starts_with("| `")) {
        assert!(
            line.contains("| corner") || line.contains("| jump"),
            "no result: {line}"
        );
    }
    Ok(())
}
