#![cfg(unix)]
//! Isolated regression checks for the language lint dispatcher.

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Sandbox(PathBuf);

impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("remove temporary repository");
    }
}

fn repository() -> Option<Sandbox> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools");
    if !source.is_dir() {
        writeln!(
            std::io::stderr(),
            "tools/ absent in packaged crate; lint dispatcher test omitted"
        )
        .expect("write package message");
        return None;
    }
    let root = Sandbox(std::env::temp_dir().join(format!(
        "combust-lint-script-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )));
    for folder in ["tools", "wasm", "cobol", "bin", "home"] {
        fs::create_dir_all(root.0.join(folder)).expect("create sandbox directory");
    }
    fs::copy(source.join("lint.sh"), root.0.join("tools/lint.sh")).expect("copy lint script");
    fs::write(root.0.join("wasm/base.js"), "").expect("write JavaScript");
    fs::write(root.0.join("cobol/base.cob"), "").expect("write COBOL");
    for tool in [
        "bash", "dirname", "mktemp", "git", "sort", "cut", "grep", "cat", "touch", "rm",
    ] {
        let output = Command::new("/bin/sh")
            .args(["-c", &format!("command -v {tool}")])
            .output()
            .expect("locate sandbox tool");
        assert!(output.status.success(), "missing sandbox tool {tool}");
        let path = String::from_utf8(output.stdout).expect("tool path");
        std::os::unix::fs::symlink(path.trim(), root.0.join("bin").join(tool))
            .expect("link sandbox tool");
    }
    git(&root.0, &["init", "-q"]);
    git(&root.0, &["add", "."]);
    git(
        &root.0,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "initial",
        ],
    );
    git(&root.0, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Some(root)
}

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .env("HOME", root.join("home"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .current_dir(root)
        .output()
        .expect("run temporary git");
    assert!(output.status.success(), "{output:?}");
}

fn linter(root: &Path, body: &str) {
    let path = root.join("bin/node");
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("write fake linter");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
        .expect("make fake linter executable");
}

fn run(root: &Path, args: &[&str]) -> Output {
    Command::new("/bin/sh")
        .arg("tools/lint.sh")
        .args(args)
        .env("HOME", root.join("home"))
        .env("PATH", root.join("bin"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .current_dir(root)
        .output()
        .expect("run lint dispatcher")
}

#[test]
fn clean_and_untracked_changes_select_only_the_changed_language() {
    let Some(root) = repository() else { return };
    linter(&root.0, "exit 0");
    let clean = run(&root.0, &[]);
    assert!(clean.status.success(), "{clean:?}");
    assert!(clean.stdout.is_empty(), "{clean:?}");
    fs::write(root.0.join("wasm/new.js"), "").expect("write untracked source");
    let changed = run(&root.0, &[]);
    assert!(changed.status.success(), "{changed:?}");
    assert_eq!(
        String::from_utf8_lossy(&changed.stdout),
        "lint: wasm is done\n"
    );
}

#[test]
fn findings_fail_and_name_the_language() {
    let Some(root) = repository() else { return };
    linter(&root.0, "echo syntax-finding; exit 1");
    fs::write(root.0.join("wasm/new.js"), "").expect("write untracked source");
    let output = run(&root.0, &[]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("syntax-finding"), "{output:?}");
    assert!(text.contains("lint: wasm has findings"), "{output:?}");
    assert!(!text.contains("cobol"), "{output:?}");
}

#[test]
fn missing_tools_fail_instead_of_skipping() {
    let Some(root) = repository() else { return };
    let output = run(&root.0, &["wasm"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("lint: wasm has findings"),
        "{output:?}"
    );
}
