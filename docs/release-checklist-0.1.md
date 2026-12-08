# Release 0.1.0 checklist

## crates.io package

Output line of the gate step `crates.io package: file list and size`:

    crates.io package: 120 files, archive 292527 bytes

Extra paths in the `include` list of `Cargo.toml` (also in the tuple `EXTRA` of the gate step),
and the test that reads each:

| Path | Read by |
| --- | --- |
| `docs/metadata.toml` | `tests/doc_examples.rs`, `metadata_search_fields_meet_limits` |
| `docs/guide/` | `tests/doc_examples.rs`, `guide_pages_have_sections_and_matching_examples`, `readme_and_guide_links_resolve` |
| `PLAN.md`, `spec/`, `docs/validation-report.json`, `docs/c-api.md`, `docs/excel.md`, `docs/excel-xll.md`, `docs/go.md`, `docs/matlab.md`, `docs/perl.md`, `docs/python.md`, `docs/wasm.md` | `tests/doc_examples.rs`, `readme_and_guide_links_resolve` (link targets of `README.md` and the guide pages) |
| `tools/gate.sh` | `tests/lint_standard.rs`, `tests/fn_docs.rs` (the gate keeps its lint and documentation steps) |
| `tools/lint/` | `tests/lint_standard.rs` (`check_lints.py`), `tests/fn_docs.rs` (`check_fn_docs.py`) |

Because `tools/gate.sh` is an allowed extra path, the gate test for a path that is not allowed
uses `tools/oracle/gen_fixtures.py` instead.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-combustion`, Settings, Trusted Publishing: add GitHub with
   repository `ricemath/ricemath-combustion-rust`, workflow `release.yml`, environment
   `crates-io`.
2. GitHub, repository settings, Environments: make the environment `crates-io` with required
   reviewers.
3. For each later version: set `version` in `Cargo.toml`, then push the tag `v<version>`. The
   workflow publishes nothing for a version that is already on crates.io.

Proof (run once, not a gate step). Last line of `cargo package --allow-dirty --offline`:

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.23s

Last line of `cargo test --offline` in a copy of `package/ricemath-combustion-0.1.0/` of the cargo
target folder, in a temporary folder outside the repository (removed after the run):

    error: test failed, to rerun pass `--test doc_examples`

Open point: with `--no-fail-fast`, 31 test targets pass and 2 fail. A missing file does not cause
either failure, so the include list cannot correct them:

- `tests/doc_examples.rs`, `metadata_search_fields_meet_limits`: it reads `Cargo.toml` with
  `include_str!`. In the package that is the Cargo.toml that cargo writes, which puts `keywords`
  on many lines, and the line parser of the test finds no entries.
- `tests/lint_standard.rs`, `fixed_configuration_and_required_mutation_checks_pass`: it checks the
  workspace tables of the repository `Cargo.toml`, `.cargo/config.toml` and the C files of the
  other folders, which are not part of the crate.

These tests can be changed only by a row that may edit `tests/` (for example: skip the
repository-only checks when `Cargo.toml.orig` exists). This row may not change them.
