# C library

`capi/` is an unpublished, thin C ABI over the Rust core. Its 83 exported functions
comprise 40 computations in `double` and `float` variants and three fixed helpers.
The wrapper has no thermodynamic or numerical formula of its own: it validates
boundary arguments, calls Rust, and copies results without changing their bits.
The same inputs and species callback results therefore give the bits of the Rust
result for the chosen precision. Species coefficients and composition come from
the caller; no species database is included.

## Build and link

From the repository root, build with:

```sh
cargo build --release -p ricemath-combustion-capi
```

The header is `capi/include/ricemath_combustion.h`. It supports C99 and C++11
(with `extern "C"`). On Linux, the build produces
`target/release/libricemath_combustion_capi.a` and
`target/release/libricemath_combustion_capi.so`.
These commands build and run the example with each library:

```sh
cc -std=c99 -I capi/include capi/examples/example.c \
  target/release/libricemath_combustion_capi.a -ldl -lpthread -lm -o target/example-static
target/example-static
cc -std=c99 -I capi/include capi/examples/example.c \
  -L target/release -lricemath_combustion_capi -o target/example-shared
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" target/example-shared
```

The static link includes the Rust runtime's system libraries. The shared link
requires the library on the runtime loader's search path; the command above sets
it for one invocation. Library filenames and system link flags depend on the
platform; these commands match the Linux gate.

Generate the header with `python3 -I tools/gen_capi.py`; do not edit it by hand.
`python3 -I tools/gen_capi.py --check` checks it against the ABI declarations in
`capi/src/lib.rs`. The gate also compares the header's names with exported symbols.

## Names and calling contract

Computation names are `rm_combustion_` followed by the Rust free-function name.
The unsuffixed function uses Rust `f64` / C `double`; `_f32` uses Rust `f32` /
C `float`, including corresponding struct types. The three fixed helpers have no
precision suffix. No C species-polynomial constructor is exported.

Slice arguments are pointer/`size_t` length pairs; lengths count elements, not
bytes. Required pointers must be non-null even for an empty slice. Supply aligned,
initialized, live buffers, with byte lengths representable by Rust `isize`.
Buffers, result structs, and error detail must be disjoint. Mutable buffers can
change on a core error; do not assume rollback. Read scalar or struct outputs only
after success. The final argument of a computation is optional caller-owned
`RmCombustionErrorDetail *detail`; pass `NULL` to omit it.

`RmCombustionThermo` holds `ctx`, inclusive temperature bounds `t_low`, `t_high`
in K, and `eval(ctx, kind, t)`. The callback kinds are 0 for `cp/R`, 1 for
`h/(R t)`, 2 for `s/R`, and 3 for `g/(R t)`. Bounds must be finite, positive,
and ordered; the callback must be non-null, return the requested property, and
must not unwind. The context may be null if the callback needs none. Keep the
callback and context valid throughout the call. Use `_f32` descriptors for float
computations. The callback supplies the species mathematics.

`RmCombustionSystem` borrows descriptors, a row-major element-by-species formula
matrix, and element totals `b`, each with its length. `RmCombustionOptions`
supplies `tol` and `max_iter`; there is no C default-options function. The Rust
defaults are `sqrt(EPSILON)` and 200, respectively. Equilibrium needs caller-owned
moles `n` and `work`; query `equilibrium_work_len` before allocating workspace.
All-positive finite starting moles request a warm start.

