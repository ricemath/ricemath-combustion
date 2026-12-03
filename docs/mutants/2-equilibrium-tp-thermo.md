35 previously missed; counts pending the selected mutation runs.

Only test modules and the mutation integration test are changed. Locations below
refer to the task's original lines; Mach inversion checks now occur at 341 and 348.

## Equivalent mutations

| Location | Mutation | Code fact |
|---|---|---|
| equilibrium_tp:189 | `>` to `>=` | Equal nonnegative magnitudes select the same convergence size. |
| step_factor:287 | `>` to `>=` | Assigning an equal absolute magnitude leaves `big` unchanged. |
| step_factor:290 | `>` to `>=` | At equal finite steps the positive trace numerator divided by zero is infinity, which cannot lower `lam2`. |
| step_factor:292 | `<` to `<=` | Assigning an equal positive factor leaves `lam2` unchanged. |
| solver:68 | `<` to `<=` | Equal bracket endpoints give the same strict interior check and midpoint fallback. |
| solver:92 | `>` to `>=` | Equal absolute endpoint magnitudes produce the same width tolerance. |
| common_range:56 | `>` to `>=` | Assigning an equal lower bound leaves the intersection unchanged. |
| common_range:59 | `<` to `<=` | Assigning an equal upper bound leaves the intersection unchanged. |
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
