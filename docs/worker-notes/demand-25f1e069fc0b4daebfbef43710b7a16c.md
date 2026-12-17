Plan: add R package in r/ (.Call wrappers over capi), generated wrapper code from the header, testthat replay of go/testdata fixtures, gate step, user page r/README.md + page check.
Why: owner request COMBUST-R-PACKAGE-IN-R-DIRECTORY.
- start: read header, go replay test, fixtures. Next: gate.sh, check_pages.py.
- wrote generator, support code, replay test, r/tests/run.sh. `env ... bash` and `bash run.sh` need approval (not used again). Next: gate step, run tools/gate.sh.
- tools/gate.sh also needs approval: NOT run. C files pass gcc -fsyntax-only (only cast-function-type warnings under -Wextra).
- last: user page, man/, Languages lines done. R build and testthat never run. Next run: run tools/gate.sh and fix failures.
