Plan: cargo-mutants is not usable here (needs approval), so I analysed the 29 mutants by hand.
Only the kf/kr guards in src/reaction.rs can be told apart by a test; the rest are equivalent.
I write tests/mutants_3_reaction_equilibrium_hs.rs and docs/mutants/3-reaction-equilibrium-hs.md.
Then I run cargo test and tools/gate.sh.
- 2026-12-04T02:40:58Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/mutants/3-reaction-equilibrium-hs.md, docs/worker-notes/demand-0fa4a4b29d8a4b55aa4cde86b77cf38b.md, tests/mutants_3_reaction_equilibrium_hs.rs.
- 2026-12-04T02:41:58Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/mutants/3-reaction-equilibrium-hs.md, docs/worker-notes/demand-0fa4a4b29d8a4b55aa4cde86b77cf38b.md, tests/mutants_3_reaction_equilibrium_hs.rs.
- 2026-12-04T02:42:59Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/mutants/3-reaction-equilibrium-hs.md, docs/worker-notes/demand-0fa4a4b29d8a4b55aa4cde86b77cf38b.md, tests/mutants_3_reaction_equilibrium_hs.rs.
- 2026-12-04T02:43:59Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/mutants/3-reaction-equilibrium-hs.md, docs/worker-notes/demand-0fa4a4b29d8a4b55aa4cde86b77cf38b.md, tests/mutants_3_reaction_equilibrium_hs.rs.
