//! Reads the release workflows: each program a job calls is installed, each `$LIB_` name is
//! defined, and each Java job has the setup-java step. The folder `.github/workflows` is not in
//! the unpacked crate file; there the test prints a message and passes.

use std::fs;
use std::path::Path;

/// One job: its name and its text.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_name = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_name {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn workflows() -> Option<Vec<(String, String)>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        println!("no .github/workflows folder here (unpacked crate); check skipped");
        return None;
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(&dir).expect("read workflows folder") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let text = fs::read_to_string(&path).expect("read workflow");
            files.push((
                path.file_name()
                    .expect("name")
                    .to_string_lossy()
                    .into_owned(),
                text,
            ));
        }
    }
    Some(files)
}

/// Index of the first line of `job` that has `needle` in a command, outside comments.
fn first_use(job: &str, needle: &str) -> Option<usize> {
    job.lines()
        .position(|l| !l.trim_start().starts_with('#') && l.contains(needle))
}

fn lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while let Some(p) = text[i..].find("LIB_") {
        let start = i + p;
        let before_ok =
            start == 0 || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        let mut end = start;
        while end < bytes.len()
            && (bytes[end].is_ascii_uppercase()
                || bytes[end].is_ascii_digit()
                || bytes[end] == b'_')
        {
            end += 1;
        }
        if before_ok {
            names.push(text[start..end].to_string());
        }
        i = end.max(start + 4);
    }
    names
}

fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for name in lib_names(text) {
        let defined = text
            .lines()
            .any(|l| l.trim_start().starts_with(&format!("{name}:")));
        if !defined && !bad.contains(&name) {
            bad.push(name);
        }
    }
    bad
}

fn problems(file: &str, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for name in undefined_lib_names(text) {
        out.push(format!("{file}: ${name} is used and not defined"));
    }
    for (job, body) in jobs(text) {
        if let Some(use_at) = first_use(&body, "cpanm ") {
            let install = first_use(&body, "install -y cpanminus");
            let perl5 = body.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\"");
            if install.is_none_or(|i| i >= use_at) || !perl5 {
                out.push(format!(
                    "{file}: job {job} calls cpanm without an earlier install and PERL5LIB"
                ));
            }
        }
        let pytest_use = body
            .lines()
            .position(|l| !l.trim_start().starts_with('#') && l.contains("-m pytest"));
        if let Some(use_at) = pytest_use {
            let install = body
                .lines()
                .position(|l| l.contains("pip install") && l.contains("pytest"));
            if install.is_none_or(|i| i >= use_at) {
                out.push(format!(
                    "{file}: job {job} calls pytest without an earlier install"
                ));
            }
        }
        let java = ["javac ", "java --", "java -", "mvn "]
            .iter()
            .filter_map(|n| first_use(&body, n))
            .min();
        if let Some(use_at) = java {
            let setup = first_use(&body, "actions/setup-java@");
            if setup.is_none_or(|i| i >= use_at) {
                out.push(format!(
                    "{file}: job {job} uses Java without an earlier setup-java step"
                ));
            }
        }
    }
    out
}

#[test]
fn every_workflow_installs_what_it_calls() {
    let Some(files) = workflows() else { return };
    let mut all = Vec::new();
    for (file, text) in &files {
        all.extend(problems(file, text));
    }
    assert!(all.is_empty(), "workflow faults:\n{}", all.join("\n"));
}

#[test]
fn maven_workflow_has_no_runner_java_search() {
    let Some(files) = workflows() else { return };
    for (file, text) in files.iter().filter(|(f, _)| f == "maven.yml") {
        assert!(!text.contains("JAVA_HOME_25"), "{file} names a runner Java");
        assert!(!text.contains("JAVA_HOME*"), "{file} searches JAVA_HOME*");
    }
}

#[test]
fn undefined_lib_name_fails_and_is_named() {
    let text =
        "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_MISSING\"\n";
    let found = problems("t.yml", text);
    assert_eq!(
        found,
        vec!["t.yml: $LIB_MISSING is used and not defined".to_string()]
    );
}

#[test]
fn cpanm_without_install_fails() {
    let text = "jobs:\n  j:\n    steps:\n      - run: cpanm --notest X\n";
    let found = problems("t.yml", text);
    assert!(found.iter().any(|f| f.contains("job j calls cpanm")));
}

#[test]
fn java_without_setup_fails() {
    let text = "jobs:\n  j:\n    steps:\n      - run: mvn package\n";
    let found = problems("t.yml", text);
    assert!(found.iter().any(|f| f.contains("setup-java")));
}
