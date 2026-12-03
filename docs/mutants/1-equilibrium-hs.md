Previously uncaught: 31; killed by this row: pending; equivalent: 7.

Locations below use the original production-source line numbers, which are unchanged.
The new unit tests exercise private root evaluation order and exact boundaries; the
integration tests exercise exact single-species enthalpy, workspace validation, and
restoration after two injected numerical failures. No production code is changed.

## Equivalent mutants

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| temperature_root, 73:21 | `>` to `>=` | When `fg` is zero the loop returns `good` before using the selected endpoint. |
| temperature_root, 86:41 | `>` to `>=` | The preceding `ft == 0` operand already accepts either signed zero. |
| temperature_root, 86:59 | `>` to `>=` | `fg` is nonzero because the loop returns immediately when it is zero. |
| temperature_root, 105:49 | `>` to `>=` | The preceding `ft == 0` operand already accepts either signed zero. |
| temperature_root, 105:67 | `>` to `>=` | Refinement starts with nonzero `fg` and returns before assigning any zero `ft` to it. |
| solve, 193:29 | `>` to `>=` | At equality both branches assign the identical tolerance value. |
| solve, 201:29 | `>` to `>=` | At equality both branches assign the identical tolerance value. |

## Timeout audit

| Location | Mutation | Loop limit |
|---|---|---|
| temperature_root, 82:25 | `-` to `/` | The outer `loop` has no iteration limit; the quotient can repeat a trial without reaching `end`, although refinement has a 30-step limit and the bracket solver has a 200-step limit. |
| temperature_root, 116:21 | `||` to `&&` | The outer `loop` has no iteration limit; a failed refinement can repeat forever because `refining` alone no longer exits, although each refinement has at most 30 steps. |

The bounded callback assertions in the new tests detect both changed paths without
waiting for a process timeout. The production loop is unchanged, as required.

## Validation

Mutation results and final gate result will be recorded after the runs finish.
