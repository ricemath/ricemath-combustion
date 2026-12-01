Continue the retained HP/SP implementation without changing the task plan.
Reproduce the f32 replay and xyz_air failures; repair only the permitted module and tests.
Preserve fixtures, TP solver, shared API, and all acceptance bounds.
Run focused tests and the declared gate; record results here.
Reproduced baseline: 3 passed, replay_f32 and xyz_air_sp_f32 fail with NoConvergence(400); implement the authorized relaxed warm retry.
Cold reconstruction at 1048 K fails even with relaxed tolerance; use TP workspace logarithms for a positive warm reconstruction before retrying.
All five focused tests now pass, including both f32 regressions; run the full gate next.
Focused replay passes all 44 HP and 20 SP rows per type plus error rows; full gate passed formatting, clippy, fixture integrity, and lint checks so far.
Finished: tools/gate.sh exited 0 with final line GATE GREEN; all five HP/SP tests passed in std and no_std, plus fixture integrity, lint, docs, and microcontroller build. Only equilibrium_hs source and required worker notes changed during this continuation.
