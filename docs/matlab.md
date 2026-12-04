# MATLAB and Octave

## Status

The `ricemath.combustion` functions and Octave package are not published.
They call the C library through one MEX gateway. No species database is included:
the caller supplies thermodynamic callbacks, composition and coefficients.
The package archive contains a compiled MEX and is specific to its platform,
architecture and Octave ABI. Rebuild it for each destination.

## Build with Octave

Run these Linux commands from the repository root, as in `tools/gate.sh`:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-combustion-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex \
  -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_combustion_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_combustion_mex.mex
```

In Octave, from the same root:

```octave
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'), fullfile(pwd, 'matlab/pkg'));
eval(fileread('matlab/examples/example.m'));
archive = build_pkg(tempname(), which('ricemath_combustion_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-combustion');
ricemath.combustion.version()
```

Remove the checkout paths before using the installed package in the same session,
or start a fresh Octave session and run `pkg load ricemath-combustion`.
Use `pkg uninstall ricemath-combustion` to remove the installed package.
`build_pkg(out_dir, mex_file)` requires an output directory outside the checkout.
It stages `matlab/src`, the generated namespace, the supplied MEX, DESCRIPTION,
an INDEX from `python3 -I tools/matlab/gen_mex.py --list`, and both licence files.
It returns `out_dir/ricemath-combustion-0.1.0.tar.gz` and cleans its staging folder.
Python 3 is needed to build the package; installation needs only Octave >= 8.0.0.
The package tests use a temporary prefix, architecture directory, package list and
configuration directory; they never install into the user's package collection.

## Build with MATLAB

Build the Rust static library first. On Linux, run this in MATLAB from the root:

```octave
mex('-R2018a', 'CFLAGS=$CFLAGS -std=c99', '-Icapi/include', '-Imatlab/src', ...
    '-Imatlab/generated', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_combustion_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_combustion_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

Library suffixes and system link flags vary by platform. The gate does not run
MATLAB, and no MATLAB licence is available to it. Per owner decision D54,
MATLAB compilation and `checkcode` are owner checks. The Octave `pkg` builder
is an Octave utility; MATLAB users use the source paths and MATLAB-built MEX.

## API

Each call below is fully qualified. Computation C exports have the prefix
`rm_combustion_`; each listed computation also has a `_f32` C export.
`double` selects f64; any `single` numeric input (including numeric struct fields
for slice calls) selects f32 for the entire call. Mixed inputs are converted.
Scalar-only functions accept full real arrays, broadcast singleton dimensions,
and return arrays of the broadcast shape, including empty arrays. Structured
scalar results are structs of arrays. Slice functions take real vectors, return
buffers as columns, and require matrices flattened in C row order, for example
`reshape(A.', [], 1)`. Integers, counts and booleans must satisfy their declared
domains. Complex and sparse inputs are rejected.

`thermo` is a struct array with `t_low`, `t_high` (K), and a function handle
`eval(kind, t)`. Kinds 0, 1, 2, 3 request cp/R, h/(RT), s/R, g/(RT).
`system` contains `thermo`, row-order `formula`, and element totals `b`.
`options` contains `tol` and `max_iter`; usual defaults are `sqrt(eps)` and 200
(use single precision epsilon for f32). Workspace is allocated automatically.
Equilibrium and shifting rocket results include the updated mole column `n`;
workspace and the dense solver's modified matrix are not returned.

Temperatures are K, molar masses kg/mol, `r_specific` J/(kg K), and pressure
arguments are ratios. With moles in mol, mixture cp/R and s/R are mol and h/R
and u/R are mol K. Reaction inputs use signed stoichiometric coefficients.
`isp_vacuum` is a velocity (m/s). See [the C contract](c-api.md) and
[the specs](../spec/) for units, domains and check order for each function.

The result labels in the table expand to these struct fields:

- Equilibrium: `t`, `n_total`, `iterations`, `n`.
- Rocket: `t_chamber`, `t_throat`, `pt_pc`, `t_exit`, `velocity_exit`,
  `area_ratio`, `cstar`, `cf`, `isp_vacuum`; shifting also includes `n`.
- Shock: `mach`, `p_ratio`, `rho_ratio`, `t_ratio`, `p0_ratio`.
- Detonation: `mach`, `p_ratio`, `rho_ratio`, `t_ratio`.

| C export (also `_f32` except version) | MATLAB call and arguments | Result / fields |
|---|---|---|
| `rm_combustion_area_ratio_from_mach` | `ricemath.combustion.area_ratio_from_mach(gamma, mach)` | Numeric value / array |
| `rm_combustion_arrhenius_rate` | `ricemath.combustion.arrhenius_rate(a, b, ea_r, t)` | Numeric value / array |
| `rm_combustion_characteristic_velocity` | `ricemath.combustion.characteristic_velocity(gamma, r_specific, t_c)` | Numeric value / array |
| `rm_combustion_cj_detonation` | `ricemath.combustion.cj_detonation(gamma, q_rt)` | Detonation |
| `rm_combustion_element_totals` | `ricemath.combustion.element_totals(formula, n, b_len)` | Element-total column `b` |
| `rm_combustion_equilibrium_hp` | `ricemath.combustion.equilibrium_hp(system, h_r, p_ratio, options, n)` | Equilibrium |
| `rm_combustion_equilibrium_sp` | `ricemath.combustion.equilibrium_sp(system, s_r, p_ratio, options, n)` | Equilibrium |
| `rm_combustion_equilibrium_tp` | `ricemath.combustion.equilibrium_tp(system, t, p_ratio, options, n)` | Equilibrium |
| `rm_combustion_equilibrium_work_len` | `ricemath.combustion.equilibrium_work_len(elements, species)` | Workspace count |
| `rm_combustion_equivalence_ratio` | `ricemath.combustion.equivalence_ratio(valence, fuel, oxidizer, ratio)` | Numeric value / array |
| `rm_combustion_exhaust_velocity` | `ricemath.combustion.exhaust_velocity(gamma, r_specific, t_c, pe_pc)` | Numeric value / array |
| `rm_combustion_explosion_pressure_ratio` | `ricemath.combustion.explosion_pressure_ratio(reactants, t_reactants, products, t_products)` | Numeric value / array |
| `rm_combustion_flame_temperature_hp` | `ricemath.combustion.flame_temperature_hp(thermo, reactants, t_reactants, products)` | Numeric value / array |
| `rm_combustion_flame_temperature_hp_loss` | `ricemath.combustion.flame_temperature_hp_loss(thermo, reactants, t_reactants, products, heat_loss_r)` | Numeric value / array |
| `rm_combustion_flame_temperature_uv` | `ricemath.combustion.flame_temperature_uv(thermo, reactants, t_reactants, products)` | Numeric value / array |
| `rm_combustion_frozen_gamma` | `ricemath.combustion.frozen_gamma(thermo, n, t)` | Numeric value / array |
| `rm_combustion_frozen_sound_speed` | `ricemath.combustion.frozen_sound_speed(thermo, n, molar_mass, t)` | Numeric value / array |
| `rm_combustion_mach_from_area_ratio` | `ricemath.combustion.mach_from_area_ratio(gamma, area_ratio, supersonic)` | Numeric value / array |
| `rm_combustion_mach_from_shock_pressure_ratio` | `ricemath.combustion.mach_from_shock_pressure_ratio(gamma, p2_p1)` | Numeric value / array |
| `rm_combustion_mixture_cp_r` | `ricemath.combustion.mixture_cp_r(thermo, n, t)` | Numeric value / array |
| `rm_combustion_mixture_h_r` | `ricemath.combustion.mixture_h_r(thermo, n, t)` | Numeric value / array |
| `rm_combustion_mixture_s_r` | `ricemath.combustion.mixture_s_r(thermo, n, t, p_ratio)` | Numeric value / array |
| `rm_combustion_mixture_u_r` | `ricemath.combustion.mixture_u_r(thermo, n, t)` | Numeric value / array |
| `rm_combustion_normal_shock` | `ricemath.combustion.normal_shock(gamma, mach)` | Shock |
| `rm_combustion_preheat_temperature_hp` | `ricemath.combustion.preheat_temperature_hp(thermo, reactants, products, t_flame)` | Numeric value / array |
| `rm_combustion_pressure_ratio_from_mach` | `ricemath.combustion.pressure_ratio_from_mach(gamma, mach)` | Numeric value / array |
| `rm_combustion_rate_of_progress` | `ricemath.combustion.rate_of_progress(kf, kr, conc, nu)` | Numeric value / array |
| `rm_combustion_reaction_cp_r` | `ricemath.combustion.reaction_cp_r(thermo, nu, t)` | Numeric value / array |
| `rm_combustion_reaction_h_r` | `ricemath.combustion.reaction_h_r(thermo, nu, t)` | Numeric value / array |
| `rm_combustion_reaction_ln_kc` | `ricemath.combustion.reaction_ln_kc(thermo, nu, t, p_ref)` | Numeric value / array |
| `rm_combustion_reaction_ln_kp` | `ricemath.combustion.reaction_ln_kp(thermo, nu, t)` | Numeric value / array |
| `rm_combustion_reaction_s_r` | `ricemath.combustion.reaction_s_r(thermo, nu, t)` | Numeric value / array |
| `rm_combustion_reverse_rate_constant` | `ricemath.combustion.reverse_rate_constant(kf, ln_kc)` | Numeric value / array |
| `rm_combustion_rocket_frozen` | `ricemath.combustion.rocket_frozen(thermo, n, molar_mass, t_c, pc_pe)` | Rocket |
| `rm_combustion_rocket_shifting` | `ricemath.combustion.rocket_shifting(system, molar_mass, h_r, pc_ratio, pc_pe, options, n)` | Rocket + `n` |
| `rm_combustion_solve_dense` | `ricemath.combustion.solve_dense(n, a, b)` | Solution column `b` |
| `rm_combustion_stoichiometric_ratio` | `ricemath.combustion.stoichiometric_ratio(valence, fuel, oxidizer)` | Numeric value / array |
| `rm_combustion_temperature_from_enthalpy` | `ricemath.combustion.temperature_from_enthalpy(thermo, n, h_r)` | Numeric value / array |
| `rm_combustion_temperature_from_entropy` | `ricemath.combustion.temperature_from_entropy(thermo, n, s_r, p_ratio)` | Numeric value / array |
| `rm_combustion_thrust_coefficient` | `ricemath.combustion.thrust_coefficient(gamma, pe_pc, pa_pc, area_ratio)` | Numeric value / array |
| `rm_combustion_version` | `ricemath.combustion.version()` | Version text |

`rm_combustion_error_kind` and `rm_combustion_error_kind_name` are used internally
by the gateway; diagnostics expose their values rather than separate MATLAB calls.

All computations support `result = ricemath.combustion.function(...)`, which
throws on failure, and `[result, err] = ricemath.combustion.function(...)`, which
returns `err = []` on success, or `result = []` and an error struct on a C failure.
The fixed `version()` helper has one output. Input conversion and broadcasting
errors can throw even in the two-output form.

Error identifiers are `ricemath:combustion:<kind_name>`: `invalid_input`,
`out_of_range`, `no_solution`, `no_convergence`, `singular`, `null_pointer`,
`panic`, `unknown_error` (or `unknown` for an unrecognized code).
The error struct contains `status` (full C code), `kind_name`, and `message`.
Use `bitand(err.status, 255)` for the numeric kind. `field` and `reason` are
present when nonempty in the C detail. Optional `expected`, `found`, `index`, `expected_value`,
and `found_value` exist only when the C detail marks them present; use `isfield`.
`index` carries the iteration count for convergence errors. Status encodes C
argument position as described in the C guide, including pointer/length slots.
Error state is local to the call.

## Bits

The wrapper calls the same Rust core through C. The native fixture replay
compares result bits, status kinds and diagnostic field names for f64 and f32
scalar records against a native Rust run. The current MATLAB replay reports
813 of 2196 records replayed and skips 28 slice functions; it does not establish
bit equality for those functions or their updated buffers. Shape and error tests
cover additional slice behavior. The replay prints its skipped function names.
This checks binding fidelity, not independent numerical accuracy. Callbacks must
return the same typed species values to preserve core bits; arbitrary MATLAB
arithmetic can round differently. Tests use existing generated synthetic fixtures.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the root; success ends with `GATE GREEN`.
The gate checks generated files with `python3 -I tools/matlab/gen_mex.py --check`,
runs `mh_style matlab/`, `mh_lint matlab/`, and `mh_metric --ci matlab/` when
installed, and checks the gateway C with strict compiler warnings, clang-tidy
and cppcheck when available. Never edit `matlab/generated/` by hand.
Lint exceptions require `%| pragma Justify(mh_metric, "<metric>", "<reason>");`
or `% mh:ignore_style -- <reason>`; do not suppress without a specific reason.

The gate builds the MEX and native fixture results, then runs all `test_*.m`
files through `matlab/tests/run_tests.m` and their Octave `%!test` blocks:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet \
  -p ricemath-combustion-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_COMBUSTION_RESULTS="$PWD/target/matlab/fixture_results.tsv" \
  octave --no-gui --no-window-system --norc --quiet --eval \
  "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` compares the script and output blocks below byte for byte and
reports the output line on mismatch. It also checks every `--list` function
appears in the guide. `test_pkg.m` builds, installs, loads, calls and uninstalls
the archive in a temporary environment, verifies the loaded MEX and namespace
come from that environment, and cleans up with `onCleanup`. These tests run
in under one minute. The example's coefficients and inputs are illustrative,
not thermodynamic data for a real substance.

## Example

```matlab
% Checked MATLAB/Octave example with illustrative caller inputs.
% Copyright (c) 2026 Kevin J. Rice
ratio = ricemath.combustion.pressure_ratio_from_mach(1.4, 2);
fprintf('pressure ratio = %.12g\n', ratio);
rate = ricemath.combustion.arrhenius_rate(1e7, 0.5, 5000, 1200);
fprintf('rate constant = %.12g\n', rate);
solution = ricemath.combustion.solve_dense(2, [2, 0, 0, 4], [6, 8]);
fprintf('dense solution = %.12g %.12g\n', solution);
th = struct('t_low', 200, 't_high', 6000, 'eval', @(kind, t) 3.5);
cp_r = ricemath.combustion.mixture_cp_r(th, 2, 1000);
fprintf('mixture Cp/R = %.12g\n', cp_r);
shock = ricemath.combustion.normal_shock(single(1.4), single(2));
fprintf('shock Mach (single) = %.12g\n', shock.mach);
[value, err] = ricemath.combustion.pressure_ratio_from_mach(1, 2);
fprintf('error = %s, field = %s, empty result = %.12g\n', ...
        err.kind_name, err.field, isempty(value));
```

<!-- expected output of matlab/examples/example.m -->
```text
pressure ratio = 0.127804525463
rate constant = 5370692.42932
dense solution = 3 2
mixture Cp/R = 7
shock Mach (single) = 0.577350258827
error = invalid_input, field = gamma, empty result = 1
```
