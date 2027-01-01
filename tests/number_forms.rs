//! Contracts for generated number forms and the readers of their documentation.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

// Given exact integer inputs, when converted to f64, then unrepresentable integers are refused.
#[test]
fn exact_integer_conversion_rejects_values_f64_cannot_hold() {
    use ricemath_combustion::{ExactNumber, Fraction};
    assert_eq!(
        9_007_199_254_740_992_i64.to_f64(),
        Some(9_007_199_254_740_992.0)
    );
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1_i64, 3_i64).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1_i64, 0_i64).to_f64(), None);
}

// Given an unlisted public function, when completeness is checked, then its list is required.
#[test]
fn complete_check_names_a_module_without_a_list() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir() {
        println!("number-form generator is omitted from the packaged crate");
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms-check");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::copy(
        here.join("tools/gen_number_forms.py"),
        root.join("tools/gen_number_forms.py"),
    )
    .unwrap();
    fs::write(
        root.join("src/a.rs"),
        "pub fn half(x: f64) -> f64 { x / 2.0 }\n",
    )
    .unwrap();
    let result = Command::new("python3")
        .args([
            "-I",
            root.join("tools/gen_number_forms.py").to_str().unwrap(),
            "--check",
            "--complete",
        ])
        .output()
        .unwrap();
    assert!(!result.status.success());
    let message = [result.stdout, result.stderr].concat();
    assert!(String::from_utf8_lossy(&message).contains("no docs/number-forms/a.tsv"));
    let _ = fs::remove_dir_all(root);
}

// Given a completed module list, when its forms are read, then none needs a decision.
#[test]
fn module_lists_have_examples_and_reasons() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/number-forms");
    if !folder.is_dir() {
        println!("number-form lists are omitted from the packaged crate");
        return;
    }
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "tsv") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        for row in text.lines().skip(1).filter(|row| !row.starts_with('#')) {
            let cells: Vec<_> = row.split('\t').collect();
            assert_eq!(cells.len(), 9, "{}: {row}", path.display());
            assert!(!cells.contains(&"?"), "{}: {row}", path.display());
            if cells[4] != "-" || cells[2] == "rounded" {
                assert!(!cells[7].is_empty(), "example: {row}");
            }
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "reason: {row}");
            }
        }
    }
}

// Given exact inputs, when a root-exported ratio form runs, then its bits match the plain call.
#[test]
fn root_ratio_accepts_integer_widths_and_fractions() {
    use ricemath_combustion::{exhaust_velocity, exhaust_velocity_ratio};
    let expected = exhaust_velocity(1.5_f64, 288.0, 3000.0, 0.125).unwrap();
    let actual = exhaust_velocity_ratio((3_i64, 2_i64), 288_i32, 3000_i64, (1_i64, 8_i64)).unwrap();
    assert_eq!(actual.to_bits(), expected.to_bits());
    assert!(exhaust_velocity_ratio((3, 0), 288_i32, 3000_i64, (1, 8)).is_err());
    assert!(exhaust_velocity_ratio((3, 2), 9_007_199_254_740_993_i64, 3000_i32, (1, 8)).is_err());
}

// Given generated and handwritten functions, when readers scan them, then only handwritten code needs its own docs.
#[test]
fn documentation_readers_keep_handwritten_checks() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("documentation tools are omitted from the packaged crate");
        return;
    }
    let script = r"
import importlib.util
import pathlib
import subprocess
import sys
import tempfile
spec = importlib.util.spec_from_file_location('bibliography', 'tools/bibliography.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
with tempfile.TemporaryDirectory() as folder:
    root = pathlib.Path(folder)
    (root / 'src/generated').mkdir(parents=True)
    (root / 'src/generated/forms.rs').write_text('pub fn example_ratio() {}\n')
    (root / 'src/plain.rs').write_text('// no public function\n')
    assert module.public_functions(root) == {}
    command = [sys.executable, '-I', 'tools/lint/check_fn_docs.py', folder]
    assert subprocess.run(command, capture_output=True, check=False).returncode == 0
    (root / 'src/plain.rs').write_text('pub fn example() {}\n')
    assert set(module.public_functions(root)) == {'example'}
    result = subprocess.run(command, capture_output=True, check=False)
    assert result.returncode == 1
    assert b'example: missing' in result.stdout
spec = importlib.util.spec_from_file_location('check_pages', 'tools/check_pages.py')
pages = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pages)
with tempfile.TemporaryDirectory() as folder:
    generated = pathlib.Path(folder) / 'generated'
    generated.mkdir()
    (generated / 'forms.rs').write_text('pub fn example_ratio() {}\npub fn example_f32<T>() {}\n')
    lib = 'pub use a::{example_fn, example_ratio, example_f32, handwritten_ratio, handwritten_f32};'
    names = pages.root_functions(lib, generated)
    assert names == {'example_fn', 'handwritten_ratio', 'handwritten_f32'}
    faults = pages.check_functions('### example_fn\n\n**In plain words:** Does a thing.\n', names)
    assert len(faults) == 2, faults
    assert any('handwritten_ratio' in fault for fault in faults), faults
    assert any('handwritten_f32' in fault for fault in faults), faults
";
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
