# WebAssembly module and JavaScript wrapper

## Status

| Part | Scope | Status |
|---|---|---|
| 1 | Numbered module ABI and native tests | Implemented |
| 2 | JavaScript wrapper | Planned |
| 3 | Types check and fixture replay in the gate | Planned |
| 4 | Wrapper guide and calculator example | Planned |

## Module ABI

Build: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-combustion-wasm`. The module has no imports and exports its linear `memory`. No wasm-bindgen or host callbacks are required.

Call `rm_combustion_wasm_args(count: u32) -> u32`, refresh the memory view, and write `count` f64 slots at its returned byte address. Then call `rm_combustion_wasm_call(function: u32) -> i32` or `rm_combustion_wasm_call_f32(function: u32) -> i32`. The latter rounds each floating input, including coefficients and options, to f32 before calling the core; outputs widen to f64. Integer and boolean slots retain their meaning.
Read `rm_combustion_wasm_result_ptr() -> u32` and `rm_combustion_wasm_result_len() -> u32` after success. Each result slot is f64. Read `rm_combustion_wasm_error_ptr() -> u32` for the C error detail on either outcome. Refresh JavaScript views after any allocating call; addresses belong to module state and are invalidated by the next allocation. Calls on one instance are sequential; state is per thread.
`rm_combustion_wasm_function_count() -> u32` returns 40. `rm_combustion_wasm_function_name(function: u32) -> u32`, `rm_combustion_wasm_status_name(status: i32) -> u32`, and `rm_combustion_wasm_version() -> u32` return addresses of static nul-terminated UTF-8 strings; an unknown function name returns zero.

### Record layout

Arguments follow Rust parameter order in the table. A slice consumes the remaining slots when it is the final argument; otherwise it has a preceding integer length. Empty final slices use no slots. Each `thermo` starts with a species count followed by NASA7 records: `t_low, t_mid, t_high, low[7], high[7]`. Coefficients are caller data; no species database is embedded. `system` is `thermo`, then length-prefixed row-major `formula`, then length-prefixed element totals `b`. `options` is `tol, max_iter`; no implicit defaults are inserted. Mutable slices contain their initial values, including the entire workspace. Their returned values follow the result fields, in argument order, without length prefixes. The caller knows their lengths from the arguments.
Integers through 2^53-1 use numerical f64 slots. Wider unsigned integers use their u64 bit pattern in an f64 slot (`f64::from_bits`); a future wrapper reads these with `BigInt`. On wasm32, an integer that cannot fit `usize` is a bad call. Booleans are exactly 0 or 1. Counts must be integers; neither the argument buffer nor the safe dispatcher accepts more than 16777216 slots. Workspace and matrix dimension overflow is rejected at the boundary.
Result abbreviations: `equilibrium = t, n_total, iterations`; `rocket = t_chamber, t_throat, pt_pc, t_exit, velocity_exit, area_ratio, cstar, cf, isp_vacuum`; `detonation = mach, p_ratio, rho_ratio, t_ratio`; `shock = mach, p_ratio, rho_ratio, t_ratio, p0_ratio`. These are the core field orders. All units and the numerical methods are those of the [C API](c-api.md).

### Status codes and detail

Zero is success. Core errors use the C code, including its C parameter position (pointer and length count separately), and the core field name. Status 100, named `bad_call`, means an unknown function, wrong count, malformed record, oversized list or integer overflow. Every failed call empties the result list; success clears the whole error detail. An oversized `args` request returns zero, clears both lists and sets detail.code to 100.
The detail record is the C library's `RmCombustionErrorDetail`, little endian: i32 `code` at byte 0, u32 `set` at 4, u64 `expected, found, index` at 8, 16, 24, f64 `expected_value, found_value` at 32, 40, nul-terminated `field[32]` at 48 and `reason[128]` at 80 (208 bytes total). Flags and core status names are documented in [C diagnostics](c-api.md#codes-and-diagnostics). Status 100 places its explanation in `reason`.

### Function numbers

| Number | Function | Arguments | Results |
|---|---|---|---|
| 0 | `equilibrium_work_len` | `elements, species` | workspace count |
| 1 | `mixture_cp_r` | `thermo, n, t` | scalar |
| 2 | `mixture_h_r` | `thermo, n, t` | scalar |
| 3 | `mixture_s_r` | `thermo, n, t, p_ratio` | scalar |
| 4 | `temperature_from_enthalpy` | `thermo, n, h_r` | scalar |
| 5 | `temperature_from_entropy` | `thermo, n, s_r, p_ratio` | scalar |
| 6 | `equilibrium_tp` | `system, t, p_ratio, options, n, work` | equilibrium, n, work |
| 7 | `equilibrium_hp` | `system, h_r, p_ratio, options, n, work` | equilibrium, n, work |
| 8 | `equilibrium_sp` | `system, s_r, p_ratio, options, n, work` | equilibrium, n, work |
| 9 | `solve_dense` | `n, a, b` | a, b |
| 10 | `mixture_u_r` | `thermo, n, t` | scalar |
| 11 | `flame_temperature_hp` | `thermo, reactants, t_reactants, products` | scalar |
| 12 | `flame_temperature_uv` | `thermo, reactants, t_reactants, products` | scalar |
| 13 | `explosion_pressure_ratio` | `reactants, t_reactants, products, t_products` | scalar |
| 14 | `flame_temperature_hp_loss` | `thermo, reactants, t_reactants, products, heat_loss_r` | scalar |
| 15 | `preheat_temperature_hp` | `thermo, reactants, products, t_flame` | scalar |
| 16 | `cj_detonation` | `gamma, q_rt` | detonation |
| 17 | `element_totals` | `formula, n, b` | b |
| 18 | `stoichiometric_ratio` | `valence, fuel, oxidizer` | scalar |
| 19 | `equivalence_ratio` | `valence, fuel, oxidizer, ratio` | scalar |
| 20 | `reaction_h_r` | `thermo, nu, t` | scalar |
| 21 | `reaction_ln_kp` | `thermo, nu, t` | scalar |
| 22 | `reaction_s_r` | `thermo, nu, t` | scalar |
| 23 | `reaction_cp_r` | `thermo, nu, t` | scalar |
| 24 | `reaction_ln_kc` | `thermo, nu, t, p_ref` | scalar |
| 25 | `arrhenius_rate` | `a, b, ea_r, t` | scalar |
| 26 | `reverse_rate_constant` | `kf, ln_kc` | scalar |
| 27 | `rate_of_progress` | `kf, kr, conc, nu` | scalar |
| 28 | `frozen_gamma` | `thermo, n, t` | scalar |
| 29 | `frozen_sound_speed` | `thermo, n, molar_mass, t` | scalar |
| 30 | `rocket_frozen` | `thermo, n, molar_mass, t_c, pc_pe` | rocket |
| 31 | `characteristic_velocity` | `gamma, r_specific, t_c` | scalar |
| 32 | `thrust_coefficient` | `gamma, pe_pc, ambient_pc, area_ratio` | scalar |
| 33 | `exhaust_velocity` | `gamma, r_specific, t_c, pe_pc` | scalar |
| 34 | `area_ratio_from_mach` | `gamma, mach` | scalar |
| 35 | `pressure_ratio_from_mach` | `gamma, mach` | scalar |
| 36 | `mach_from_area_ratio` | `gamma, area_ratio, supersonic` | scalar |
| 37 | `normal_shock` | `gamma, mach` | shock |
| 38 | `mach_from_shock_pressure_ratio` | `gamma, p2_p1` | scalar |
| 39 | `rocket_shifting` | `system, molar_mass, h_r, pc_ratio, pc_pe, options, n, work` | rocket, n, work |