Units follow the Rust API: temperature in K, moles in mol, molar mass in kg/mol,
`r_specific` in J/(kg K), and pressure arguments as dimensionless ratios.
Mixture `cp_r` and `s_r` are in mol; `h_r` and `u_r` in mol K.
Reaction values use the caller's signed stoichiometric coefficients. See the
[Rust function guide](../README.md#find-a-function) and [specs](../spec/) for
individual domains, formulas, check order, and units.

Result structs mirror Rust fields: equilibrium gives `t`, `n_total`, `iterations`
and writes species moles to `n`. Rocket gives `t_chamber`, `t_throat`, `pt_pc`,
`t_exit`, `velocity_exit`, `area_ratio`, `cstar`, `cf`, `isp_vacuum`;
`isp_vacuum` is a velocity in m/s. Shock gives `mach`, `p_ratio`, `rho_ratio`,
`t_ratio`, `p0_ratio`; detonation gives the first four of these fields.

## Codes and diagnostics

Computations return `int32_t`: zero is success. For an error, the low byte is the
kind, obtained with `rm_combustion_error_kind(code)` (equivalently `code & 255`).
When an argument can be identified, `code = 256 * (position + 1) + kind`, where
`position = code / 256 - 1` is its zero-based C argument position, counting the
pointer and length separately. An unpositioned error has only its kind, so this
position expression returns -1. Nested system and option errors use the position
of the enclosing C argument; `detail.field` retains the core field name.
Required null pointers are checked first, in C argument order.

`rm_combustion_error_kind_name(code)` accepts the full code and returns a static,
nul-terminated name. Do not free or change it. The kind constants and names are:

| Constant suffix (`RM_COMBUSTION_`) | Kind | Name | Meaning |
|---|---|---|---|
| `OK` | 0 | `ok` | Success |
| `INVALID_INPUT` | 1 | `invalid_input` | Nonfinite, invalid domain, shape, or option |
| `OUT_OF_RANGE` | 2 | `out_of_range` | Temperature outside species bounds |
| `NO_SOLUTION` | 3 | `no_solution` | Requested state has no solution in the search range |
| `NO_CONVERGENCE` | 4 | `no_convergence` | Iteration limit reached |
| `SINGULAR` | 5 | `singular` | Zero pivot in the dense solve |
| `NULL_POINTER` | 6 | `null_pointer` | Required C pointer is null |
| `PANIC` | 7 | `panic` | Internal panic caught by the default `std` build |
| `UNKNOWN_ERROR` | 8 | `unknown_error` | Unrecognized core error |

An unrecognized low byte has name `unknown`. Panic catching requires the default
`std` feature and does not make invalid C pointers safe.

The header declares the complete diagnostic layout:

```c
typedef struct {
    int32_t code;
    uint32_t set;
    uint64_t expected, found, index;
    double expected_value, found_value;
    char field[32];
    char reason[128];
} RmCombustionErrorDetail;
```

`code` equals the return code. `field` and `reason` are nul-terminated UTF-8 text;
`field` is the core argument name, or the C argument name for a null pointer.
The wrapper writes the whole detail once per call, clearing it on success.
Unset fields are zero. Inspect `set` before interpreting a numeric field:
`RM_COMBUSTION_DETAIL_EXPECTED` (1), `FOUND` (2), `INDEX` (4),
`EXPECTED_VALUE` (8), and `FOUND_VALUE` (16) identify the corresponding members.
Each abbreviated flag here has the same `RM_COMBUSTION_DETAIL_` prefix.
A convergence error uses `index` for its iteration count. A zero numeric field
without its flag is not a diagnostic value. Error text crosses the boundary only
through this struct, not through stored error state.

## Threads

The library stores no process or thread error state. Each call uses caller-owned
buffers and detail, so independent calls can run concurrently. Give concurrent
calls disjoint writable memory and ensure any shared callback context is safe for
concurrent access. Static strings from the name and version helpers are immutable;
`rm_combustion_version()` returns the core version as a nul-terminated string.

## Function table

Each computation row below denotes two C functions: the exact name shown and its
`_f32` variant. Arguments are in declaration order, with C types in the header;
`detail` is the optional final argument. Unless stated otherwise, `out` is a
pointer receiving the result. The three helper rows denote one function each.

| C function | Arguments | Outputs | Rust function |
|---|---|---|---|
| `rm_combustion_equilibrium_work_len` | `elements, species, out, detail` | `out`: workspace count | `equilibrium_tp::equilibrium_work_len` |
| `rm_combustion_mixture_cp_r` | `thermo, thermo_len, n, n_len, t, out, detail` | `out`: scalar | `mixture::mixture_cp_r` |
| `rm_combustion_mixture_h_r` | `thermo, thermo_len, n, n_len, t, out, detail` | `out`: scalar | `mixture::mixture_h_r` |
| `rm_combustion_mixture_s_r` | `thermo, thermo_len, n, n_len, t, p_ratio, out, detail` | `out`: scalar | `mixture::mixture_s_r` |
| `rm_combustion_temperature_from_enthalpy` | `thermo, thermo_len, n, n_len, h_r, out, detail` | `out`: scalar | `mixture::temperature_from_enthalpy` |
| `rm_combustion_temperature_from_entropy` | `thermo, thermo_len, n, n_len, s_r, p_ratio, out, detail` | `out`: scalar | `mixture::temperature_from_entropy` |
| `rm_combustion_equilibrium_tp` | `system, t, p_ratio, options, n, n_len, work, work_len, out, detail` | `out`: equilibrium; `n`, `work` mutated | `equilibrium_tp::equilibrium_tp` |
| `rm_combustion_equilibrium_hp` | `system, h_r, p_ratio, options, n, n_len, work, work_len, out, detail` | `out`: equilibrium; `n`, `work` mutated | `equilibrium_hs::equilibrium_hp` |
| `rm_combustion_equilibrium_sp` | `system, s_r, p_ratio, options, n, n_len, work, work_len, out, detail` | `out`: equilibrium; `n`, `work` mutated | `equilibrium_hs::equilibrium_sp` |
| `rm_combustion_solve_dense` | `n, a, a_len, b, b_len, detail` | `b` solution; `a` overwritten | `linalg::solve_dense` |
| `rm_combustion_mixture_u_r` | `thermo, thermo_len, n, n_len, t, out, detail` | `out`: scalar | `flame::mixture_u_r` |
| `rm_combustion_flame_temperature_hp` | `thermo, thermo_len, reactants, reactants_len, t_reactants, products, products_len, out, detail` | `out`: scalar | `flame::flame_temperature_hp` |
| `rm_combustion_flame_temperature_uv` | `thermo, thermo_len, reactants, reactants_len, t_reactants, products, products_len, out, detail` | `out`: scalar | `flame::flame_temperature_uv` |
| `rm_combustion_explosion_pressure_ratio` | `reactants, reactants_len, t_reactants, products, products_len, t_products, out, detail` | `out`: scalar | `flame::explosion_pressure_ratio` |
| `rm_combustion_flame_temperature_hp_loss` | `thermo, thermo_len, reactants, reactants_len, t_reactants, products, products_len, heat_loss_r, out, detail` | `out`: scalar | `flame::flame_temperature_hp_loss` |
| `rm_combustion_preheat_temperature_hp` | `thermo, thermo_len, reactants, reactants_len, products, products_len, t_flame, out, detail` | `out`: scalar | `flame::preheat_temperature_hp` |
| `rm_combustion_cj_detonation` | `gamma, q_rt, out, detail` | `out`: detonation | `flame::cj_detonation` |
| `rm_combustion_element_totals` | `formula, formula_len, n, n_len, b, b_len, detail` | `b` element totals | `reaction::element_totals` |
| `rm_combustion_stoichiometric_ratio` | `valence, valence_len, fuel, fuel_len, oxidizer, oxidizer_len, out, detail` | `out`: scalar | `reaction::stoichiometric_ratio` |
| `rm_combustion_equivalence_ratio` | `valence, valence_len, fuel, fuel_len, oxidizer, oxidizer_len, ratio, out, detail` | `out`: scalar | `reaction::equivalence_ratio` |
| `rm_combustion_reaction_h_r` | `thermo, thermo_len, nu, nu_len, t, out, detail` | `out`: scalar | `reaction::reaction_h_r` |
| `rm_combustion_reaction_ln_kp` | `thermo, thermo_len, nu, nu_len, t, out, detail` | `out`: scalar | `reaction::reaction_ln_kp` |
| `rm_combustion_reaction_s_r` | `thermo, thermo_len, nu, nu_len, t, out, detail` | `out`: scalar | `reaction::reaction_s_r` |
| `rm_combustion_reaction_cp_r` | `thermo, thermo_len, nu, nu_len, t, out, detail` | `out`: scalar | `reaction::reaction_cp_r` |
| `rm_combustion_reaction_ln_kc` | `thermo, thermo_len, nu, nu_len, t, p_ref, out, detail` | `out`: scalar | `reaction::reaction_ln_kc` |
| `rm_combustion_arrhenius_rate` | `a, b, ea_r, t, out, detail` | `out`: scalar | `reaction::arrhenius_rate` |
| `rm_combustion_reverse_rate_constant` | `kf, ln_kc, out, detail` | `out`: scalar | `reaction::reverse_rate_constant` |
| `rm_combustion_rate_of_progress` | `kf, kr, conc, conc_len, nu, nu_len, out, detail` | `out`: scalar | `reaction::rate_of_progress` |
| `rm_combustion_frozen_gamma` | `thermo, thermo_len, n, n_len, t, out, detail` | `out`: scalar | `rocket_frozen::frozen_gamma` |
| `rm_combustion_frozen_sound_speed` | `thermo, thermo_len, n, n_len, molar_mass, molar_mass_len, t, out, detail` | `out`: scalar | `rocket_frozen::frozen_sound_speed` |
| `rm_combustion_rocket_frozen` | `thermo, thermo_len, n, n_len, molar_mass, molar_mass_len, t_c, pc_pe, out, detail` | `out`: rocket | `rocket_frozen::rocket_frozen` |
| `rm_combustion_characteristic_velocity` | `gamma, r_specific, t_c, out, detail` | `out`: scalar | `rocket_gamma::characteristic_velocity` |
| `rm_combustion_thrust_coefficient` | `gamma, pe_pc, pa_pc, area_ratio, out, detail` | `out`: scalar | `rocket_gamma::thrust_coefficient` |
| `rm_combustion_exhaust_velocity` | `gamma, r_specific, t_c, pe_pc, out, detail` | `out`: scalar | `rocket_gamma::exhaust_velocity` |
| `rm_combustion_area_ratio_from_mach` | `gamma, mach, out, detail` | `out`: scalar | `rocket_gamma::area_ratio_from_mach` |
| `rm_combustion_pressure_ratio_from_mach` | `gamma, mach, out, detail` | `out`: scalar | `rocket_gamma::pressure_ratio_from_mach` |
| `rm_combustion_mach_from_area_ratio` | `gamma, area_ratio, supersonic, out, detail` | `out`: scalar | `rocket_gamma::mach_from_area_ratio` |
| `rm_combustion_normal_shock` | `gamma, mach, out, detail` | `out`: shock | `rocket_gamma::normal_shock` |
| `rm_combustion_mach_from_shock_pressure_ratio` | `gamma, p2_p1, out, detail` | `out`: scalar | `rocket_gamma::mach_from_shock_pressure_ratio` |
| `rm_combustion_rocket_shifting` | `system, molar_mass, molar_mass_len, h_r, pc_ratio, pc_pe, options, n, n_len, work, work_len, out, detail` | `out`: rocket; `n`, `work` mutated | `rocket_shifting::rocket_shifting` |
| `rm_combustion_error_kind` | `code` | Low-byte kind (return value) | ABI helper |
| `rm_combustion_error_kind_name` | `code` | Static kind name (return value) | ABI helper |
| `rm_combustion_version` | `void` | Static version (return value) | `VERSION` |

## Example

[`capi/examples/example.c`](../capi/examples/example.c) is a C99 program using
only the standard C library and this API. It checks each successful return,
prints five computations from different modules (`%.15g`, `%.6g` for float, and `%zu` for the workspace count),
and deliberately passes an invalid gamma to demonstrate diagnostics.
The gate builds it against both static and shared libraries and compares each
output byte-for-byte with the block below. No oracle fixture values are embedded.

<!-- expected output of capi/examples/example.c -->
```text
solve_dense = 3, 2
equilibrium_work_len = 10
explosion_pressure_ratio = 5.33333333333333
characteristic_velocity = 1355.13104901334
arrhenius_rate_f32 = 8.10358e+06
error: code=257 kind=1 name=invalid_input position=0 field=gamma reason=must be finite and above the lower bound
```
