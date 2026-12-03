35 previously missed; counts pending the selected mutation runs.

Only test modules and the mutation integration test are changed. Locations below
refer to the task's original lines; Mach inversion checks now occur at 341 and 348.

## Equivalent mutations

| Location | Mutation | Code fact |
|---|---|---|
| equilibrium_tp:189 | `>` to `>=` | Equal nonnegative magnitudes select the same convergence size. |
| step_factor:277 | first `+` to `*` | Both `2 + 2 + 1` and `2 * 2 + 1` equal exactly five in both supported types. |
| step_factor:287 | `>` to `>=` | Assigning an equal absolute magnitude leaves `big` unchanged. |
| step_factor:290 | `-` to `+` in the predicate | When the predicates disagree, `abs(dj - dln) <= 2 abs(dln)`, so the positive trace cap cannot beat the existing total-step cap (or one). |
| step_factor:290 | `>` to `>=` | At equal finite steps the positive trace numerator divided by zero is infinity, which cannot lower `lam2`. |
| step_factor:292 | `<` to `<=` | Assigning an equal positive factor leaves `lam2` unchanged. |
| solver:68 | `<` to `<=` | Equal bracket endpoints give the same strict interior check and midpoint fallback. |
| solver:92 | `>` to `>=` | Equal absolute endpoint magnitudes produce the same width tolerance. |
| common_range:56 | `>` to `>=` | Assigning an equal lower bound leaves the intersection unchanged. |
| common_range:59 | `<` to `<=` | Assigning an equal upper bound leaves the intersection unchanged. |
| max_flux:249 | `>` to `>=` | The fixed golden-search brackets never reach exact width/tolerance equality in either supported precision (see reachability check below). |
| mach_from_area_ratio:335 (now 348) | `<` to `<=` | The extra multiplication follows the final bracket check and its result is never read. |

## Timeout audit

| Location | Mutation | Iteration limit and regression coverage |
|---|---|---|
| float:174 | replace f64 `sqrt` with zero | `max_flux` has no iteration limit and zero removes its positive stopping tolerance; the exact square-root unit test rejects the mutation. |
| max_flux:249 | `-` to `+` | There is no iteration limit; a positive sum can keep the loop running after the interval stops shrinking, and bounded-call flux tests reject it. |
| max_flux:249 | `-` to `/` | There is no iteration limit; a ratio near one cannot reach the tiny stopping tolerance, and bounded-call flux tests reject it. |
| max_flux:254 | `+` to `*` | There is no iteration limit; the changed trial point can prevent bracket contraction, and bounded-call flux tests reject it. |
| max_flux:254 | `+` to `-` | There is no iteration limit; the changed trial point can prevent bracket contraction, and bounded-call flux tests reject it. |

No production fix is included: the unbounded loop is `max_flux` in
`src/rocket_frozen.rs:249`.

## Golden-search equality reachability

The comparison changes behavior only at exact equality. An exhaustive f32 branch
walk visited 416,547 states without equality. For f64, `sqrt(EPSILON)` is exactly
2^-26; equality requires `hi = (hi - lo) * 2^26`. Searching depths 36 through 42
and pruning only intervals more than 1e-6 away from that candidate visited
4,865,845 states without equality; the pruning margin exceeds accumulated rounding
error after rescaling. Earlier depths cannot stop, and later depths already stop.
This checks branch choices independently of any particular flux function.

## Mach endpoint and focused-only survivor

`mach_search_requires_a_strict_bracket_at_its_limit` distinguishes `>` from `>=`
at `rocket_gamma.rs:341`: the area constructed at the last endpoint (Mach 2^65,
gamma 3) returns `NoSolution` with the current strict bracket rule, while the
mutation returns the endpoint root. This is a boundary limitation of the real
code; it is recorded without changing production behavior.

The separate four-case Mach probe also reported `rocket_gamma.rs:349`, `*` to
`+`, as missed when running only this integration test; that probe omits the
existing `tests/rocket_gamma.rs::area_round_trips_and_sonic_limit` coverage and
does not establish equivalence of the multiplication mutation.
