# worker notes
- Plan: remove task names, 'plan row' and private file names from src/ doc comments and public docs; add tools/check_user_text.py with self-test; add gate step.
- Gate: review failed on tools/gate.sh lint pairs (ruff-baseline). Fix tools/lint baseline for new file.
- done: src Status lines, annotations in check_user_text.py (ruff ANN)
- ruff clean, check_user_text self-test ok; next: check_lints, cargo test for changed src
- last: committed; focused tests fn_docs + lint_standard passed; checker self-test ok
