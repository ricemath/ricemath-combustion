# Worker notes: COMBUST-PYTHON-README-FOR-PYPI

Plan: rewrite python/README.md for PyPI users (8 sections, absolute links), set pyproject
description and [project.urls], move the Install section of docs/python.md to the top with a
build from source, and add python/tests/test_readme.py (runs the README example, text checks).
Keep the sections that python/tests/test_example.py requires in docs/python.md.

- Read pyproject, README, docs/python.md, wheels.yml, test_example.py, gate python steps.
- Wrote README (8 sections), pyproject description and urls, Install at top of docs/python.md,
  test_readme.py. Kept Status/Setup/... sections that test_example.py needs.
- Ruff through the rtk wrapper ignored the config; running full tools/gate.sh to check instead.
- 2026-12-08T16:27:19Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-0c718e7695a14bb0a9e5bf9a97ecd6a0.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py.
- 2026-12-08T16:28:20Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-0c718e7695a14bb0a9e5bf9a97ecd6a0.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py.
- 2026-12-08T16:29:20Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-0c718e7695a14bb0a9e5bf9a97ecd6a0.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py.
- 2026-12-08T16:30:20Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-0c718e7695a14bb0a9e5bf9a97ecd6a0.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py.
- 2026-12-08T16:31:21Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-0c718e7695a14bb0a9e5bf9a97ecd6a0.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py.
- 2026-12-08T16:32:21Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-0c718e7695a14bb0a9e5bf9a97ecd6a0.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py.
- tools/gate.sh exit 0, last line GATE GREEN; python tests 2262 passed incl. test_readme.py. Done.
