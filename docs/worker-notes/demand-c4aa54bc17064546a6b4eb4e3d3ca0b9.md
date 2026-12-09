# COMBUST-REFACTORY-11 worker notes
- Plan: clear the listed ruff, gocritic and errcheck findings in the 10 files, behaviour unchanged.
- Earlier note writes failed (commands refused by the permission check), so this file starts late.
- The repo Go config reports 0; gocritic tags diagnostic,style,performance plus errcheck check-blank reproduce the listed counts.
- Fixed (commit 4567db2d): 6 ruff sites (asyncio exec as in tools/lint/check_lints.py; noqa is banned), 10 Go sites. Next: relint, gate.
