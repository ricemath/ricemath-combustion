Fix the post-check finding FURB143 in python/ci/replay_installed.py (redundant `or b""`).
Trim single-use variables there (complexity budget), behaviour unchanged. Then run ruff and tools/gate.sh.
