//! Offline contracts for the source package and the free-threaded wheels.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_default()
}

fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let marker = format!("\n  {name}:\n");
    let rest = text
        .split_once(marker.as_str())
        .map_or("", |(_, rest)| rest);
    rest.split("\n\n  ").next().unwrap_or("")
}

#[test]
fn wheels_yml_has_sdist_and_freethreaded_with_extra_artifacts() {
    let text = read(".github/workflows/wheels.yml");
    let sdist = job(&text, "sdist");
    let free = job(&text, "freethreaded");
    assert!(sdist.contains("name: extra-sdist"));
    assert!(free.contains("name: extra-freethreaded-"));
    assert!(free.contains("--no-default-features --features free-threaded"));
    assert!(free.contains("fail-fast: false"));
    assert!(
        !sdist.contains("cargo build"),
        "the sdist job builds no C library"
    );
    let publish = job(&text, "publish");
    assert!(publish.contains("pattern: wheels-*"));
    assert!(publish.contains("needs: wheels"));
}

#[test]
fn workflows_build_source_packages_through_the_shared_script() {
    for path in [
        ".github/workflows/wheels.yml",
        ".github/workflows/platform-wheels.yml",
    ] {
        let text = read(path);
        if text.is_empty() {
            continue;
        }
        assert!(
            text.contains("tools/python/build_sdist.sh"),
            "{path} must use the shared source package script"
        );
        assert!(
            !text.contains("maturin sdist"),
            "{path} must not invoke maturin sdist directly"
        );
    }
}

#[test]
fn pyo3_manifest_has_abi3_default_and_free_threaded() {
    let text = read("python/pyo3/Cargo.toml");
    assert!(text.contains("default = [\"abi3\"]"));
    assert!(text.contains("abi3 = [\"pyo3/abi3-py311\"]"));
    assert!(text.contains("free-threaded = []"));
    assert!(text.contains("features = [\"extension-module\"]"));
}

fn check_keep(dir: &Path) -> bool {
    Command::new("python3")
        .args(["-I", "tools/gen_keep.py", "--check", "--root"])
        .arg(dir)
        .current_dir(root())
        .status()
        .is_ok_and(|status| status.success())
}

#[test]
fn gen_keep_check_fails_when_a_function_is_missing() {
    if !tool_present("python3", "--version") {
        return;
    }
    let dir = root().join("target/keep-check");
    let headers = dir.join("capi/include");
    let source = dir.join("python/pyo3/src");
    assert!(fs::create_dir_all(&headers).is_ok());
    assert!(fs::create_dir_all(&source).is_ok());
    for name in ["ricemath_combustion.h", "ricemath_combustion_uncertain.h"] {
        let text = read(&format!("capi/include/{name}"));
        assert!(fs::write(headers.join(name), text).is_ok());
    }
    let keep = read("python/pyo3/src/keep.rs");
    assert!(fs::write(source.join("keep.rs"), &keep).is_ok());
    // The generated file is the same as the one in the tree.
    assert!(check_keep(&dir));
    // A copy of the header with one more function: the check must fail.
    let extra = format!(
        "{}\nint32_t rm_combustion_new_function(double x);\n",
        read("capi/include/ricemath_combustion.h")
    );
    assert!(fs::write(headers.join("ricemath_combustion.h"), extra).is_ok());
    assert!(!check_keep(&dir));
}

#[test]
fn gen_keep_check_passes_on_the_tree() {
    if !tool_present("python3", "--version") {
        return;
    }
    let status = Command::new("python3")
        .args(["-I", "tools/gen_keep.py", "--check"])
        .current_dir(root())
        .status();
    assert!(status.is_ok_and(|status| status.success()));
}
