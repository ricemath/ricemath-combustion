//! The function reference names the uncertain form of each function in scope. It reads
//! `docs/uncertainty-scope.md`, which the crate package does not hold.

// Given the function reference, when each function in scope is read, then it names the uncertain
// form, the warnings and the unavailable outputs.
#[test]
fn functions_page_names_uncertain_form() {
    let page = include_str!("../docs/pages/functions.md");
    let scope = include_str!("../docs/uncertainty-scope.md");
    for line in scope.lines().filter(|l| l.starts_with("| `")) {
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        let (name, kind) = (cells[1].trim_matches('`'), cells[3]);
        if kind != "in scope" && kind != "not in scope" {
            continue;
        }
        let head = format!("### {name}\n");
        let Some(start) = page.find(&head) else {
            continue;
        };
        let body = &page[start + head.len()..];
        let body = &body[..body.find("\n### ").unwrap_or(body.len())];
        let line = body
            .lines()
            .find(|l| l.starts_with("**With uncertainty:**"));
        let line = line.unwrap_or_else(|| panic!("no uncertainty line for {name}"));
        if kind == "in scope" {
            assert!(
                line.contains(&format!("{name}_u")),
                "{name}: the uncertain form"
            );
            assert!(line.contains("Warning:"), "{name}: warnings");
            assert!(line.contains("Unavailable:"), "{name}: unavailable outputs");
        } else {
            assert!(line.contains("plain numbers only"), "{name}: plain only");
        }
    }
}
