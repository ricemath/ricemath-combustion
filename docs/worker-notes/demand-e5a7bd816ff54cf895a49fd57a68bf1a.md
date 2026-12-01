I will document the 14 public reaction and rocket functions using their existing specs and implementations.
I will preserve signatures, behavior, fixtures, and existing tests, and add runnable examples in rustdoc.
I will validate doctests, intra-doc links, and the declared project gate.
Read the plan, specs, and implementations; confirmed input checks, pressure-ratio directions, and root re-exports. Next I will replace only function rustdoc sections in the three assigned modules.
- 2026-12-01T18:17:33Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-e5a7bd816ff54cf895a49fd57a68bf1a.md.
Added Usage, Errors, Examples, and See also for all 14 functions, preserving summaries and implementation. Started the doctest run; next I will check links and the full gate.
The first doctest run passed 30 of 31 examples; characteristic_velocity needed an explicit f64 input for abs() type inference. Fixed it and checked the full spec tolerance text, including wider throat-field bounds.
