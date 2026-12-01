Plan: add # Usage/# Errors/# Examples/# See also rustdoc to 17 pub fns in 8 src files; docs only. Verify with cargo test --doc, cargo doc, tools/gate.sh.
Read sources/specs. Next: apply doc blocks to the 17 fns with a one-off script.
Doc blocks applied; running fmt, doc tests, cargo doc, gate.
- 2026-12-01T18:15:34Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-deb591ccd03f4cd3a0a7e6683f34b0b3.md, src/equilibrium_tp.rs, src/flame.rs, src/linalg.rs, src/mixture.rs, src/nasa7.rs, src/nasa9.rs, src/options.rs, src/outcome.rs.
Gate failed only on ambiguous rustdoc links (rocket_*); fixed with (), rerunning gate.
DONE: 17 fns documented; tools/gate.sh GATE GREEN.
