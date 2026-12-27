Plan: edit .github/workflows/ci.yml (and other gate jobs) to run in the pinned gate image, drop tool installs from gate-setup.sh, update gate-prerequisites.mjs cases. Not touching tools/gate.sh. Running node --test on the prerequisites file.
Edited ci.yml, gate-setup.sh, gate-prerequisites.mjs. Running node --test on the prerequisites file next.
Done: 91/91 prerequisite tests pass. tools/gate.sh untouched. No other workflow runs gate.sh. Committing.
