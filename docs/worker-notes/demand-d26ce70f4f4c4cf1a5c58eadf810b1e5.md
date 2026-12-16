# Worker notes: COMBUST-X67 C and wasm part

- Plan: the X67 expansion file lists no built function, so add one line there for the C and wasm part and stop.
- Why: the task text says to do this when nothing is built. "Already present" functions are not "built".
- Next: add the line, run tools/gate.sh, commit.
- Line added and committed. tools/gate.sh was refused (approval required); not retried, so GATE GREEN is not verified.
- Last line: stopping. A search of tools/ and the Rust tests showed no step that names docs/expansion.
