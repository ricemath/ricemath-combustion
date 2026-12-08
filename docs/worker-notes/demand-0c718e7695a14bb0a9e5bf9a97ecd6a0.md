# Worker notes: COMBUST-PYTHON-README-FOR-PYPI

Plan: rewrite python/README.md for PyPI users (8 sections, absolute links), set pyproject
description and [project.urls], move the Install section of docs/python.md to the top with a
build from source, and add python/tests/test_readme.py (runs the README example, text checks).
Keep the sections that python/tests/test_example.py requires in docs/python.md.

- Read pyproject, README, docs/python.md, wheels.yml, test_example.py, gate python steps.
- Wrote README (8 sections), pyproject description and urls, Install at top of docs/python.md,
  test_readme.py. Kept Status/Setup/... sections that test_example.py needs.
- Ruff through the rtk wrapper ignored the config; running full tools/gate.sh to check instead.
