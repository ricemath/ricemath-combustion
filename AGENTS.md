# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, adjustments, design points D1 to D16, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md` (today: the documentation of mpmath, numpy and
   scipy; no text source was read for the formulas). To add a source: check its licence, then add
   a row to `PROVENANCE.md` first.
2. **Source denylist. Do not read, download, run or copy:** Numerical Recipes (any edition, book
   code or text), GSL and any other GPL or LGPL code. Free papers, reports and books may be read, but
   not a paid standard (see item 7).
3. No upstream code is ported. Write the Rust code new from the mathematics in the spec and the
   stub doc. Do not read the code of NASA CEA (Apache-2.0), Cantera (BSD-3-Clause) or another
   equilibrium or rocket program, and do not write their code from memory.
4. No species data in the crate. The thermodynamic data files of NASA and others have terms that
   are not checked (plan row THERMO-8: "check data terms"). The caller gives the coefficients. The
   test species in `tests/fixtures/species.tsv` are synthetic (elements X, Y, Z); they are made by
   the generator and are not the data of a real substance.
5. Dependencies of the library: `libm` only. No other dependency, no dev-dependency and no other
   ricemath crate without the owner's approval. Tests may call `libm`. Owner exception 2026-12-25: the library may also depend on the shared number crate (alias `num_core`): the checked copy in `vendor/generated/num-core/`, written only by the factory import step, with `[patch.crates-io]` until version 0.1.3 is published, then its registry version. No other dependency.
6. Code and comments name no build box, no person other than the copyright holder and the authors
   of cited sources, and no development branch.
7. Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures. A function whose only named source is a paid standard stays in the gap list with the reason "only a paid standard; closed by the owner's decision of 2026-12-25" and is not extended. Write "the formula is published in ..."; never write that a paper makes a work public domain.
8. A new public function comes with its entry in `docs/bibliography/functions.toml` and its method section in `docs/methods/<module>.md` (form in `docs/bibliography/README.md`). Run `python3 -I tools/bibliography.py --write`, then `--check`; the gate runs `--check`. A function that is not complete goes in `docs/missing-citations.txt`; `docs/bibliography/first-gaps.txt` only gets shorter.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py` from the definitions in
   `tools/oracle/formulas.py`. Never type a fixture value.
2. Rows may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture looks wrong, or
   a tolerance cannot be met with the stated method, report it in the commit message as `PLAN.md`
   ("Fixture rule for the rows") says. Do not "fix" the fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file and of the generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. A validation route must not call the code under test. Routes O and S (mpmath) and route X
   (numpy, scipy in float64) share no code with the crate. Route P is in the test files.
5. The fixture header names the generator, its version, the Python, mpmath, numpy and scipy
   versions, the date and the precision. The tolerance of each row is in the row; the rules are in
   the header and in the helper docs of `tests/common/`, not in a function test.
6. The generator needs mpmath, numpy and scipy (the owner-approved oracle environment). The gate
   does not run it and needs none of them.

## 3. One file set per row

1. A function row edits only its own module file (`src/<module>.rs`), creates its own test file
   (`tests/<module>.rs`) and edits its own spec file (`spec/<module>.yaml`). It adds nothing to
   `src/lib.rs`, `src/float.rs`, `src/error.rs`, `src/options.rs`, `src/outcome.rs`,
   `src/system.rs`, `src/thermo.rs`, `src/solver.rs`, the seed modules (`src/nasa7.rs`,
   `src/linalg.rs`, `src/mixture.rs`), `tests/common/`, `tools/`, `README.md`, `PLAN.md` or
   `Cargo.toml`. It may call the crate-internal helpers of those files.
2. The stub module doc gives the signatures, the input checks in their order and the method in its
   operation order. Keep them exactly.
3. When the functions of a spec exist, set `status: implemented` in it. `tools/check_specs.py`
   checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no
   `todo!()`, no `unimplemented!()`, no allocation in `src/`. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C and WebAssembly boundaries, each time with a `// SAFETY:` comment; the core crate keeps `#![forbid(unsafe_code)]`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`). A new file in the
   repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that a test compares (for example `docs/validation-report.json`) is committed by the row
   that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. A test file that uses `tests/common/` (`mod common;`) must call `common::replay`: every item of
   `tests/common/` is used by `replay`, so there is no dead code and no lint exception.
9. Unit tests inside `src/` also run in the no_std mode: they use the `Float` trait or `libm`, not
   the float methods of `std`. Test files in `tests/` may use `std`.

## 4. Lint standard v1

