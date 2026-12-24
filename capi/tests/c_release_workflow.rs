//! Offline contracts for C release archives and their user instructions.

use std::path::PathBuf;

const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];
const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn workflow() -> std::io::Result<String> {
    std::fs::read_to_string(root().join(".github/workflows/c-release.yml"))
}

// This contract deliberately accepts one explicit condition, so an OR with dispatch is rejected.
fn valid_workflow(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let Some((_, jobs)) = build.split_once("\njobs:\n") else {
        return false;
    };
    let Some((header, _)) = build.split_once("\njobs:\n") else {
        return false;
    };
    let conditions: Vec<_> = release
        .lines()
        .filter(|line| line.starts_with("    if:"))
        .collect();
    let pins: Vec<_> = text
        .lines()
        .filter_map(|line| line.trim().trim_start_matches("- ").strip_prefix("uses:"))
        .collect();
    header.contains("on:\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:\n")
        && header.contains("permissions:\n  contents: read\n")
        && !build.contains("contents: write")
        && !build.contains("gh release")
        && jobs.starts_with("  build:\n")
        && jobs.contains("fail-fast: false")
        && TARGETS.iter().all(|target| jobs.contains(target))
        && !pins.is_empty()
        && pins.iter().all(|pin| {
            pin.split_once('@').is_some_and(|(_, tail)| {
                let sha = tail.split_whitespace().next().unwrap_or_default();
                sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
        })
        && conditions == [RELEASE_IF]
        && release.contains("    needs: build\n")
        && release.contains("    permissions:\n      contents: write\n")
        && release.contains("sha256sum")
        && release.contains("SHA256SUMS.txt")
        && release.contains("sha256sum -c SHA256SUMS.txt")
        && release.contains("gh release view")
        && release.contains("gh release create")
        && release.contains("gh release upload")
        && release.contains("--clobber")
        && release.contains("GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}")
}

#[test]
fn given_workflow_when_checked_then_all_targets_and_tag_only_release_are_present()
-> Result<(), Box<dyn core::error::Error>> {
    assert!(valid_workflow(&workflow()?));
    Ok(())
}

#[test]
fn given_dispatch_release_or_missing_pin_when_checked_then_rejected()
-> Result<(), Box<dyn core::error::Error>> {
    let text = workflow()?;
    assert!(valid_workflow(&text));
    for condition in [
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "    if: true",
        "",
    ] {
        assert!(!valid_workflow(&text.replace(RELEASE_IF, condition)));
    }
    assert!(!valid_workflow(
        &text.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", "v7.0.1")
    ));
    for target in TARGETS {
        assert!(!valid_workflow(&text.replace(target, "missing-target")));
    }
    Ok(())
}

#[test]
fn given_c_api_page_when_read_then_archive_names_targets_and_verification_are_present()
-> Result<(), Box<dyn core::error::Error>> {
    let page = std::fs::read_to_string(root().join("docs/c-api.md"))?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-combustion/releases",
        "ricemath-combustion-capi-<version>-<target>",
        ".tar.gz",
        ".zip",
        "sha256sum -c SHA256SUMS.txt",
    ]
    .into_iter()
    .chain(TARGETS)
    {
        assert!(page.contains(required), "missing {required}");
    }
    Ok(())
}

#[test]
fn given_workflow_when_read_then_ten_matrix_entries_flags_and_count_are_present()
-> Result<(), Box<dyn core::error::Error>> {
    let text = workflow()?;
    let matrix = text
        .split_once("        include:\n")
        .and_then(|(_, tail)| tail.split_once("    runs-on:"))
        .map(|(entries, _)| entries)
        .ok_or("no matrix")?;
    assert_eq!(matrix.matches("          - target: ").count(), 10);
    assert_eq!(matrix.matches("level: baseline").count(), 6);
    assert_eq!(matrix.matches("level: x86-64-v3").count(), 2);
    assert_eq!(matrix.matches("level: x86-64-v4").count(), 2);
    assert!(matrix.contains("target: aarch64-pc-windows-msvc\n            os: windows-11-arm"));
    assert!(text.contains("-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(!text.contains("target-cpu=native"));
    assert!(text.contains("-arch=$arch -host_arch=$arch"));
    assert!(text.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(text.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(text.contains("RICEMATH_COMBUSTION_LIB"));
    assert!(text.contains("python/tests/test_replay.py"));
    assert!(text.contains("built and not run"));
    Ok(())
}

#[test]
fn given_c_api_page_when_read_then_archive_table_lists_normal_first()
-> Result<(), Box<dyn core::error::Error>> {
    let page = std::fs::read_to_string(root().join("docs/c-api.md"))?;
    let normal = page.find("(normal, recommended)").ok_or("no normal row")?;
    for level in ["x86-64-v3", "x86-64-v4", "aarch64-pc-windows-msvc"] {
        assert!(
            page.find(level)
                .is_some_and(|at| at > normal.min(page.find("| Archive name").unwrap_or(0))),
            "{level}"
        );
    }
    let first_level = page.find("-x86-64-v3` |").ok_or("no level row")?;
    assert!(normal < first_level);
    assert!(page.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    Ok(())
}
