//! The accepted, irreducible `unsafe_code` expects of the SIMD kernels.

use std::fs;
use std::path::Path;

/// The files whose one file-level `unsafe_code` expect is accepted.
const FILES: [&str; 2] = ["src/simd/aarch64.rs", "src/simd/x86_64.rs"];

/// Reads a file of the repository.
fn read(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).expect("read file")
}

#[test]
fn irreducible_simd_unsafe_code_expects_stay_with_a_reason() {
    // Given a SIMD file, when read, then it has one file-level expect with a non-empty reason.
    for name in FILES {
        let source = read(name);
        assert_eq!(source.matches("unsafe_code").count(), 1, "{name}");
        let (_, rest) = source
            .split_once(concat!("#![exp", "ect(\n    unsafe_code,\n    reason = \""))
            .expect("file-level expect with a reason");
        let (reason, _) = rest.split_once('"').expect("end of reason");
        assert!(!reason.trim().is_empty(), "{name}");
    }
}

#[test]
fn accepted_irreducible_sites_keep_their_baseline_counts() {
    // Given the baseline, when read, then each SIMD file has the count 1.
    let baseline = read("tools/lint/baseline.txt");
    for name in FILES {
        let line = format!("{name} 1");
        assert!(baseline.lines().any(|found| found == line), "{name}");
    }
}
