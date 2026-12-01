I will document the 14 public reaction and rocket functions using their existing specs and implementations.
I will preserve signatures, behavior, fixtures, and existing tests, and add runnable examples in rustdoc.
I will validate doctests, intra-doc links, and the declared project gate.
Read the plan, specs, and implementations; confirmed input checks, pressure-ratio directions, and root re-exports. Next I will replace only function rustdoc sections in the three assigned modules.
- 2026-12-01T18:17:33Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-e5a7bd816ff54cf895a49fd57a68bf1a.md.
Added Usage, Errors, Examples, and See also for all 14 functions, preserving summaries and implementation. Started the doctest run; next I will check links and the full gate.
The first doctest run passed 30 of 31 examples; characteristic_velocity needed an explicit f64 input for abs() type inference. Fixed it and checked the full spec tolerance text, including wider throat-field bounds.
All 31 doctests now pass. The gate passed fixture/spec checks, formatting, clippy, and lint checks, and is running the full test suites. A source comparison was inconclusive because the base-file output was shortened; the edits themselves target rustdoc blocks only.
Verified all 14 functions have the four requested sections in order, Usage sections at most eight lines, and crate-root imports. Default-feature tests passed; no_std tests are finishing before the gate checks rustdoc links with warnings denied.
Both feature-mode test suites passed. The rustdoc gate found one ambiguous link because equilibrium_tp names both a module and a function; added function parentheses and will rerun the documentation check and gate.
The corrected rustdoc build passes with warnings denied. The final gate rerun has passed formatting, clippy, lint checks, and is repeating tests; no implementation, signature, fixture, spec, or test-file edits were made.
Complete: all 14 function docs are updated. Final tools/gate.sh ended GATE GREEN, including default/no_std tests, all 31 doctests, rustdoc with warnings denied, and the microcontroller build.
