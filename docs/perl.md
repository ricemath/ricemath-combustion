# Perl interface

## Status

`perl/` is the unpublished `Math::RiceMath::Combustion` distribution, version
0.1.1. It is not on CPAN. It contains no species database: callers supply species
callbacks and thermodynamic coefficients. Do not use the synthetic fixture
species as data for real substances.

## Why this route

FFI::Platypus calls the existing shared C library without an XS extension or a
second numerical implementation. Both precisions use the Rust core and its libm
math. The binding owns native argument buffers and a separate error detail for
each call. Equal inputs and callback results give the core's result bits;
Perl callbacks that evaluate their own mathematics need not match libm bits.
See [the C interface](c-api.md) for units, domains, validation order and ABI details.

## Setup

Use Perl 5.20 or later with FFI::Platypus 2.00 or later (the only runtime
dependency). The test suite also needs Test2::V0. From the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-combustion-capi
perl -Iperl/lib perl/examples/example.pl
```

The loader looks for `target/release/libricemath_combustion_capi.so` relative to
the checkout, or `.dylib` on macOS. Set `RICEMATH_COMBUSTION_LIB` to an absolute
shared-library path to override this, especially when using the distribution
outside the checkout. The C library is built separately and is not bundled in
the Perl tarball. Loading the Perl module is lazy: a missing library throws
`Math::RiceMath::Combustion::Error::LibraryNotFound` on the first native call.

To prepare the Perl distribution, run `perl Makefile.PL` from `perl/`, then
`make`, `make test`, or `make dist`. The repository tests also read repository
documents and native replay records; run the gate from the full checkout for
complete validation. Set the library override when working in another directory.
No package is uploaded by these commands.

## API

Nothing is exported by default. Import selected functions with
`use Math::RiceMath::Combustion qw(normal_shock);`, or call them by their fully
qualified names. Every name in `@EXPORT_OK` is listed below. Arguments are
positional, in the order shown; the `_f32` twin takes the same arguments, rounds
native inputs to binary32, and returns Perl numbers. Unsuffixed calls use
binary64. `equilibrium_work_len` returns an integer in either precision.
`supersonic` is the integer selector 0 or 1. Scalar counts are nonnegative integers.

Slices are array references. `thermo` is an array reference of species hash
references, each with `t_low`, `t_high`, `eval`, and optional `ctx`. Temperature
bounds are inclusive, positive and finite. The `eval` coderef receives
`($ctx, $kind, $t)` and returns `cp/R`, `h/(R t)`, `s/R`, or `g/(R t)` for kinds
0, 1, 2, or 3. Callbacks must return valid numbers without throwing exceptions.
Keep callback state valid throughout the call.

`system` is a hash reference with `thermo`, `formula`, and `b`; `formula` is the
flat row-major element-by-species matrix, and `b` contains element totals.
`options` is a hash reference with `tol` and `max_iter`; pass both explicitly
(the Rust defaults are `sqrt(EPSILON)` for the chosen precision and 200).
Allocate `work` as `[(0) x equilibrium_work_len($elements, $species)]` and `n` as
an array with one entry per species. Positive finite starting moles request a
warm start. Supply distinct arrays for writable buffers.

`solve_dense` updates `a` (row-major matrix) and `b`; `element_totals` updates
`b`; equilibrium functions and `rocket_shifting` update `n` and `work`.
These mutations can also occur on native errors. Other input arrays are copied
without updates. Void functions return no value; results with fields are hash
references, shared by both precisions.

Temperatures are K, moles mol, molar masses kg/mol, and `r_specific` J/(kg K).
Pressure arguments are dimensionless ratios. Mixture `cp_r` and `s_r` are in mol,
`h_r` and `u_r` in mol K. Reaction functions take signed coefficients `nu`.
`ambient_pc` is ambient pressure divided by chamber pressure (C name `pa_pc`).
`isp_vacuum` is a velocity in m/s. The function specs describe remaining domains
and the rate-constant units implied by the caller's concentrations and reaction.

| Function | Binary32 twin | Arguments (in order) | Result and updates |
|---|---|---|---|
| `solve_dense` | `solve_dense_f32` | `n`, `a`, `b` | void; updates `a`, `b` |
| `equilibrium_work_len` | `equilibrium_work_len_f32` | `elements`, `species` | integer |
| `equilibrium_tp` | `equilibrium_tp_f32` | `system`, `t`, `p_ratio`, `options`, `n`, `work` | Equilibrium hash; updates `n`, `work` |
| `mixture_cp_r` | `mixture_cp_r_f32` | `thermo`, `n`, `t` | number |
| `mixture_h_r` | `mixture_h_r_f32` | `thermo`, `n`, `t` | number |
| `mixture_s_r` | `mixture_s_r_f32` | `thermo`, `n`, `t`, `p_ratio` | number |
| `temperature_from_enthalpy` | `temperature_from_enthalpy_f32` | `thermo`, `n`, `h_r` | number |
| `temperature_from_entropy` | `temperature_from_entropy_f32` | `thermo`, `n`, `s_r`, `p_ratio` | number |
| `equilibrium_hp` | `equilibrium_hp_f32` | `system`, `h_r`, `p_ratio`, `options`, `n`, `work` | Equilibrium hash; updates `n`, `work` |
| `equilibrium_sp` | `equilibrium_sp_f32` | `system`, `s_r`, `p_ratio`, `options`, `n`, `work` | Equilibrium hash; updates `n`, `work` |
| `mixture_u_r` | `mixture_u_r_f32` | `thermo`, `n`, `t` | number |
| `flame_temperature_hp` | `flame_temperature_hp_f32` | `thermo`, `reactants`, `t_reactants`, `products` | number |
| `flame_temperature_uv` | `flame_temperature_uv_f32` | `thermo`, `reactants`, `t_reactants`, `products` | number |
| `explosion_pressure_ratio` | `explosion_pressure_ratio_f32` | `reactants`, `t_reactants`, `products`, `t_products` | number |
| `flame_temperature_hp_loss` | `flame_temperature_hp_loss_f32` | `thermo`, `reactants`, `t_reactants`, `products`, `heat_loss_r` | number |
| `preheat_temperature_hp` | `preheat_temperature_hp_f32` | `thermo`, `reactants`, `products`, `t_flame` | number |
| `cj_detonation` | `cj_detonation_f32` | `gamma`, `q_rt` | Detonation hash |
| `element_totals` | `element_totals_f32` | `formula`, `n`, `b` | void; updates `b` |
| `stoichiometric_ratio` | `stoichiometric_ratio_f32` | `valence`, `fuel`, `oxidizer` | number |
| `equivalence_ratio` | `equivalence_ratio_f32` | `valence`, `fuel`, `oxidizer`, `ratio` | number |
| `reaction_h_r` | `reaction_h_r_f32` | `thermo`, `nu`, `t` | number |
| `reaction_ln_kp` | `reaction_ln_kp_f32` | `thermo`, `nu`, `t` | number |
| `reaction_s_r` | `reaction_s_r_f32` | `thermo`, `nu`, `t` | number |
| `reaction_cp_r` | `reaction_cp_r_f32` | `thermo`, `nu`, `t` | number |
| `reaction_ln_kc` | `reaction_ln_kc_f32` | `thermo`, `nu`, `t`, `p_ref` | number |
| `arrhenius_rate` | `arrhenius_rate_f32` | `a`, `b`, `ea_r`, `t` | number |
| `reverse_rate_constant` | `reverse_rate_constant_f32` | `kf`, `ln_kc` | number |
| `rate_of_progress` | `rate_of_progress_f32` | `kf`, `kr`, `conc`, `nu` | number |
| `frozen_gamma` | `frozen_gamma_f32` | `thermo`, `n`, `t` | number |
| `frozen_sound_speed` | `frozen_sound_speed_f32` | `thermo`, `n`, `molar_mass`, `t` | number |
| `rocket_frozen` | `rocket_frozen_f32` | `thermo`, `n`, `molar_mass`, `t_c`, `pc_pe` | Rocket hash |
| `characteristic_velocity` | `characteristic_velocity_f32` | `gamma`, `r_specific`, `t_c` | number |
| `thrust_coefficient` | `thrust_coefficient_f32` | `gamma`, `pe_pc`, `ambient_pc`, `area_ratio` | number |
| `exhaust_velocity` | `exhaust_velocity_f32` | `gamma`, `r_specific`, `t_c`, `pe_pc` | number |
| `area_ratio_from_mach` | `area_ratio_from_mach_f32` | `gamma`, `mach` | number |
| `pressure_ratio_from_mach` | `pressure_ratio_from_mach_f32` | `gamma`, `mach` | number |
| `mach_from_area_ratio` | `mach_from_area_ratio_f32` | `gamma`, `area_ratio`, `supersonic` | number |
| `normal_shock` | `normal_shock_f32` | `gamma`, `mach` | Shock hash |
| `mach_from_shock_pressure_ratio` | `mach_from_shock_pressure_ratio_f32` | `gamma`, `p2_p1` | number |
| `rocket_shifting` | `rocket_shifting_f32` | `system`, `molar_mass`, `h_r`, `pc_ratio`, `pc_pe`, `options`, `n`, `work` | Rocket hash; updates `n`, `work` |

| Result hash | Fields |
|---|---|
| Equilibrium | `t`, `n_total`, `iterations` (integer) |
| Detonation | `mach`, `p_ratio`, `rho_ratio`, `t_ratio` |
| Shock | `mach`, `p_ratio`, `rho_ratio`, `t_ratio`, `p0_ratio` |
| Rocket | `t_chamber`, `t_throat`, `pt_pc`, `t_exit`, `velocity_exit`, `area_ratio`, `cstar`, `cf`, `isp_vacuum` |

## Errors

Catch failures with `eval`, save `$@` immediately, and use `->isa` to distinguish
structured exceptions, as in the example. Native exceptions inherit from
`Math::RiceMath::Combustion::Error`. Their fully qualified subclass names have
that prefix followed by `::` and one of these suffixes:

| C kind | Subclass suffix |
|---|---|
| 1 | `InvalidInput` |
| 2 | `OutOfRange` |
| 3 | `NoSolution` |
| 4 | `NoConvergence` |
| 5 | `Singular` |
| 6 | `NullPointer` |
| 7 | `Panic` |
| 8 | `UnknownError` |

`LibraryNotFound` also inherits from the error base, and stringifies with both
the selected path and fallback path. It has no native diagnostic fields.
Wrong argument counts and Perl marshaling errors may throw ordinary Perl errors
before C is called, so check `ref` before invoking `->isa`.

Native error accessors are `status` (the complete encoded C code), `kind` (low
byte), `kind_name`, `field` (the native argument name), `reason`, and `position`
(the zero-based C argument position, counting pointer lengths; -1 if absent).
`expected`, `found`, `index`, `expected_value`, and `found_value` return `undef`
when absent from the native detail. The C guide explains the meaning of each
field. Exceptions stringify as kind name, field and reason. Diagnostics belong
to each invocation; there is no shared last-error state. Concurrent callers
must use separate writable arrays and safe callback state.

## Lint and tests

Run `tools/gate.sh` from the repository root. Its Perl steps are:

- `perl -Iperl/lib -c` for modules, scripts, tests and `Makefile.PL`, plus
  `podchecker -warnings -warnings` for modules.
- `perlcritic --profile perl/.perlcriticrc` at severity 3 when installed.
- `perltidy --profile=perl/.perltidyrc -st` compared with each original file when
  installed; it must show no changes.
- `prove -I perl/lib -r perl/t` when FFI::Platypus and Test2::V0 are installed,
  after building the C library and generating native fixture replay records.

The gate sets `RICEMATH_COMBUSTION_LIB` and `RICEMATH_COMBUSTION_RESULTS` for
prove. The latter points to native results generated by the Rust replay helper;
fixture values still come from the existing oracle generators. Lint exceptions
must use `## no critic (Policy::Name) -- reason`; the gate checks this syntax
even without perlcritic. Add no unrestricted suppression.

