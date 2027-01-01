//! Regression checks for language parity and exported C names.
use std::process::Command;

fn check(script: &str) {
    // Repository tools are outside the published crate, as in tests/gate_scope.rs.
    if !std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools/check_language_functions.py")
        .is_file()
    {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run parity regression");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn removed_function_names_language_and_function() {
    check(
        r"
import runpy
m = runpy.run_path('tools/check_language_functions.py')
for language in m['LANGUAGES']:
    have = {language: {'mixturecpr', 'mixturehr'}}
    assert m['self_test'](['mixture_cp_r', 'mixture_h_r'], have) == []
    lost = m['absent'](['mixture_cp_r', 'mixture_h_r'], {language: {'mixturehr'}})
    assert m['check'](lost, [], set()) == [f'{language}: mixture_cp_r is absent']
",
    );
}

#[test]
fn implemented_gap_fails_until_write_and_gaps_only_shrink() {
    check(
        r"
import runpy
import tempfile
from pathlib import Path
m = runpy.run_path('tools/check_language_functions.py')
with tempfile.TemporaryDirectory() as folder:
    path = Path(folder) / 'language_gaps'
    m['write_gaps'](path, {('go', 'mixture_cp_r')}, [])
    gaps = m['read_gaps'](path)
    assert gaps == {('go', 'mixture_cp_r')}
    assert m['check'](set(), [], gaps) == ['go: mixture_cp_r is there: run --write']
    m['write_gaps'](path, {('go', 'mixture_h_r')}, [])
    assert m['read_gaps'](path) == set()
    assert m['check'](set(), [], m['read_gaps'](path)) == []
    assert m['check']({('go', 'mixture_h_r')}, [], set()) == ['go: mixture_h_r is absent']
",
    );
}

#[test]
fn reasons_and_variant_spellings_are_checked() {
    check(
        r"
import runpy
m = runpy.run_path('tools/check_language_functions.py')
assert 'mixturecprsingleuncertain' in m['spellings']('mixture_cp_r_f32_u')
lost = {('go', 'mixture_cp_r_u')}
assert m['check'](lost, [('go', '*_u', 'the name is MixtureCpRMeasured')], set()) == []
assert any('this is no reason' in x for x in m['check'](lost, [('go', '*_u', 'later')], set()))
assert m['check'](set(), [('go', '*_u', 'the name is MixtureCpRMeasured')], set()) == ['go: *_u: the exception is not necessary']
",
    );
}

#[test]
fn export_mismatches_are_reported_in_both_directions() {
    check(
        r"
import runpy
import subprocess
import tempfile
from pathlib import Path
m = runpy.run_path('tools/check_language_functions.py')
with tempfile.TemporaryDirectory() as folder:
    root = Path(folder)
    headers = root / 'capi/include'
    headers.mkdir(parents=True)
    header = headers / 'ricemath_combustion.h'
    header.write_text('int rm_combustion_present(void);\nint rm_combustion_absent(void);\n')
    source = root / 'exports.c'
    source.write_text('int rm_combustion_present(void) { return 0; }\nint rm_combustion_extra(void) { return 0; }\n')
    library = root / 'exports.so'
    subprocess.run(['cc', '-shared', '-fPIC', str(source), '-o', str(library)], check=True)
    assert m['exports'](root, str(library)) == ['rm_combustion_absent is in the header and not in the library', 'rm_combustion_extra is in the library and not in the header']
    header.write_text('int rm_combustion_present(void);\nint rm_combustion_extra(void);\n')
    assert m['exports'](root, str(library)) == []
",
    );
}

#[test]
fn comments_macros_and_test_sources_cannot_supply_function_names() {
    check(
        r"
import runpy
import tempfile
from pathlib import Path
m = runpy.run_path('tools/check_language_functions.py')
with tempfile.TemporaryDirectory() as folder:
    root = Path(folder)
    headers = root / 'capi/include'
    headers.mkdir(parents=True)
    (headers / 'ricemath_combustion.h').write_text('/* rm_combustion_comment(); */\n// rm_combustion_line();\n#define HELPER rm_combustion_macro()\nint rm_combustion_mixture_cp_r(void);\n')
    assert m['c_names'](root) == {'rm_combustion_mixture_cp_r'}
    assert m['functions'](root) == ['mixture_cp_r']
    go = root / 'go'
    (go / 'tests').mkdir(parents=True)
    (go / 'tests/decoy.go').write_text('func MixtureCpR() {}')
    (go / 'decoy_test.go').write_text('func MixtureCpR() {}')
    assert m['absent'](['mixture_cp_r'], {'go': m['names'](root, 'go')}) == {('go', 'mixture_cp_r')}
    (go / 'mixture.go').write_text('func MixtureCpR() {}')
    assert m['absent'](['mixture_cp_r'], {'go': m['names'](root, 'go')}) == set()
",
    );
}

#[test]
fn deferred_number_forms_require_the_plain_binding() {
    check(
        r"
import runpy
m = runpy.run_path('tools/check_language_functions.py')
forms = ['foo', 'foo_ratio', 'foo_i64', 'orphan_ratio']
assert m['absent'](forms, {'go': {'foo'}}) == {('go', 'orphan_ratio')}
assert m['absent'](forms, {'go': set()}) == {('go', n) for n in forms}
assert m['absent'](['foo_ratio'], {'go': {'foo'}}) == {('go', 'foo_ratio')}
",
    );
}
