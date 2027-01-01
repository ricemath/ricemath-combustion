//! Gap storage regressions use temporary trees and never change language sources.
use std::process::Command;

fn check(script: &str) {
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
        .expect("run gap storage regression");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn shared_function_has_separate_files_and_only_changed_language_is_written() {
    check(
        r"
import runpy
import tempfile
from pathlib import Path
m = runpy.run_path('tools/check_language_functions.py')
with tempfile.TemporaryDirectory() as folder:
    path = Path(folder) / 'tools/language_gaps'
    lost = {('go', 'shared'), ('java', 'shared'), ('go', 'another')}
    m['write_gaps'](path, lost, [])
    assert sorted(p.name for p in path.iterdir()) == ['go.txt', 'java.txt']
    head = '# Functions of the C header that this language does not have yet. Write them; add no line.\n'
    assert (path / 'go.txt').read_text() == head + 'another\nshared\n'
    assert (path / 'java.txt').read_text() == head + 'shared\n'
    assert m['read_gaps'](path) == lost
    other = path / 'java.txt'
    before = (other.read_bytes(), other.stat().st_mtime_ns, other.stat().st_ino)
    lost.remove(('go', 'shared'))
    assert m['check'](lost, [], m['read_gaps'](path)) == ['go: shared is there: run --write']
    m['write_gaps'](path, lost, [])
    assert (other.read_bytes(), other.stat().st_mtime_ns, other.stat().st_ino) == before
    assert (path / 'go.txt').read_text() == head + 'another\n'
    m['write_gaps'](path, lost, [])
    assert (other.read_bytes(), other.stat().st_mtime_ns, other.stat().st_ino) == before
",
    );
}

#[test]
fn write_never_adds_gaps_and_removes_empty_language_files() {
    check(
        r"
import runpy
import tempfile
from pathlib import Path
m = runpy.run_path('tools/check_language_functions.py')
with tempfile.TemporaryDirectory() as folder:
    path = Path(folder) / 'language_gaps'
    m['write_gaps'](path, {('go', 'shared'), ('java', 'shared')}, [])
    m['write_gaps'](path, {('go', 'new'), ('java', 'shared'), ('ada', 'new')}, [])
    assert m['read_gaps'](path) == {('java', 'shared')}
    assert not (path / 'go.txt').exists()
    assert not (path / 'ada.txt').exists()
    m['write_gaps'](path, {('go', 'shared'), ('java', 'shared')}, [('java', 'shared', 'alternate name')])
    assert list(path.iterdir()) == []
    m['write_gaps'](path, {('go', 'shared')}, [])
    assert m['read_gaps'](path) == set()
    assert m['check']({('go', 'shared')}, [], set()) == ['go: shared is absent']
",
    );
}

#[test]
fn wrong_filenames_and_legacy_list_are_errors_before_any_write() {
    check(
        r"
import runpy
import tempfile
from pathlib import Path
m = runpy.run_path('tools/check_language_functions.py')
with tempfile.TemporaryDirectory() as folder:
    path = Path(folder) / 'tools/language_gaps'
    m['write_gaps'](path, {('go', 'shared')}, [])
    before = (path / 'go.txt').read_bytes()
    for name in ['unknown.txt', 'go.md', 'go.txt.bak']:
        bad = path / name
        bad.write_text('shared\n')
        for operation in [lambda: m['read_gaps'](path), lambda: m['write_gaps'](path, set(), [])]:
            try:
                operation()
            except ValueError as error:
                assert name in str(error)
            else:
                raise AssertionError(name + ' was accepted')
        assert (path / 'go.txt').read_bytes() == before
        bad.unlink()
    old = path.with_suffix('.txt')
    old.write_text('shared: go\n')
    for operation in [lambda: m['read_gaps'](path), lambda: m['write_gaps'](path, set(), [])]:
        try:
            operation()
        except ValueError as error:
            assert 'git rm tools/language_gaps.txt' in str(error)
            assert 'python3 -I tools/check_language_functions.py --write' in str(error)
        else:
            raise AssertionError('legacy gap list was accepted')
    assert (path / 'go.txt').read_bytes() == before
",
    );
}

#[test]
fn different_languages_removing_the_same_function_merge_without_conflict() {
    check(
        r"
import runpy
import shutil
import subprocess
import tempfile
from pathlib import Path
m = runpy.run_path('tools/check_language_functions.py')
if shutil.which('git') is not None:
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        def git(*args):
            return subprocess.run(['git', '-C', str(root), *args], check=True, capture_output=True, text=True).stdout.strip()
        git('init', '--quiet')
        git('config', 'user.name', 'Gap regression')
        git('config', 'user.email', 'gap-test@example.invalid')
        git('config', 'commit.gpgsign', 'false')
        path = root / 'tools/language_gaps'
        lost = {('go', 'shared'), ('java', 'shared'), ('go', 'keep'), ('java', 'keep')}
        m['write_gaps'](path, lost, [])
        git('add', 'tools')
        git('commit', '--quiet', '-m', 'Initial gaps')
        initial = git('rev-parse', 'HEAD')
        git('checkout', '--quiet', '-b', 'go')
        m['write_gaps'](path, lost - {('go', 'shared')}, [])
        git('add', 'tools')
        git('commit', '--quiet', '-m', 'Complete Go function')
        go_head = git('rev-parse', 'HEAD')
        git('checkout', '--quiet', '-b', 'java', initial)
        m['write_gaps'](path, lost - {('java', 'shared')}, [])
        git('add', 'tools')
        git('commit', '--quiet', '-m', 'Complete Java function')
        git('merge', '--quiet', '--no-edit', go_head)
        assert m['read_gaps'](path) == {('go', 'keep'), ('java', 'keep')}
        assert git('status', '--porcelain') == ''
else:
    print('SKIPPED: git is absent')
",
    );
}

#[test]
fn checker_reports_newly_implemented_function_and_write_updates_only_its_language() {
    check(
        r"
import contextlib
import io
import runpy
import sys
import tempfile
from pathlib import Path
m = runpy.run_path('tools/check_language_functions.py')
with tempfile.TemporaryDirectory() as folder:
    root = Path(folder)
    headers = root / 'capi/include'
    headers.mkdir(parents=True)
    (headers / 'ricemath_combustion.h').write_text('int rm_combustion_shared(void);\n')
    (root / 'go').mkdir()
    (root / 'java').mkdir()
    path = root / m['GAPS']
    m['main'].__globals__['ROOT'] = root
    def run(mode):
        sys.argv = ['check_language_functions.py', *mode]
        with contextlib.redirect_stdout(io.StringIO()) as output:
            try:
                m['main']()
            except SystemExit as error:
                return str(error)
        return output.getvalue()
    assert run(['--write']) == 'languages: good, 1 functions, 2 languages\n'
    assert m['read_gaps'](path) == {('go', 'shared'), ('java', 'shared')}
    other = path / 'java.txt'
    before = (other.read_bytes(), other.stat().st_mtime_ns)
    (root / 'go/bridge.go').write_text('func Shared() {}\n')
    assert run([]) == 'go: shared is there: run --write'
    assert run(['--write']) == 'languages: good, 1 functions, 2 languages\n'
    assert not (path / 'go.txt').exists()
    assert (other.read_bytes(), other.stat().st_mtime_ns) == before
    assert run([]) == 'languages: good, 1 functions, 2 languages\n'
    (root / 'tools/language_gaps.txt').write_text('shared: java\n')
    for mode in [[], ['--write']]:
        message = run(mode)
        assert 'git rm tools/language_gaps.txt' in message
        assert 'python3 -I tools/check_language_functions.py --write' in message
    assert (other.read_bytes(), other.stat().st_mtime_ns) == before
",
    );
}