`perl/t/20-docs.t` checks every exported name, exact script text, and the output
below line by line. `perl/t/21-dist.t` copies the distribution into a temporary
directory, checks MANIFEST completeness, runs `perl Makefile.PL`, `make distcheck`
and `make dist`, and checks the tarball includes the example and documentation
tests. It skips with a reason if `make` is missing. Temporary build products are
cleaned automatically and never written into the source tree.

## Example

Run `perl -Iperl/lib perl/examples/example.pl` from the repository root after
building the shared library. These five calls cover linear algebra,
stoichiometry, kinetics, shocks and nozzle flow; the final call demonstrates a
caught input error. The numbers are illustrative caller inputs, not species data
or oracle fixtures. Output uses six decimal places for stable, readable text.

```perl
package main;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
require Math::RiceMath::Combustion;
Math::RiceMath::Combustion->import(
    qw(
        solve_dense stoichiometric_ratio arrhenius_rate normal_shock area_ratio_from_mach
    )
);

my @matrix = ( 2, 1, 1, 3 );
my @rhs    = ( 5, 10 );
solve_dense( 2, \@matrix, \@rhs );
printf "Linear solution: %.6f %.6f\n", @rhs;
printf "Oxidizer/fuel ratio: %.6f\n",  stoichiometric_ratio( [ 1, -1 ], [ 2, 0 ], [ 0, 1 ] );
printf "Rate constant: %.6f\n",        arrhenius_rate( 1_000, 0, 500, 1_000 );
my $shock = normal_shock( 1.4, 2 );
printf "Shock pressure ratio: %.6f\n", $shock->{p_ratio};
printf "Nozzle area ratio: %.6f\n",    area_ratio_from_mach( 1.4, 2 );

my $ok = eval { area_ratio_from_mach( 1, 2 ); 1; };
if ( !$ok ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Combustion::Error::InvalidInput');
    printf "Caught %s for %s\n", $error->kind_name, $error->field;
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
Linear solution: 1.000000 3.000000
Oxidizer/fuel ratio: 2.000000
Rate constant: 606.530660
Shock pressure ratio: 4.500000
Nozzle area ratio: 1.687500
Caught invalid_input for gamma
```
