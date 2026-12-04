Plan: cargo-mutants is not usable here (needs approval), so I analysed the 29 mutants by hand.
Only the kf/kr guards in src/reaction.rs can be told apart by a test; the rest are equivalent.
I write tests/mutants_3_reaction_equilibrium_hs.rs and docs/mutants/3-reaction-equilibrium-hs.md.
Then I run cargo test and tools/gate.sh.
