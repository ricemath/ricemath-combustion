# Notes demand-9ab823ccb2b94718b3ef7a4e7bbe7230
- Plan: point repository fields at ricemath/ricemath-combustion in root Cargo.toml, members, wasm/js/package.json.
- Add package.mjs checks (repository.url, homepage/bugs prefix, version, tarball strict text check).
- Fix old-repo lines in wasm/js/README.md; widen pyo3 guard if it blocks repository line.
- Run node --test wasm/tests/package.mjs and tools/gate.sh.
