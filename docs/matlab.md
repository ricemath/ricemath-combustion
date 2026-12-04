# MATLAB and Octave

## Status

The `ricemath.combustion` functions and Octave package are not published. They use one MEX gateway
for the C library; callers supply species data. Package archives contain a compiled MEX: rebuild
for each destination platform, architecture and Octave ABI.

## Build with Octave

From the repository root, use the gate's Linux build commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-combustion-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex \
  -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_combustion_capi.a -ldl -lpthread -lm \
  -o target/matlab/ricemath_combustion_mex.mex
```

Then in Octave, from the same root:

```octave
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'), fullfile(pwd, 'matlab/pkg'));
eval(fileread('matlab/examples/example.m'));
archive = build_pkg(tempname(), which('ricemath_combustion_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-combustion');
ricemath.combustion.version()
```

Remove checkout paths before using the installed package, or load it in a fresh Octave session.
Remove it with `pkg uninstall ricemath-combustion`. `build_pkg(out_dir, mex_file)` requires output
outside the checkout. It stages `matlab/src`, the generated namespace, MEX, DESCRIPTION, an INDEX
from `python3 -I tools/matlab/gen_mex.py --list`, and both licences, then removes staging files.
It returns `out_dir/ricemath-combustion-0.1.0.tar.gz`. Building requires Python 3; installation
requires Octave >= 8.0.0. Tests isolate the prefix, architecture directory, package list and configuration.

## Build with MATLAB

Build the Rust static library above first. From the root in MATLAB on Linux:

```octave
mex('-R2018a', 'CFLAGS=$CFLAGS -std=c99', '-Icapi/include', '-Imatlab/src', ...
    '-Imatlab/generated', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_combustion_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_combustion_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

Library suffixes and link flags vary by platform. The gate has no MATLAB licence and does not run
MATLAB. Compilation and `checkcode` are owner checks (D54). MATLAB uses source paths and its own
MEX; `build_pkg` is Octave only.

## API

Computation exports have prefix `rm_combustion_` and an additional `_f32` variant. `double` selects
f64; any `single` numeric input, including slice-call struct fields, selects f32 for the whole call.
Scalar-only functions broadcast full real arrays, preserve empty shapes and return structs of
arrays for structured results. Slice functions take real vectors and return columns. Flatten
matrices in C row order: `reshape(A.', [], 1)`. Counts, integers and booleans must satisfy their
domains; complex and sparse inputs are rejected.

`thermo` is a struct array with `t_low`, `t_high` (K), and `eval(kind, t)`; kinds 0–3 request cp/R,
h/(RT), s/R, g/(RT). `system` contains `thermo`, row-order `formula`, and element totals `b`.
`options` contains `tol` and `max_iter`; usual defaults are `sqrt(eps)` (of the selected precision)
and 200. Workspace is automatic; modified workspace and dense-solver matrices are not returned.
Temperatures are K, molar masses kg/mol, `r_specific` J/(kg K), and pressures are ratios. For moles
in mol, cp/R and s/R are mol; h/R and u/R are mol K. Reaction coefficients are signed. `isp_vacuum`
is m/s. See [C contract](c-api.md) and [specs](../spec/) for domains, units and check order.

Result labels below expand as follows:

- Equilibrium: `t`, `n_total`, `iterations`, `n` (updated mole column).
- Rocket: `t_chamber`, `t_throat`, `pt_pc`, `t_exit`, `velocity_exit`, `area_ratio`, `cstar`, `cf`, `isp_vacuum`; shifting adds `n`.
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

`rm_combustion_error_kind` and `rm_combustion_error_kind_name` are internal; diagnostics expose their values.
Computations support `result = ricemath.combustion.function(...)` (throws on failure) and
`[result, err] = ricemath.combustion.function(...)`: success returns `err = []`; C failure returns
`result = []` and an error struct. Conversion and broadcasting failures can still throw.
`version()` has one output. Identifiers are `ricemath:combustion:<kind_name>` with kinds
`invalid_input`, `out_of_range`, `no_solution`, `no_convergence`, `singular`, `null_pointer`,
`panic`, `unknown_error`, or `unknown` for an unrecognized code.
The error struct has `status` (full C code), `kind_name`, `message`; `bitand(err.status, 255)` gives
its numeric kind. Nonempty `field` and `reason` are included. Optional `expected`, `found`, `index`,
`expected_value`, `found_value` appear only when C detail marks them present: use `isfield`.
`index` is the iteration count for convergence errors. Status encodes argument position including
pointer/length slots (see C guide). Error state is local to each call.

## Bits

Native fixture replay checks f64/f32 scalar result bits, status kinds and diagnostic field names
against Rust. Current coverage is 813 of 2196 records; 28 skipped slice functions are printed.
Their bits and updated buffers are unverified; shape/error tests cover additional slice behavior.
This checks binding fidelity, not independent numerical accuracy. Callbacks must return the same
typed species values; MATLAB arithmetic can round differently. Fixtures are generated and synthetic.

## Lint and tests

Run `nice -n 10 tools/gate.sh`; success ends with `GATE GREEN`. It checks generation with
`python3 -I tools/matlab/gen_mex.py --check`; never hand-edit `matlab/generated/`. It runs installed
`mh_style matlab/`, `mh_lint matlab/`, `mh_metric --ci matlab/`, strict gateway C compiler warnings,
clang-tidy and cppcheck. Exceptions require a specific reason and syntax
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.
The gate builds native fixture results and runs all `test_*.m` Octave `%!test` blocks through
`matlab/tests/run_tests.m`. `test_docs.m` checks script/output blocks, reports mismatching output
line numbers and checks every `--list` function. `test_pkg.m` builds, installs, loads, calls and
uninstalls in a temporary environment, checks loaded paths and cleans up with `onCleanup`.
Both tests run under one minute. Example inputs are illustrative, not real substance data.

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
