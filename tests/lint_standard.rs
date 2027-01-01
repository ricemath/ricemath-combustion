//! Regression checks for lint standard v1 enforcement.

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

mod tool_present;
use tool_present::tool_present;

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn probe(files: &[(&str, &str)], script: &str) -> Output {
    let root = std::env::temp_dir().join(format!(
        "combust-lint-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    for (name, contents) in files {
        let path = root.join(name);
        fs::create_dir_all(path.parent().expect("parent directory")).expect("create directory");
        let contents = contents
            .replace('@', "#")
            .replace("LINTMARK", concat!("NO", "LINT"))
            .replace("CIGNORE", concat!("cppcheck", "-suppress"))
            .replace("GOIGNORE", concat!("//no", "lint:"));
        fs::write(path, contents).expect("write probe input");
    }
    let output = Command::new("python3")
        .args(["-I", "-c"])
        .arg(format!(
            "import pathlib, runpy, sys\nm = runpy.run_path(sys.argv[1])\nroot = pathlib.Path(sys.argv[2])\n{script}"
        ))
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_lints.py"))
        .arg(&root)
        .output()
        .expect("run lint probe");
    fs::remove_dir_all(root).expect("remove probe inputs");
    output
}

#[test]
fn conditional_expectations_require_reasons_and_count_each_lint() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given conditional exceptions, when counted, then require reasons and include each lint.
    let output = probe(
        &[(
            "src/sample.rs",
            "@[cfg_attr(test, expect(dead_code))]\nfn a() {}\n\
             @[cfg_attr(test, expect(unused_variables, clippy::unwrap_used, reason = \"test\"))]\nfn b() {}",
        )],
        "faults, counts = m['counts'](root)\nassert len(faults) == 1, faults\nassert counts == {'src/sample.rs': 3}, counts",
    );
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn lint_names_with_digits_count_toward_the_baseline() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given numbered Rust lint groups, when counted, then each consumes one baseline exception.
    let output = probe(
        &[(
            "src/sample.rs",
            "@[expect(rust_2018_idioms, rust_2024_compatibility, reason = \"test\")]\nfn a() {}",
        )],
        "faults, counts = m['counts'](root)\nassert not faults, faults\nassert counts == {'src/sample.rs': 2}, counts",
    );
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn exception_markers_cover_bindings_and_skip_build_directories() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given binding markers and ignored build output, when counted, then include only sources.
    let output = probe(
        &[
            (
                "capi/sample.c",
                "// LINTMARKNEXTLINE\n// LINTMARK\n// CIGNORE x\n",
            ),
            ("wasm/js/sample.js", "// LINTMARK\n"),
            ("go/sample.go", "GOIGNOREunused // reason\n"),
            ("target/sample.rs", "@[allow(dead_code)]\n"),
            ("node_modules/sample.rs", "@[allow(dead_code)]\n"),
            (".git/sample.rs", "@[allow(dead_code)]\n"),
        ],
        "faults, counts = m['counts'](root)\nassert not faults, faults\nassert counts == {'capi/sample.c': 3, 'wasm/js/sample.js': 1, 'go/sample.go': 1}, counts",
    );
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn ruff_process_failure_cannot_pass_as_an_empty_baseline() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given a failed ruff process, when validating its baseline, then report the tool failure.
    let output = probe(
        &[
            ("tools/sample.py", ""),
            (
                "tools/lint/ruff-baseline.toml",
                "extend = \"ruff.toml\"\n[lint.extend-per-file-ignores]\n",
            ),
        ],
        "from unittest.mock import AsyncMock, patch\nfrom types import SimpleNamespace\n\
         proc = SimpleNamespace(returncode=2, communicate=AsyncMock(return_value=(b'', b'invalid config')))\n\
         with patch('shutil.which', return_value='/ruff'), patch('asyncio.create_subprocess_exec', new_callable=AsyncMock, return_value=proc) as spawn:\n    faults = m['check_r5'](root)\n\
         assert faults and 'invalid config' in str(faults), faults\n\
         spawn.assert_awaited_once()\nproc.communicate.assert_awaited_once()",
    );
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn missing_ruff_cannot_pass_as_an_empty_baseline() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given no ruff program, when checking Python sources, then report the missing tool.
    let output = probe(
        &[
            ("tools/sample.py", ""),
            (
                "tools/lint/ruff-baseline.toml",
                "extend = \"ruff.toml\"\n[lint.extend-per-file-ignores]\n",
            ),
        ],
        "from unittest.mock import patch\n\
         with patch('shutil.which', return_value=None):\n    faults = m['check_r5'](root)\n\
         assert faults == ['MISSING TOOL: ruff'], faults",
    );
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn fixed_configuration_and_required_mutation_checks_pass() {
    // Given the gate file, when read, then it runs every lint step (Rust only).
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let gate = fs::read_to_string(root.join("tools/gate.sh")).expect("read gate");
    for step in [
        "lint standard v1",
        "C lint v1",
        "JavaScript lint v1",
        "Python lint v1",
        "shell lint v1",
    ] {
        assert!(gate.contains(&format!("step \"{step}\"")), "{step}");
    }

    // Given the repository, when its checker and self-test run, then both accept the standard.
    if !tool_present("python3", "--version") {
        return;
    }
    for args in [vec![], vec!["--self-test"]] {
        let output = Command::new("python3")
            .args(["-I", "tools/lint/check_lints.py"])
            .args(args)
            .current_dir(root)
            .output()
            .expect("run lint standard checker");
        assert!(output.status.success(), "{output:?}");
    }
}
