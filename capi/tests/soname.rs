//! Linux: the shared library has the SONAME lib<name>.so, and a program linked with its full path
//! records only the short name (so it finds the library where it is installed).

#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_combustion_capi.so";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

// The cdylib is not always built by `cargo test`, so build it into the same target folder first.
fn shared_library() -> PathBuf {
    let target =
        std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root().join("target"), PathBuf::from);
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .args(["build", "--offline", "-p", "ricemath-combustion-capi"])
        .env("CARGO_TARGET_DIR", &target)
        .current_dir(root())
        .status();
    assert!(
        status.is_ok_and(|s| s.success()),
        "building the C library failed"
    );
    let path = target.join("debug").join(SHORT_NAME);
    assert!(path.is_file(), "missing {}", path.display());
    path
}

fn readelf_dynamic(path: &Path) -> String {
    let output = Command::new("readelf").arg("-d").arg(path).output();
    assert!(
        output.as_ref().is_ok_and(|o| o.status.success()),
        "readelf -d failed"
    );
    output.map_or_else(
        |_| String::new(),
        |o| String::from_utf8_lossy(&o.stdout).into_owned(),
    )
}

fn needed_names(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| line.split("Shared library: [").nth(1))
        .filter_map(|rest| rest.split(']').next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_shared_library_has_the_short_soname() {
    let library = shared_library();
    let dynamic = readelf_dynamic(&library);
    let soname = dynamic
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .unwrap_or("");
    assert!(!soname.is_empty(), "the library has no SONAME entry");
    assert!(
        soname.ends_with(&format!("Library soname: [{SHORT_NAME}]")),
        "unexpected SONAME line: {soname}"
    );
}

#[test]
fn a_program_linked_with_the_full_path_records_only_the_short_name() {
    let library = shared_library();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-check");
    assert!(std::fs::create_dir_all(&dir).is_ok(), "temporary folder");
    let source = dir.join("main.c");
    assert!(
        std::fs::write(&source, "int main(void) { return 0; }\n").is_ok(),
        "write source"
    );
    let program = dir.join("linked-by-full-path");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wl,--no-as-needed"])
        .arg(&source)
        .arg(&library)
        .arg("-Wl,--as-needed")
        .arg("-o")
        .arg(&program)
        .status();
    assert!(
        status.is_ok_and(|s| s.success()),
        "linking with the full path failed"
    );

    let needed = needed_names(&readelf_dynamic(&program));
    assert!(
        needed.iter().any(|name| name == SHORT_NAME),
        "NEEDED list lacks {SHORT_NAME}: {needed:?}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED list has a path: {needed:?}"
    );
}