This crate follows lint standard v1 (`tools/lint/`). New code passes it, and no row weakens
`tools/lint/` or the lint tables of `Cargo.toml`.

1. The lint tables of the root `Cargo.toml` are fixed; each package has `[lints] workspace = true`.
2. An exception is `#[expect(<lint>, reason = "...")]` only, never `#[allow(...)]`, and it adds its
   line to `tools/lint/baseline.txt` in the same change. There is no noqa comment in a `.py` file.
3. The baseline only shrinks. `tools/lint/check_lints.py` (in the gate) checks all of this.
4. No slice indexing in `src/` (`indexing_slicing`): use iterators, `chunks_exact`,
   `split_at_mut`, `get`.

## 5. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read
   it), `via` (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, table, DOI or locator that you did not read. A
   missing locator is written `missing`. In the seed every citation is `read: none`: the formulas
   are written from the mathematics (ideal-gas thermodynamics, the Lagrange conditions of the Gibbs
   minimum, isentropic flow), and no report or book was on the machine of the seed session.

## 6. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing: the caller gives
   the work memory as slices. All transcendental math goes through `libm` (through the `Float`
   trait), so results are bit-identical on every platform.
3. Every public function has a spec in `spec/` with the routes O, X and P, tested through
   `tests/common/` and the test file of the spec.
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo
   `--offline --locked` and needs only cargo and python3 (standard library); `ruff` is used when it
   is installed.
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other
   project's tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.

8. The Perl dist `perl/` (Math::RiceMath::Combustion) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.

9. The MATLAB/Octave functions (`ricemath.combustion`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

10. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `COMBUSTION`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

11. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

12. Ada rows edit only `ada/` (the document row also `docs/ada.md` and `README.md`).
    This scaffold row also edits this item and the Ada steps of `tools/gate.sh`.
    Keep Ada 2022, warnings as errors, and `-ffp-contract=off`. The library has no
    Alire dependency; tests use AUnit. Use `SPARK_Mode => Off` for float units
    with a one-line reason. Other units use `On`. A lint exception uses paired
    `pragma Annotate (GNATcheck, Exempt_On, "rule", "reason");` and
    `pragma Annotate (GNATcheck, Exempt_Off, "rule");` at the smallest scope.
    Keep each subprogram within 80 lines and each row within 800 lines.
    Keep all build output under `target/ada`. Later Ada rows do not edit the gate.

## 7. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, adjustments, design points, routes, rows, later work |
| `src/float.rs`, `src/error.rs`, `src/options.rs`, `src/outcome.rs`, `src/thermo.rs`, `src/system.rs`, `src/solver.rs` | The shared API: the float trait, the error type and input checks, `Options`, `Equilibrium` and `Rocket`, the `Thermo` trait and `GAS_CONSTANT`, `System`, the private root solver (seed; rows do not edit) |
| `src/nasa7.rs`, `src/linalg.rs`, `src/mixture.rs` | The seed parts: NASA 7-term species, the dense solve, mixture properties and temperature inversions |
| `src/<module>.rs` | One module per row; the stub doc names its row, signatures, checks and method |
| `tests/common/` | Fixture reader, species table and replay helper (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values, the synthetic species and their MANIFEST |
| `tools/oracle/` | The oracle formulas (mpmath) and the fixture generator |
| `tools/lint/` | Lint standard v1: configuration, baseline and `check_lints.py` |
| `spec/` | One spec per function module |
| `docs/` | Generated reports (made by rows) |

## C library error details

The last argument is caller-owned error detail; null is allowed.
The fixed kind, kind-name and version functions have no detail argument.
`Fault` holds diagnostics; `finish` writes the whole detail once, then returns its code.
Check null pointers first, call the core, write successful outputs, then write detail.
The field is the core argument name, or the C argument name for a null pointer.
No error state is stored in the process or a thread.

## Language folders: kotlin, php, swift, vb

1. Each of `kotlin/`, `php/`, `swift/` and `vb/` has its package, its tests, its page (`README.md`) and its own `gate.sh`. A task of one language changes only its folder and its generator in `tools/`.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.
A Rust test that reads a joined file gets its text at run time from `python3 -I tools/parts.py --show NAME`
(std::process::Command, current_dir CARGO_MANIFEST_DIR): no `include_str!` and no read_to_string of a joined file,
because `cargo test --offline` must also pass in a fresh clone where `tools/parts.py --write` never ran.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base
does not have the file, `git rm` it), then run the same command. Never join both sides:
this brings back lines of finished functions.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio` (integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never edit a generated file. When you change a public function, run `--write` for its module, then `--join` when docs/number-forms.tsv exists.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal.
A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
