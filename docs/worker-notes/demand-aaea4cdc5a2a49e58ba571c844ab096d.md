# Worker notes (COMBUST-USER-PAGES-HAVE-NO-INTERNAL-TEXT, fix pass)
- Plan: fix lint/bloat findings in tools/check_user_text.py only (remove unused import, shebang, tuple startswith, split public_files, Optional group checks).
- Run its self-test and the python3 check; do not run the whole gate.
- fix pass done: rewrote check tool; self-test and check run
