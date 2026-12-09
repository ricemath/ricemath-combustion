# Release of the Python package pyrmathcombustion

The package `pyrmathcombustion` is published to PyPI by the job `publish` of
`.github/workflows/wheels.yml`. The job uses PyPI trusted publishing: no token and no secret.

The Python version follows the crate version: `version` in `python/pyproject.toml` is the same as
`version` in the root `Cargo.toml`. The first PyPI release is 0.1.1, the same as the crate, and its
tag is `py-v0.1.1`. The gate fails when the two versions differ (`tools/check_versions.py`).

## Steps

1. Bump `version` in `python/pyproject.toml` and in the root `Cargo.toml` (for example `0.1.2`).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main` (for example `py-v0.1.2`). The workflow builds the
   wheels, checks that the version equals the tag and publishes the wheels to PyPI.

The Rust tag `v*` does not start this workflow.

## Trusted publisher (set up once, before the first tag)

In PyPI, add a trusted publisher to the project `pyrmathcombustion` with these fields:

- PyPI project: `pyrmathcombustion`
- Owner: `ricemath`
- Repository: `ricemath-combustion`
- Workflow: `wheels.yml`
- Environment: `pypi`
