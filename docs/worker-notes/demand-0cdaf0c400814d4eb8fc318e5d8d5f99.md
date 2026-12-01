# COMBUST-FIXTURES-1-GENERATOR-DENSITY-OPTION

Add `--density K` to `tools/oracle/gen_fixtures.py` so K>1 writes denser fixture grids to `--out`, while K=1 stays byte-identical to today's fixtures except the generator sha256 in MANIFEST.

Why: long checks replay denser oracle rows between today's points. Default output and `tests/fixtures/` contents (except MANIFEST sha) must not change. No `src/` edits. Gate must end `GATE GREEN`.

Plan: read the generator grids and README, densify every grid and sampled count by inserting points between today's points, require `--out` when K>1, document in two sentences, refresh only the generator sha256 line.
