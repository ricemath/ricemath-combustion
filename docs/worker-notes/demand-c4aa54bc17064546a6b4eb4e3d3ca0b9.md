Fix the post-check finding FURB143 in python/ci/replay_installed.py (redundant `or b""`).
Trim single-use variables there (complexity budget), behaviour unchanged. Then run ruff and tools/gate.sh.
- 2026-12-09T00:58:05Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-c4aa54bc17064546a6b4eb4e3d3ca0b9.md, go/equilibrium_tp_test.go, go/flame.go, go/internal/fixture/fixture.go, go/mixture.go, go/nasa7.go, go/nasa9.go, go/options_part2_test.go, go/replay_test.go, python/ci/replay_installed.py, python/tests/test_pyo3_functions.py.
