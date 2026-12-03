35 previously missed; 23 killed by this row; 12 equivalent.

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

## Coverage and verification

| Caught locations from the original list | Regression |
|---|---|
| equilibrium_tp:184 | `trace_at_threshold_uses_weighted_convergence_size` checks the two-step convergence boundary. |
| step_factor:285,297 | `trace_growth_is_limited_but_decline_is_full` and `full_step_and_total_limit_boundaries` check trace equality and the full-step flag at magnitude two. |
| step_factor:290 (`-` to `/`, `>` to `<` or `==`), 291 (three mutations), 292 (`<` to `==` or `>`) | `trace_growth_is_limited_but_decline_is_full` checks exact half-step factors, decline and zero growth. |
| float:141,202 | `nan_flags_reject_finite_values_and_infinities` checks both types, signed zeros and infinities. |
| rocket_frozen:208 | `unity_chamber_exit_pressure_has_the_input_error` checks the exact error at pressure ratio one. |
| mach_from_area_ratio:328 (now 341) | `mach_search_requires_a_strict_bracket_at_its_limit` checks the final endpoint status. |
| solver:60 | `nonfinite_endpoint_is_rejected_before_iteration` checks the error and exactly two evaluations. |
| solver:92 (`>` to `<` or `==`) | `bracket_width_uses_larger_endpoint_magnitude` checks both signs and exactly three evaluations at the width boundary. |
| common_range:56 (`>` to `<` or `==`), 59 (`<` to `>` or `==`), 63 | `intersection_selects_inner_bounds_and_rejects_touching_ranges` checks both orders, equal ranges, touching ranges and an empty set. |

The focused replay completed with 21 caught and the 12 equivalent survivors
above; its iteration filter reused prior caught cases. Together with the separate
Mach probe, these runs cover all 35 missed cases and all five timeout cases.
The extra caught cases include the existing exact square-root unit test for the
former timeout at `float:174`. All new tests finish below 0.1 seconds per suite.

The six-file command finds 580 current mutants, beyond the original task list.
Its first sweep was interrupted after 28 caught cases to prioritize the listed
cases. The final broad replay was interrupted after 19 cases
(19 caught, 0 missed, 0 timeouts): measured throughput could not complete
580 cases within the session's 40-minute limit. The complete 580-case sweep
remains unverified; the focused checks above cover the task's original 40 cases.

`tools/gate.sh` exits zero with final line `GATE GREEN`, using writable cache and
temporary directories under `target/`. The initial attempts exposed a full
system temporary filesystem and a read-only staticcheck cache; no project
configuration was changed to work around those environment restrictions.
