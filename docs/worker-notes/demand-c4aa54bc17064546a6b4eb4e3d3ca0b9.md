# COMBUST-REFACTORY-11 worker notes
- Plan: clear the listed ruff, gocritic and errcheck findings in the 10 files, behaviour unchanged.
- Earlier note writes failed (commands refused by the permission check), so this file starts late.
- The repo Go config reports 0; gocritic tags diagnostic,style,performance plus errcheck check-blank reproduce the listed counts.
- Fixed (commit 4567db2d): 6 ruff sites (asyncio exec as in tools/lint/check_lints.py; noqa is banned), 10 Go sites. Next: relint, gate.
- 2026-12-09T00:35:03Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-c4aa54bc17064546a6b4eb4e3d3ca0b9.md, go/equilibrium_tp_test.go, go/flame.go, go/internal/fixture/fixture.go, go/mixture.go, go/nasa7.go, go/nasa9.go, go/options_part2_test.go, go/replay_test.go, python/ci/replay_installed.py, python/tests/test_pyo3_functions.py.
- 2026-12-09T00:36:04Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: docs/worker-notes/demand-c4aa54bc17064546a6b4eb4e3d3ca0b9.md, go/equilibrium_tp_test.go, go/flame.go, go/internal/fixture/fixture.go, go/mixture.go, go/nasa7.go, go/nasa9.go, go/options_part2_test.go, go/replay_test.go, python/ci/replay_installed.py, python/tests/test_pyo3_functions.py.
