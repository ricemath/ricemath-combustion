//! Regression checks for `tools/bibliography.py --check`: each failure on a small sample tree.

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[path = "../tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

static NEXT: AtomicUsize = AtomicUsize::new(0);

const SRC: &str =
    "pub fn alpha() {}\n\n/// Docs.\n///\n/// # See also\n/// None.\npub fn beta() {}\n";
const WORKS: &str = "[smith2000]\nkind = \"paper\"\nauthors = [\"Smith, A.\"]\ntitle = \"A title\"\nyear = 2000\nchecked = \"no\"\n";
const FUNCTIONS: &str = "[\"alpha\"]\nkind = \"definition\"\nmethod = \"docs/methods/sample.md#alpha\"\n\n[\"beta\"]\nkind = \"published\"\nmethod = \"docs/methods/sample.md#beta\"\nrefs = [ { work = \"smith2000\", locator = \"eq. 3\", read = \"direct\", role = \"formula\" } ]\n";
const METHODS: &str =
    "# Methods\n\n## alpha\n\nIt returns nothing.\n\n## beta\n\nIt returns nothing, by eq. 3.\n";

fn tool() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py")
}

fn run(root: &Path, flag: &str) -> Output {
    Command::new("python3")
        .arg("-I")
        .arg(tool())
        .arg(flag)
        .arg("--root")
        .arg(root)
        .output()
        .expect("run the bibliography tool")
}

fn put(root: &Path, path: &str, text: &str) {
    let full = root.join(path);
    fs::create_dir_all(full.parent().expect("parent folder")).expect("create folder");
    fs::write(full, text).expect("write file");
}

/// A sample tree that passes `--check` (made with `--write`).
fn sample() -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "combust-bibliography-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    put(&root, "src/sample.rs", SRC);
    put(&root, "docs/bibliography/works.toml", WORKS);
    put(&root, "docs/bibliography/functions.toml", FUNCTIONS);
    put(&root, "docs/bibliography/first-gaps.txt", "");
    put(&root, "docs/missing-citations.txt", "");
    put(&root, "docs/methods/sample.md", METHODS);
    assert!(run(&root, "--write").status.success());
    root
}

/// The text the check wrote to stderr after the change, and whether it failed.
fn failure(root: &Path) -> String {
    let output = run(root, "--check");
    assert_eq!(output.status.code(), Some(1), "the check must fail");
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn edit(root: &Path, path: &str, from: &str, to: &str) {
    let text = fs::read_to_string(root.join(path)).expect("read file");
    assert!(text.contains(from), "{from} not in {path}");
    fs::write(root.join(path), text.replace(from, to)).expect("write file");
}

#[test]
fn the_sample_passes_and_the_repository_passes() {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = sample();
    assert!(run(&root, "--check").status.success());
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
    // The joined lists are not in git: make them first, as the gate does.
    let parts = Command::new("python3")
        .args(["-I", "tools/parts.py", "--write"])
        .current_dir(repo)
        .output()
        .expect("run the parts tool");
    assert!(parts.status.success());
    let output = run(repo, "--check");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_new_function_without_an_entry_fails_and_is_named() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given a new public function with no entry, when the check runs, then it fails and names it.
    let root = sample();
    put(&root, "src/other.rs", "pub fn gamma() {}\n");
    let message = failure(&root);
    assert!(message.contains("gamma: no entry"), "{message}");
}

#[test]
fn an_incomplete_function_must_be_in_the_gap_list_and_the_first_list() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given a function whose only ref has read none, when it is not in the gap list, then fail.
    let root = sample();
    edit(
        &root,
        "docs/bibliography/functions.toml",
        "read = \"direct\"",
        "read = \"none\"",
    );
    edit(
        &root,
        "docs/bibliography/functions.toml",
        "locator = \"eq. 3\"",
        "locator = \"missing\"",
    );
    let message = failure(&root);
    assert!(
        message.contains("beta: not complete; add it to docs/missing-citations.txt"),
        "{message}"
    );
    // Given it is in the gap list but not in first-gaps.txt, then the check fails.
    put(
        &root,
        "docs/missing-citations.txt",
        "beta\tsource not read\n",
    );
    let message = failure(&root);
    assert!(
        message.contains("'beta' is not in docs/bibliography/first-gaps.txt"),
        "{message}"
    );
    // Given it is in both lists, then the check passes after --write.
    put(&root, "docs/bibliography/first-gaps.txt", "beta\n");
    assert!(run(&root, "--write").status.success());
    assert!(run(&root, "--check").status.success());
}

#[test]
fn a_complete_function_in_the_gap_list_fails() {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = sample();
    put(&root, "docs/missing-citations.txt", "alpha\tno reason\n");
    put(&root, "docs/bibliography/first-gaps.txt", "alpha\n");
    let message = failure(&root);
    assert!(
        message.contains("alpha: complete but in docs/missing-citations.txt"),
        "{message}"
    );
}

#[test]
fn a_gap_name_that_is_not_in_src_fails() {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = sample();
    put(&root, "docs/missing-citations.txt", "ghost\tnext part\n");
    put(&root, "docs/bibliography/first-gaps.txt", "ghost\n");
    let message = failure(&root);
    assert!(
        message.contains("'ghost' does not exist in src/"),
        "{message}"
    );
}

#[test]
fn a_ref_with_an_unknown_work_fails() {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = sample();
    edit(
        &root,
        "docs/bibliography/functions.toml",
        "work = \"smith2000\"",
        "work = \"nobody1\"",
    );
    let message = failure(&root);
    assert!(
        message.contains("work 'nobody1' that is not in works.toml"),
        "{message}"
    );
}

#[test]
fn a_via_ref_without_via_and_a_missing_heading_fail() {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = sample();
    edit(
        &root,
        "docs/bibliography/functions.toml",
        "read = \"direct\"",
        "read = \"via\"",
    );
    let message = failure(&root);
    assert!(message.contains("read = via; write via"), "{message}");
    edit(
        &root,
        "docs/bibliography/functions.toml",
        "read = \"via\"",
        "read = \"direct\"",
    );
    edit(&root, "docs/methods/sample.md", "## beta", "## other");
    let message = failure(&root);
    assert!(
        message.contains("beta: method heading missing"),
        "{message}"
    );
}

#[test]
fn a_direct_ref_without_a_locator_fails() {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = sample();
    edit(
        &root,
        "docs/bibliography/functions.toml",
        "locator = \"eq. 3\"",
        "locator = \"missing\"",
    );
    let message = failure(&root);
    assert!(message.contains("write its locator"), "{message}");
}

#[test]
fn a_made_file_is_written_and_not_compared_and_a_source_doc_is_compared() {
    if !tool_present("python3", "--version") {
        return;
    }
    let root = sample();
    fs::write(root.join("docs/bibliography/works.bib"), "stale\n").expect("write file");
    assert!(run(&root, "--check").status.success());
    let bib = fs::read_to_string(root.join("docs/bibliography/works.bib")).expect("read file");
    assert!(bib.contains("smith2000"), "{bib}");
    edit(&root, "src/sample.rs", "/// # References", "/// # Stale");
    let message = failure(&root);
    assert!(
        message.contains("sample.rs: differs from what --write gives"),
        "{message}"
    );
}
