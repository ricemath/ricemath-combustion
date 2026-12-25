//! Each complete C program on `docs/c-api.md` is compiled, run, and its output is compared with
//! the text block that follows it on the page.

use std::path::PathBuf;
use std::process::Command;

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;
#[cfg(all(unix, not(target_env = "musl")))]
use tool_present::tool_present;

#[cfg(all(unix, not(target_env = "musl")))]
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Return pairs of (c program, expected output) for the blocks that hold a `main` function.
#[cfg(all(unix, not(target_env = "musl")))]
fn programs(page: &str) -> Vec<(String, String)> {
    let mut blocks: Vec<(String, String)> = Vec::new();
    let mut lang = String::new();
    let mut body = String::new();
    let mut inside = false;
    for line in page.lines() {
        if line.trim_start().starts_with("```") {
            if inside {
                blocks.push((lang.clone(), body.clone()));
                body.clear();
            } else {
                lang = line.trim_start().trim_start_matches('`').to_string();
            }
            inside = !inside;
        } else if inside {
            body.push_str(line.strip_prefix("  ").unwrap_or(line));
            body.push('\n');
        }
    }
    blocks
        .windows(2)
        .filter_map(|p| match p {
            [(l0, code), (l1, out)] if l0 == "c" && code.contains("int main(") && l1 == "text" => {
                Some((code.clone(), out.clone()))
            }
            _ => None,
        })
        .collect()
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn complete_programs_print_the_block_after_them() {
    let build = Command::new(env!("CARGO"))
        .args(["build", "--offline", "-p", "ricemath-combustion-capi"])
        .current_dir(root())
        .status()
        .unwrap();
    assert!(build.success());
    let lib = root().join("target/debug/libricemath_combustion_capi.a");
    assert!(lib.exists(), "static library missing: {lib:?}");
    let page = std::fs::read_to_string(root().join("docs/c-api.md")).unwrap();
    let found = programs(&page);
    assert!(
        found.len() >= 2,
        "the page must hold at least two complete programs"
    );
    if !tool_present("cc", "--version") {
        return;
    }
    let dir = std::env::temp_dir().join(format!("rm-capi-page-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (i, (src, expected)) in found.iter().enumerate() {
        let c = dir.join(format!("p{i}.c"));
        let exe = dir.join(format!("p{i}"));
        std::fs::write(&c, src).unwrap();
        let cc = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-I"])
            .arg(root().join("capi/include"))
            .arg(&c)
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()
            .unwrap();
        assert!(
            cc.status.success(),
            "program {i}: {}",
            String::from_utf8_lossy(&cc.stderr)
        );
        let run = Command::new(&exe).output().unwrap();
        assert_eq!(
            String::from_utf8_lossy(&run.stdout),
            *expected,
            "program {i}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
