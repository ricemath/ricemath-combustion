//! Offline contract of `.github/workflows/release-ci.yml`: each job tests the unpacked package.

use std::path::PathBuf;

fn workflow() -> std::io::Result<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    std::fs::read_to_string(root.join(".github/workflows/release-ci.yml"))
}

/// The text of one job: from its key to the next job key.
fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    let start = text.find(&head).unwrap_or(0);
    let rest = &text[start + head.len()..];
    let end = rest
        .lines()
        .skip(1)
        .scan(0usize, |at, line| {
            let here = *at;
            *at += line.len() + 1;
            Some((here, line))
        })
        .find(|(_, line)| line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':'))
        .map_or(rest.len(), |(at, _)| at);
    &rest[..end]
}

// Given the workflow, when the three jobs are read, then each tests the unpacked package.
#[test]
fn each_job_tests_the_unpacked_package() -> std::io::Result<()> {
    let text = workflow()?;
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: package"
        );
        assert!(body.contains("tar -xzf"), "{name}: unpack");
        assert!(body.contains("unpacked"), "{name}: unpacked folder");
    }
    assert!(job(&text, "native").contains(
        "CARGO_TARGET_DIR=\"$GITHUB_WORKSPACE/target/package-test\" cargo test --release"
    ));
    assert!(job(&text, "emulated").contains("cross test --release --target ${{ matrix.target }}"));
    assert!(
        !text.contains("cargo test --release --locked --workspace\n"),
        "no whole-workspace test"
    );
    Ok(())
}

// Given the workflow, when the native and Alpine jobs are read, then each checks for exactly one
// .crate file.
#[test]
fn native_and_alpine_check_for_one_crate_file() -> std::io::Result<()> {
    let text = workflow()?;
    for name in ["native", "musl"] {
        let body = job(&text, name);
        assert!(
            body.contains("expected exactly one .crate file"),
            "{name}: one file"
        );
    }
    assert!(job(&text, "native").contains("\"${#crates[@]}\" -ne 1"));
    assert!(job(&text, "musl").contains("\"$#\" -ne 1"));
    Ok(())
}

// Given the workflow, when the native job is read, then the Windows path goes through cygpath.
#[test]
fn windows_path_goes_through_cygpath() -> std::io::Result<()> {
    let text = workflow()?;
    let body = job(&text, "native");
    assert!(body.contains(
        "if [ \"$RUNNER_OS\" = Windows ]; then pkg_dir=\"$(cygpath -u \"$pkg_dir\")\"; fi"
    ));
    Ok(())
}

// Given the workflow and the cross settings, when read, then the emulated job names the config file
// and the two targets with a wrong QEMU run natively.
#[test]
fn emulated_job_uses_the_cross_config() -> std::io::Result<()> {
    let text = workflow()?;
    assert!(
        job(&text, "emulated").contains("CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml")
    );
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let cross = std::fs::read_to_string(root.join(".github/cross.toml"))?;
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let table = cross
            .split_once(&format!("[target.{target}]\n"))
            .map_or("", |(_, t)| t);
        let table = table.split("\n[").next().unwrap_or("");
        assert!(
            table.contains("runner = \"native\""),
            "{target}: native runner"
        );
    }
    Ok(())
}
