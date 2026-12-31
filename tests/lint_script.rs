#![cfg(unix)]
//! Isolated regression checks for the language lint dispatcher.

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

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
        "sed", "nice", "mkdir", "bash", "dirname", "mktemp", "git", "sort", "cut", "grep", "cat",
        "touch", "rm",
    ] {
        let path = Path::new("/usr/bin").join(tool);
        assert!(path.is_file(), "missing sandbox tool {tool}");
        std::os::unix::fs::symlink(path, root.0.join("bin").join(tool)).expect("link sandbox tool");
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
    let output = Command::new("/usr/bin/git")
        .args(args)
        .env("HOME", root.join("home"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .current_dir(root)
        .output()
        .expect("run temporary git");
    assert!(output.status.success(), "{output:?}");
}

fn write_tool(root: &Path, name: &str, body: &str) {
    let path = root.join("bin").join(name);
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
    write_tool(&root.0, "node", "exit 0");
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
    write_tool(&root.0, "node", "echo syntax-finding; exit 1");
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

#[test]
fn ada_report_findings_are_printed_and_missing_tools_fail() {
    let Some(root) = repository() else { return };
    fs::create_dir(root.0.join("ada")).expect("create Ada folder");
    for tool in ["gnatformat", "gnatcheck"] {
        let output = run(&root.0, &["ada"]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("lint: ada has findings"));
        write_tool(&root.0, tool, "exit 0");
    }
    write_tool(
        &root.0,
        "gnatcheck",
        r#"while [ "$#" -gt 0 ]; do
    if [ "$1" = -o ]; then shift; report=$1; fi
    shift
done
printf '%s\n' 'ada/src/stub.adb:7:3: goto statement' > "$report"
exit 1"#,
    );
    let output = run(&root.0, &["ada"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        text.contains("ada/src/stub.adb:7:3: goto statement"),
        "{output:?}"
    );
    assert!(
        text.contains("gnatcheck failed with exit code 1"),
        "{output:?}"
    );
}

#[test]
fn committed_changes_select_only_the_changed_language() {
    let Some(root) = repository() else { return };
    write_tool(&root.0, "node", "exit 0");
    fs::write(root.0.join("wasm/new.js"), "").expect("write source");
    git(&root.0, &["add", "wasm/new.js"]);
    git(
        &root.0,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "source",
        ],
    );
    let output = run(&root.0, &[]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "lint: wasm is done\n"
    );
}

#[test]
fn all_checks_finish_after_a_finding_and_list_needs_no_linter() {
    let Some(root) = repository() else { return };
    let listed = run(&root.0, &["--list"]);
    assert!(listed.status.success(), "{listed:?}");
    assert_eq!(String::from_utf8_lossy(&listed.stdout), "wasm\ncobol\n");
    write_tool(&root.0, "node", "exit 1");
    write_tool(&root.0, "cobc", "exit 0");
    let output = run(&root.0, &["--all"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "lint: wasm has findings",
        "lint: wasm is done",
        "lint: cobol is done",
    ] {
        assert!(text.contains(expected), "{output:?}");
    }
    assert!(!text.contains("cobol has findings"), "{output:?}");
}

#[test]
fn gate_keeps_excel_eslint_configuration_command() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        writeln!(
            std::io::stderr(),
            "tools/ absent in packaged crate; Excel gate test omitted"
        )
        .expect("write package message");
        return;
    }
    let gate = fs::read_to_string(root.join("tools/gate.sh")).expect("read gate");
    assert!(
        gate.lines().any(|line| line
            == "eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests"),
        "gate must retain the Excel ESLint configuration command"
    );
}
