//! Regression checks for the public-function documentation gate.

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// True when `python3` runs; otherwise prints the skip reason (these tests check repository tools only).
fn python_available() -> bool {
    let found = Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    if !found {
        eprintln!("skipped: python3 is not installed, and this test checks a repository tool");
    }
    found
}

fn check(source: &str) -> Output {
    let root = std::env::temp_dir().join(format!(
        "combust-fn-docs-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(root.join("src/nested")).expect("create test source directory");
    fs::write(root.join("src/nested/sample.rs"), source).expect("write test source");
    let output = Command::new("python3")
        .arg("-I")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py"))
        .arg(&root)
        .output()
        .expect("run documentation checker");
    fs::remove_dir_all(root).expect("remove test source directory");
    output
}

#[test]
fn missing_sections_fail_with_location_and_fenced_headings_do_not_count() {
    if !python_available() {
        return;
    }
    // Given an undocumented public function, when checked, then report every missing section.
    let output = check("pub fn missing() -> Result<(), Error> { Ok(()) }\n");
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8_lossy(&output.stdout);
    assert!(message.contains("src/nested/sample.rs:1"), "{message}");
    for section in ["Usage", "Examples", "See also", "Errors"] {
        assert!(message.contains(section), "{message}");
    }

    // Given headings inside a code fence, when checked, then they cannot satisfy sections.
    let output = check(
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn missing() {}",
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn result_returns_and_documented_methods_require_the_correct_sections() {
    if !python_available() {
        return;
    }
    // Given complete basic sections, when the return is Result, then Errors is also required.
    let docs =
        "/// # Usage\n/// Call it.\n/// # Examples\n/// Example.\n/// # See also\n/// Other.\n";
    let output = check(&format!(
        "{docs}#[must_use]\npub const fn value(\n x: Result<(), E>,\n) -> core::result::Result<(), E> {{ x }}\n"
    ));
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8_lossy(&output.stdout);
    assert!(message.contains("missing # Errors"), "{message}");
    let output = check(&format!(
        "{docs}pub fn array(x: [u8; 2]) -> Result<(), E> {{ Ok(()) }}"
    ));
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("missing # Errors"));
    let output = check(&format!(
        "{docs}pub fn value(x: Result<(), E>) -> bool {{ true }}"
    ));
    assert!(output.status.success(), "{output:?}");
    let output = check(&format!(
        "{docs}pub fn callback<F: Fn() -> Result<(), E>>(f: F, g: fn() -> Result<(), E>) -> bool {{ true }}"
    ));
    assert!(output.status.success(), "{output:?}");

    // Given documented methods and misleading text, when checked, then only public items count.
    let output = check(
        r##"
/* pub fn comment() -> Result<(), E> {} */
const TEXT: &str = r#"
pub fn in_string() {}
"#;
pub(crate) fn internal() {}
pub(super) fn restricted() {}
fn private() {}
impl Thing {
    /// # Usage
    /// Call it.
    /// # Examples
    /// ```
    /// pub fn example() {}
    /// ```
    /// # See also
    /// Other.
    /// # Errors
    /// On invalid input.
    #[cfg(
        feature = "std"
    )]
    pub fn method<T>(
        x: T,
    ) -> Result<T, E>
    where T: Copy {
        Ok(x)
    }
}
"##,
    );
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn crate_and_gate_keep_documentation_checks() {
    if !python_available() {
        return;
    }
    // Given the crate, when checked, then docs pass and the gate retains both documentation checks.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(root)
        .output()
        .expect("check crate documentation");
    assert!(output.status.success(), "{output:?}");
    let gate = fs::read_to_string(root.join("tools/gate.sh")).expect("read gate");
    assert!(gate.contains("\npython3 -I tools/lint/check_fn_docs.py\n"));
    assert!(gate.contains("RUSTDOCFLAGS=\"-D warnings\" cargo doc"));
    assert!(gate.contains("\npython3 -I tools/lint/check_lints.py\n"));
    assert!(gate.contains("\npython3 -I tools/lint/check_lints.py --self-test\n"));
}
