//! Offline contract: every wheel build stages the licence files first, and every wheel job
//! checks its wheels before the upload. The workflow text is read; nothing is run.

use std::fs;
use std::path::PathBuf;

const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_default()
}

/// The step blocks of a workflow: each starts at a line `      - ` (six spaces, dash).
fn steps(text: &str) -> Vec<&str> {
    text.split("\n      - ").collect()
}

/// The text of one job: from its `  name:` line to the next job line.
fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let marker = format!("\n  {name}:\n");
    let rest = text
        .split_once(marker.as_str())
        .map_or("", |(_, rest)| rest);
    rest.split("\n\n  ").next().unwrap_or("")
}

/// Steps that run `maturin build` without a call of the stage script before that line.
fn steps_missing_stage(text: &str) -> Vec<String> {
    steps(text)
        .into_iter()
        .filter(|step| step.contains("maturin build"))
        .filter(|step| {
            let build = step.find("maturin build").unwrap_or(0);
            step.find(STAGE).is_none_or(|stage| stage > build)
        })
        .map(|step| step.lines().next().unwrap_or("").to_string())
        .collect()
}

/// True when the job has no check call before its upload.
fn job_missing_check(job_text: &str) -> bool {
    match job_text.find(CHECK) {
        None => true,
        Some(check) => job_text
            .find("actions/upload-artifact")
            .is_some_and(|upload| check > upload),
    }
}

/// The steps of the wheels workflow that run `maturin build` must stage the licences first.
#[test]
fn every_maturin_build_step_stages_the_licence_files_first() {
    let text = read(".github/workflows/wheels.yml");
    assert!(
        steps(&text).iter().any(|s| s.contains("maturin build")),
        "the test must see the maturin build steps"
    );
    assert_eq!(steps_missing_stage(&text), Vec::<String>::new());
}

/// Each wheel job checks its wheels before the upload.
#[test]
fn each_wheel_job_checks_its_wheels_before_the_upload() {
    let text = read(".github/workflows/wheels.yml");
    for name in ["wheels", "freethreaded"] {
        let body = job(&text, name);
        assert!(!body.is_empty(), "job {name} must exist");
        assert!(
            !job_missing_check(body),
            "job {name} must check its wheels before the upload"
        );
    }
}

/// The gate stages the licence files through the same script before its maturin build.
#[test]
fn gate_stages_the_licence_files_before_maturin_build() {
    let text = read("tools/gate.sh");
    let stage = text.find(&format!("bash {STAGE}"));
    let build = text.find("maturin build --quiet");
    assert!(stage.is_some_and(|s| build.is_some_and(|b| s < b)));
    assert!(text.contains(&format!("python3 -I {CHECK} target/wheels")));
}

/// A changed copy that drops the stage call is refused.
#[test]
fn a_copy_without_the_stage_call_is_refused() {
    let text = read(".github/workflows/wheels.yml");
    let changed = text.replace(&format!("bash {STAGE}\n"), "");
    assert_ne!(changed, text, "the mutation must change the text");
    assert_ne!(steps_missing_stage(&changed), Vec::<String>::new());
}

/// A changed copy that drops the check call is refused.
#[test]
fn a_copy_without_the_check_call_is_refused() {
    let text = read(".github/workflows/wheels.yml");
    let changed = text.replace(CHECK, "tools/python/other.py");
    assert_ne!(changed, text, "the mutation must change the text");
    for name in ["wheels", "freethreaded"] {
        assert!(job_missing_check(job(&changed, name)), "job {name}");
    }
}

/// A changed copy that moves the check after the upload is refused.
#[test]
fn a_check_after_the_upload_is_refused() {
    let text = read(".github/workflows/wheels.yml");
    let body = job(&text, "freethreaded");
    assert!(!job_missing_check(body), "the real job checks first");
    let check_step = "      - name: Check the wheel licence files";
    let without_check = body.replace(CHECK, "tools/python/other.py");
    let moved =
        format!("{without_check}\n{check_step}\n        run: python3 -I {CHECK} wheelhouse\n");
    assert!(moved.contains("actions/upload-artifact"));
    assert!(job_missing_check(&moved));
}
