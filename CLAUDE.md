# Guidance for Claude in this repository

Read [AGENTS.md](AGENTS.md) first. It holds the source denylist, the fixture rule, the
one-file-set-per-row rule, the lint standard and the citation rule. They apply to every task here
and override convenience.

Short form: never type a fixture value; never read Numerical Recipes, GSL or other GPL/LGPL code;
do not read the code of NASA CEA, Cantera or another equilibrium program and do not write it from
memory; the crate holds no species data (the caller gives it); a function row edits only its own
module, test and spec files; put a new file in a folder, never in the repository root; use
`#[expect]` with a reason, never `#[allow]`; never write a citation locator you did not read; do
not publish or push; keep `tools/gate.sh` green (`GATE GREEN`).
