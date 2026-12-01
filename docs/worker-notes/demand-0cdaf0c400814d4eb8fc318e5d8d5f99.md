# COMBUST-FIXTURES-1-GENERATOR-DENSITY-OPTION

Add `--density K` to `tools/oracle/gen_fixtures.py` so K>1 writes denser fixture grids to `--out`, while K=1 stays byte-identical to today's fixtures except the generator sha256 in MANIFEST.

Why: long checks replay denser oracle rows between today's points. Default output and `tests/fixtures/` contents (except MANIFEST sha) must not change. No `src/` edits. Gate must end `GATE GREEN`.

Plan: read the generator grids and README, densify every grid and sampled count by inserting points between today's points, require `--out` when K>1, document in two sentences, refresh only the generator sha256 line.

Grids live in gen_fixtures.py (not formulas.py). mpmath is not installed here, so the full oracle cannot be run; K=1 must stay on the original write path so fixture bytes do not change. Next: add densify/grid and thread it through every numeric sample list.
- 2026-12-01T09:22:11Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-0cdaf0c400814d4eb8fc318e5d8d5f99.md.
- 2026-12-01T09:23:11Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-0cdaf0c400814d4eb8fc318e5d8d5f99.md.
- 2026-12-01T09:24:11Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: docs/worker-notes/demand-0cdaf0c400814d4eb8fc318e5d8d5f99.md.
- 2026-12-01T09:25:12Z launcher: no commit for 60 s; 300 s elapsed. Files changed so far: docs/worker-notes/demand-0cdaf0c400814d4eb8fc318e5d8d5f99.md.
- 2026-12-01T09:26:12Z launcher: no commit for 60 s; 360 s elapsed. Files changed so far: docs/worker-notes/demand-0cdaf0c400814d4eb8fc318e5d8d5f99.md.
- 2026-12-01T09:27:12Z launcher: no commit for 60 s; 420 s elapsed. Files changed so far: docs/worker-notes/demand-0cdaf0c400814d4eb8fc318e5d8d5f99.md.
- 2026-12-01T09:28:12Z launcher: no commit for 60 s; 480 s elapsed. Files changed so far: docs/worker-notes/demand-0cdaf0c400814d4eb8fc318e5d8d5f99.md.
- 2026-12-01T09:29:12Z launcher: no commit for 60 s; 541 s elapsed. Files changed so far: docs/worker-notes/demand-0cdaf0c400814d4eb8fc318e5d8d5f99.md.
- 2026-12-01T09:30:12Z launcher: no commit for 60 s; 601 s elapsed. Files changed so far: docs/worker-notes/demand-0cdaf0c400814d4eb8fc318e5d8d5f99.md.
- 2026-12-01T09:31:12Z launcher: no commit for 60 s; 661 s elapsed. Files changed so far: docs/worker-notes/demand-0cdaf0c400814d4eb8fc318e5d8d5f99.md.
- 2026-12-01T09:32:13Z launcher: no commit for 60 s; 721 s elapsed. Files changed so far: docs/worker-notes/demand-0cdaf0c400814d4eb8fc318e5d8d5f99.md.
- 2026-12-01T09:33:13Z launcher: no commit for 60 s; 781 s elapsed. Files changed so far: docs/worker-notes/demand-0cdaf0c400814d4eb8fc318e5d8d5f99.md.
- 2026-12-01T09:34:13Z launcher: no commit for 60 s; 841 s elapsed. Files changed so far: docs/worker-notes/demand-0cdaf0c400814d4eb8fc318e5d8d5f99.md.
- 2026-12-01T09:36:13Z launcher: no commit for 60 s; 962 s elapsed. Files changed so far: docs/worker-notes/demand-0cdaf0c400814d4eb8fc318e5d8d5f99.md.
- 2026-12-01T09:37:13Z launcher: no commit for 60 s; 1022 s elapsed. Files changed so far: docs/worker-notes/demand-0cdaf0c400814d4eb8fc318e5d8d5f99.md.
- 2026-12-01T09:38:13Z launcher: no commit for 60 s; 1082 s elapsed. Files changed so far: docs/worker-notes/demand-0cdaf0c400814d4eb8fc318e5d8d5f99.md.
- 2026-12-01T09:39:14Z launcher: no commit for 60 s; 1142 s elapsed. Files changed so far: docs/worker-notes/demand-0cdaf0c400814d4eb8fc318e5d8d5f99.md.
