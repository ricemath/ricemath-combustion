# Math::RiceMath::Combustion, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-combustion/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-combustion/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-combustion/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-combustion/blob/main/vb/README.md)

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle. Engineers who design engines, burners and rockets use it. Students and researchers use it too. For example, you can ask: "If I burn hydrogen in oxygen at a set pressure, how hot is the flame, and how much water is in it?" You give the library the data of each gas. The library does the sums and gives you the answer.

This page is for the Perl module `Math::RiceMath::Combustion`. You give the module the data of each species. The module holds no species data.

## Install

Install the prebuilt C library from the [GitHub releases](https://github.com/ricemath/ricemath-combustion/releases). Set `RICEMATH_COMBUSTION_LIB` to its full path. You can also install the library on your system and use its normal library path.

Install the Perl module from [MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Combustion):

```sh
cpanm Math::RiceMath::Combustion
```

The Perl module calls the shared C library. Set `RICEMATH_COMBUSTION_LIB` when it is outside the system library path. You can also build the library from the repository:

```sh
git clone https://github.com/ricemath/ricemath-combustion
cd ricemath-combustion
cargo build --release -p ricemath-combustion-capi
perl -Iperl/lib perl/examples/example.pl
```

- Perl: 5.20 or newer. The only run-time module is FFI::Platypus 2.00 or newer. The tests also need Test2::V0.
- Platforms: Linux (`.so`) and macOS (`.dylib`), where Rust and FFI::Platypus work.
- The module can load the library through `RICEMATH_COMBUSTION_LIB` or the system library path.
- To build the distribution: run `perl Makefile.PL`, `make`, `make test` in `perl/`.
- Import line: nothing is exported by default. Write `use Math::RiceMath::Combustion qw(normal_shock);` to import the functions that you need.

## Quick start

This program solves a linear system, and calls four more functions. The last call shows an error that the program catches with `eval`. The numbers are caller inputs, not species data.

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

Output:

<!-- expected output of perl/examples/example.pl -->

```text
Linear solution: 1.000000 3.000000
Oxidizer/fuel ratio: 2.000000
Rate constant: 606.530660
Shock pressure ratio: 4.500000
Nozzle area ratio: 1.687500
Caught invalid_input for gamma
```

The next program shows an error alone. It reads the fields of the error object:

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(area_ratio_from_mach);

my $ok = eval { area_ratio_from_mach( 1, 2 ); 1 };
if ( !$ok ) {
    my $error = $@;
    die $error if !ref $error || !$error->isa('Math::RiceMath::Combustion::Error');
    printf "%s %s\n", $error->kind_name, $error->field;
}
```

Output:

```text
invalid_input gamma
```

## Functions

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

Each function below has a binary32 twin with the suffix `_f32`.

- [`solve_dense`](#solve_dense)
- [`equilibrium_work_len`](#equilibrium_work_len)
- [`equilibrium_newton_work_len`](#equilibrium_newton_work_len)
- [`equilibrium_derivatives_work_len`](#equilibrium_derivatives_work_len)
- [`equilibrium_condensed_work_len`](#equilibrium_condensed_work_len)
- [`equilibrium_ions_work_len`](#equilibrium_ions_work_len)
- [`equilibrium_tp`](#equilibrium_tp)
- [`mixture_cp_r`](#mixture_cp_r)
- [`mixture_h_r`](#mixture_h_r)
- [`mixture_s_r`](#mixture_s_r)
- [`temperature_from_enthalpy`](#temperature_from_enthalpy)
- [`temperature_from_entropy`](#temperature_from_entropy)
- [`equilibrium_hp`](#equilibrium_hp)
- [`equilibrium_sp`](#equilibrium_sp)
- [`mixture_u_r`](#mixture_u_r)
- [`flame_temperature_hp`](#flame_temperature_hp)
- [`flame_temperature_uv`](#flame_temperature_uv)
- [`explosion_pressure_ratio`](#explosion_pressure_ratio)
- [`flame_temperature_hp_loss`](#flame_temperature_hp_loss)
- [`preheat_temperature_hp`](#preheat_temperature_hp)
- [`cj_detonation`](#cj_detonation)
- [`element_totals`](#element_totals)
- [`stoichiometric_ratio`](#stoichiometric_ratio)
- [`equivalence_ratio`](#equivalence_ratio)
- [`reaction_h_r`](#reaction_h_r)
- [`reaction_ln_kp`](#reaction_ln_kp)
- [`reaction_s_r`](#reaction_s_r)
- [`reaction_cp_r`](#reaction_cp_r)
- [`reaction_ln_kc`](#reaction_ln_kc)
- [`arrhenius_rate`](#arrhenius_rate)
- [`reverse_rate_constant`](#reverse_rate_constant)
- [`rate_of_progress`](#rate_of_progress)
- [`frozen_gamma`](#frozen_gamma)
- [`frozen_sound_speed`](#frozen_sound_speed)
- [`rocket_frozen`](#rocket_frozen)
- [`characteristic_velocity`](#characteristic_velocity)
- [`thrust_coefficient`](#thrust_coefficient)
- [`exhaust_velocity`](#exhaust_velocity)
- [`area_ratio_from_mach`](#area_ratio_from_mach)
- [`pressure_ratio_from_mach`](#pressure_ratio_from_mach)
- [`mach_from_area_ratio`](#mach_from_area_ratio)
- [`normal_shock`](#normal_shock)
- [`mach_from_shock_pressure_ratio`](#mach_from_shock_pressure_ratio)
- [`rocket_shifting`](#rocket_shifting)
- [`reflected_shock`](#reflected_shock)
- [`equilibrium_sound_speed`](#equilibrium_sound_speed)
- [`equilibrium_derivatives`](#equilibrium_derivatives)
- [`equilibrium_newton_tp`](#equilibrium_newton_tp)
- [`equilibrium_newton_hp`](#equilibrium_newton_hp)
- [`equilibrium_newton_sp`](#equilibrium_newton_sp)
- [`equilibrium_condensed_tp`](#equilibrium_condensed_tp)
- [`equilibrium_ions_tp`](#equilibrium_ions_tp)
- [`rocket_finite_area`](#rocket_finite_area)
- [`rocket_finite_area_with_options`](#rocket_finite_area_with_options)

### `solve_dense`

- **In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

- **Call:** `use Math::RiceMath::Combustion qw(solve_dense);` then `solve_dense($n, $a, $b)`. The twin `solve_dense_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | integer | none | The size of the system. | 1 or more. |
  | `a` | array reference of numbers | none | The matrix, row by row. The function changes it. | `n*n` finite numbers. |
  | `b` | array reference of numbers | none | The right side. It holds the answer after the call. | `n` finite numbers. |

- **Result:** Nothing. The answer replaces `b`. Perl gives: void; updates `a`, `b`.
- **Errors:** The call throws an exception object when a size is wrong, a number is not finite, or the matrix is singular (has no single answer). The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(solve_dense);

my @a = ( 2, 1, 1, 3 );
my @rhs = ( 5, 10 );
solve_dense( 2, \@a, \@rhs );
printf "%.6g %.6g\n", @rhs;
```

Output:

```text
1 3
```

- **Method:** Gaussian elimination with partial pivoting.

### `equilibrium_work_len`

- **In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

- **Call:** `use Math::RiceMath::Combustion qw(equilibrium_work_len);` then `equilibrium_work_len($elements, $species)`. The twin `equilibrium_work_len_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `elements` | integer | none | The number of elements. | 0 or more. |
  | `species` | integer | none | The number of species. | 0 or more. |

- **Result:** The length that the `work` list must have. Perl gives: integer.
- **Errors:** The call throws an exception object when it does not fail. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(equilibrium_work_len);

print equilibrium_work_len( 1, 2 ), "\n";
```

Output:

```text
10
```

- **Method:** It computes the size of the matrix and the vectors that the solver uses.

### `equilibrium_newton_work_len`

- **In plain words:** Tells you how much work space the Newton equilibrium solves need. Ask it before you make the work list.

- **Call:** `use Math::RiceMath::Combustion qw(equilibrium_newton_work_len);` then `equilibrium_newton_work_len($elements, $species)`. The twin `equilibrium_newton_work_len_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `elements` | integer | none | The number of elements. | 0 or more. |
  | `species` | integer | none | The number of species. | 0 or more. |

- **Result:** The length that the `work` list must have. Perl gives: integer.
- **Errors:** The call throws an exception object when it does not fail. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(equilibrium_newton_work_len);

print equilibrium_newton_work_len( 1, 2 ), "\n";
```

Output:

```text
16
```

- **Method:** It counts the square matrix of the Newton step, its right side and two lists of the species size.

### `equilibrium_derivatives_work_len`

- **In plain words:** Tells you how much work space the equilibrium derivative solves need. Ask it before you make the work list.

- **Call:** `use Math::RiceMath::Combustion qw(equilibrium_derivatives_work_len);` then `equilibrium_derivatives_work_len($elements, $species)`. The twin `equilibrium_derivatives_work_len_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `elements` | integer | none | The number of elements. | 0 or more. |
  | `species` | integer | none | The number of species. | 0 or more. |

- **Result:** The length that the `work` list must have. Perl gives: integer.
- **Errors:** The call throws an exception object when it does not fail. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(equilibrium_derivatives_work_len);

print equilibrium_derivatives_work_len( 1, 2 ), "\n";
```

Output:

```text
16
```

- **Method:** It counts the two square matrices of the derivative solve, their vectors and two lists of the species size.

### `equilibrium_condensed_work_len`

- **In plain words:** Tells you how much work space the condensed-phase equilibrium solve need. Ask it before you make the work list.

- **Call:** `use Math::RiceMath::Combustion qw(equilibrium_condensed_work_len);` then `equilibrium_condensed_work_len($elements, $species)`. The twin `equilibrium_condensed_work_len_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `elements` | integer | none | The number of elements. | 0 or more. |
  | `species` | integer | none | The number of species. | 0 or more. |

- **Result:** The length that the `work` list must have. Perl gives: integer.
- **Errors:** The call throws an exception object when it does not fail. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(equilibrium_condensed_work_len);

print equilibrium_condensed_work_len( 1, 2 ), "\n";
```

Output:

```text
38
```

- **Method:** It counts the square matrix of the condensed solve, its right side and four lists of the species size.

### `equilibrium_ions_work_len`

- **In plain words:** Tells you how much work space the ion equilibrium solve need. Ask it before you make the work list.

- **Call:** `use Math::RiceMath::Combustion qw(equilibrium_ions_work_len);` then `equilibrium_ions_work_len($elements, $species)`. The twin `equilibrium_ions_work_len_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `elements` | integer | none | The number of elements. | 0 or more. |
  | `species` | integer | none | The number of species. | 0 or more. |

- **Result:** The length that the `work` list must have. Perl gives: integer.
- **Errors:** The call throws an exception object when it does not fail. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(equilibrium_ions_work_len);

print equilibrium_ions_work_len( 1, 2 ), "\n";
```

Output:

```text
38
```

- **Method:** It gives the same length as `equilibrium_condensed_work_len`.

### `equilibrium_tp`

- **In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

- **Call:** `use Math::RiceMath::Combustion qw(equilibrium_tp);` then `equilibrium_tp($system, $t, $p_ratio, $options, $n, $work)`. The twin `equilibrium_tp_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `system` | hash reference with `thermo`, `formula`, `b` | none | The species and elements, made by `NewSystem`. | Valid `System`. |
  | `t` | number | K | The temperature. | Finite and above 0. |
  | `p_ratio` | number | none | The pressure divided by the pressure of the species data. | Finite and above 0. |
  | `options` | hash reference with `tol`, `max_iter` | none | The solver settings. | `Tol` between 0 and 1; `MaxIter` at least 1. |
  | `n` | array reference of numbers | mol | The start moles of each species. The function writes the result. | Same length as the species. |
  | `work` | array reference of numbers | none | A work slice that the function uses. | Length `EquilibriumWorkLen(elements, species)`. |

- **Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`. Perl gives: Equilibrium hash; updates `n`, `work`.
- **Errors:** The call throws an exception object when an input or a list size is not valid, the temperature ranges do not overlap, the iteration does not settle in the limit, or the matrix cannot be solved. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(equilibrium_tp equilibrium_work_len);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
my $system  = { thermo => $thermo, formula => [ 1, 2 ], b => [3] };
my $options = { tol => 1e-8, max_iter => 200 };
my $n       = [ 1, 1 ];
my $work    = [ (0) x equilibrium_work_len( 1, 2 ) ];
my $eq = equilibrium_tp( $system, 2000, 1, $options, $n, $work );
printf "%.6g %.6g\n", @{$eq}{qw(t n_total)};
```

Output:

```text
2000 3
```

- **Method:** It minimizes the free energy of the gas with Newton steps, and keeps the atom totals fixed.

### `mixture_cp_r`

- **In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

- **Call:** `use Math::RiceMath::Combustion qw(mixture_cp_r);` then `mixture_cp_r($thermo, $n, $t)`. The twin `mixture_cp_r_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | array reference of numbers | mol | The moles of each species. | 0 or more; the total is above 0; same length as `thermo`. |
  | `t` | number | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The heat capacity divided by R, in the unit of `n` (moles). Perl gives: number.
- **Errors:** The call throws an exception object when `n` has the wrong length or a bad number, `t` is not valid, or `t` is outside the range of a species. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(mixture_cp_r);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
printf "%.6g\n", mixture_cp_r( $thermo, [ 1, 2 ], 500 );
```

Output:

```text
12.5
```

- **Method:** It adds the heat capacity of each species, weighted by its moles.

### `mixture_h_r`

- **In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

- **Call:** `use Math::RiceMath::Combustion qw(mixture_h_r);` then `mixture_h_r($thermo, $n, $t)`. The twin `mixture_h_r_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | array reference of numbers | mol | The moles of each species. | 0 or more; the total is above 0; same length as `thermo`. |
  | `t` | number | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The enthalpy divided by R, in mole kelvin. Perl gives: number.
- **Errors:** The call throws an exception object when `n` is not valid, `t` is not valid, or `t` is outside a species range. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(mixture_h_r);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
printf "%.6g\n", mixture_h_r( $thermo, [ 1, 2 ], 500 );
```

Output:

```text
-750
```

- **Method:** It adds the enthalpy of each species, weighted by its moles.

### `mixture_s_r`

- **In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

- **Call:** `use Math::RiceMath::Combustion qw(mixture_s_r);` then `mixture_s_r($thermo, $n, $t, $p_ratio)`. The twin `mixture_s_r_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | array reference of numbers | mol | The moles of each species. | 0 or more; the total is above 0; same length as `thermo`. |
  | `t` | number | K | The temperature. | Finite and above 0; inside the range of each species. |
  | `p_ratio` | number | none | The pressure divided by the pressure of the species data. | Finite and above 0. |

- **Result:** The entropy divided by R, with the term for the mixing of the species. Perl gives: number.
- **Errors:** The call throws an exception object when `n`, `t` or `p_ratio` is not valid, or `t` is outside a species range. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(mixture_s_r);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
printf "%.6g\n", mixture_s_r( $thermo, [ 1, 2 ], 500, 1 );
```

Output:

```text
96.5921
```

- **Method:** It adds the entropy of each species, the mixing term and the pressure term.

### `temperature_from_enthalpy`

- **In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

- **Call:** `use Math::RiceMath::Combustion qw(temperature_from_enthalpy);` then `temperature_from_enthalpy($thermo, $n, $h_r)`. The twin `temperature_from_enthalpy_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | array reference of numbers | mol | The moles of each species. | 0 or more; the total is above 0; same length as `thermo`. |
  | `h_r` | number | mol K | The enthalpy divided by R. | Finite. |

- **Result:** The temperature in K. Perl gives: number.
- **Errors:** The call throws an exception object when `n` or `h_r` is not valid, the species ranges do not overlap, `h_r` is outside the range, or the search does not finish in 200 steps. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(temperature_from_enthalpy);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
printf "%.6g\n", temperature_from_enthalpy( $thermo, [ 1, 2 ], 6000 );
```

Output:

```text
1040
```

- **Method:** It searches the temperature range with a bracketing root search.

### `temperature_from_entropy`

- **In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

- **Call:** `use Math::RiceMath::Combustion qw(temperature_from_entropy);` then `temperature_from_entropy($thermo, $n, $s_r, $p_ratio)`. The twin `temperature_from_entropy_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | array reference of numbers | mol | The moles of each species. | 0 or more; the total is above 0; same length as `thermo`. |
  | `s_r` | number | mol | The entropy divided by R. | Finite. |
  | `p_ratio` | number | none | The pressure divided by the pressure of the species data. | Finite and above 0. |

- **Result:** The temperature in K. Perl gives: number.
- **Errors:** The call throws an exception object when an input is not valid, the species ranges do not overlap, `s_r` is outside the range, or the search does not finish in 200 steps. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(temperature_from_entropy);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
printf "%.6g\n", temperature_from_entropy( $thermo, [ 1, 2 ], 100, 1 );
```

Output:

```text
656.706
```

- **Method:** It searches the temperature range with a bracketing root search.

### `equilibrium_hp`

- **In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

- **Call:** `use Math::RiceMath::Combustion qw(equilibrium_hp);` then `equilibrium_hp($system, $h_r, $p_ratio, $options, $n, $work)`. The twin `equilibrium_hp_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `system` | hash reference with `thermo`, `formula`, `b` | none | The species and elements, made by `NewSystem`. | Valid `System`. |
  | `h_r` | number | mol K | The enthalpy divided by R. | Finite. |
  | `p_ratio` | number | none | The pressure divided by the pressure of the species data. | Finite and above 0. |
  | `options` | hash reference with `tol`, `max_iter` | none | The solver settings. | `Tol` between 0 and 1; `MaxIter` at least 1. |
  | `n` | array reference of numbers | mol | The start moles of each species. The function writes the result. | Same length as the species. |
  | `work` | array reference of numbers | none | A work slice that the function uses. | Length `EquilibriumWorkLen(elements, species)`. |

- **Result:** The temperature, the total moles and the iterations. The moles are in `n`. Perl gives: Equilibrium hash; updates `n`, `work`.
- **Errors:** The call throws an exception object when an input is not valid, `h_r` is outside the range of the data, or the inner solve fails. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(equilibrium_hp equilibrium_work_len);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
my $system  = { thermo => $thermo, formula => [ 1, 2 ], b => [3] };
my $options = { tol => 1e-8, max_iter => 200 };
my $n       = [ 1, 1 ];
my $work    = [ (0) x equilibrium_work_len( 1, 2 ) ];
my $eq = equilibrium_hp( $system, 6000, 1, $options, $n, $work );
printf "%.6g %.6g\n", @{$eq}{qw(t n_total)};
```

Output:

```text
857.143 3
```

- **Method:** It searches the temperature at which the equilibrium mixture holds the given enthalpy.

### `equilibrium_sp`

- **In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

- **Call:** `use Math::RiceMath::Combustion qw(equilibrium_sp);` then `equilibrium_sp($system, $s_r, $p_ratio, $options, $n, $work)`. The twin `equilibrium_sp_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `system` | hash reference with `thermo`, `formula`, `b` | none | The species and elements, made by `NewSystem`. | Valid `System`. |
  | `s_r` | number | mol | The entropy divided by R. | Finite. |
  | `p_ratio` | number | none | The pressure divided by the pressure of the species data. | Finite and above 0. |
  | `options` | hash reference with `tol`, `max_iter` | none | The solver settings. | `Tol` between 0 and 1; `MaxIter` at least 1. |
  | `n` | array reference of numbers | mol | The start moles of each species. The function writes the result. | Same length as the species. |
  | `work` | array reference of numbers | none | A work slice that the function uses. | Length `EquilibriumWorkLen(elements, species)`. |

- **Result:** The temperature, the total moles and the iterations. The moles are in `n`. Perl gives: Equilibrium hash; updates `n`, `work`.
- **Errors:** The call throws an exception object when an input is not valid, `s_r` is outside the range of the data, or the inner solve fails. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(equilibrium_sp equilibrium_work_len);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
my $system  = { thermo => $thermo, formula => [ 1, 2 ], b => [3] };
my $options = { tol => 1e-8, max_iter => 200 };
my $n       = [ 1, 1 ];
my $work    = [ (0) x equilibrium_work_len( 1, 2 ) ];
my $eq = equilibrium_sp( $system, 90, 1, $options, $n, $work );
printf "%.6g %.6g\n", @{$eq}{qw(t n_total)};
```

Output:

```text
1265.04 3
```

- **Method:** It searches the temperature at which the equilibrium mixture has the given entropy.

### `mixture_u_r`

- **In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

- **Call:** `use Math::RiceMath::Combustion qw(mixture_u_r);` then `mixture_u_r($thermo, $n, $t)`. The twin `mixture_u_r_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | array reference of numbers | mol | The moles of each species. | 0 or more; the total is above 0; same length as `thermo`. |
  | `t` | number | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The internal energy divided by R, in mole kelvin. Perl gives: number.
- **Errors:** The call throws an exception object when `n` or `t` is not valid, or `t` is outside a species range. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(mixture_u_r);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
printf "%.6g\n", mixture_u_r( $thermo, [ 1, 2 ], 500 );
```

Output:

```text
-2250
```

- **Method:** It takes the enthalpy and subtracts the moles times the temperature.

### `flame_temperature_hp`

- **In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

- **Call:** `use Math::RiceMath::Combustion qw(flame_temperature_hp);` then `flame_temperature_hp($thermo, $reactants, $t_reactants, $products)`. The twin `flame_temperature_hp_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `reactants` | array reference of numbers | mol | The moles of each species in the reactants. | Same length as `thermo`. |
  | `t_reactants` | number | K | The reactant temperature. | Above 0; inside the species range. |
  | `products` | array reference of numbers | mol | The moles of each species in the products. | Same length as `thermo`. |

- **Result:** The flame temperature in K. Perl gives: number.
- **Errors:** The call throws an exception object when an input is not valid, the species ranges do not overlap, the heat target is not reached in the range, or the search does not finish. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(flame_temperature_hp);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
printf "%.6g\n", flame_temperature_hp( $thermo, [ 1, 0 ], 300, [ 0, 1 ] );
```

Output:

```text
677.778
```

- **Method:** It finds the temperature at which the products hold the heat energy of the reactants.

### `flame_temperature_uv`

- **In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

- **Call:** `use Math::RiceMath::Combustion qw(flame_temperature_uv);` then `flame_temperature_uv($thermo, $reactants, $t_reactants, $products)`. The twin `flame_temperature_uv_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `reactants` | array reference of numbers | mol | The moles of each species in the reactants. | Same length as `thermo`. |
  | `t_reactants` | number | K | The reactant temperature. | Above 0; inside the species range. |
  | `products` | array reference of numbers | mol | The moles of each species in the products. | Same length as `thermo`. |

- **Result:** The flame temperature in K. Perl gives: number.
- **Errors:** The call throws an exception object when an input is not valid, the species ranges do not overlap, the energy target is not reached in the range, or the search does not finish. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(flame_temperature_uv);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
printf "%.6g\n", flame_temperature_uv( $thermo, [ 1, 0 ], 300, [ 0, 1 ] );
```

Output:

```text
785.714
```

- **Method:** It finds the temperature at which the products hold the internal energy of the reactants.

### `explosion_pressure_ratio`

- **In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

- **Call:** `use Math::RiceMath::Combustion qw(explosion_pressure_ratio);` then `explosion_pressure_ratio($reactants, $t_reactants, $products, $t_products)`. The twin `explosion_pressure_ratio_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `reactants` | array reference of numbers | mol | The moles of the reactants. | 0 or more. |
  | `t_reactants` | number | K | The reactant temperature. | Above 0; inside the species range. |
  | `products` | array reference of numbers | mol | The moles of the products. | 0 or more. |
  | `t_products` | number | K | The product temperature. | Above 0. |

- **Result:** The final pressure divided by the start pressure, with no unit. Perl gives: number.
- **Errors:** The call throws an exception object when a list or a temperature is not valid, or the lists differ in length. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(explosion_pressure_ratio);

printf "%.6g\n", explosion_pressure_ratio( [ 1, 0 ], 300, [ 0, 1 ], 900 );
```

Output:

```text
3
```

- **Method:** It uses the ideal gas law for the total moles and the temperatures.

### `flame_temperature_hp_loss`

- **In plain words:** Tells you how hot a flame gets at constant pressure when some heat leaves the flame.

- **Call:** `use Math::RiceMath::Combustion qw(flame_temperature_hp_loss);` then `flame_temperature_hp_loss($thermo, $reactants, $t_reactants, $products, $heat_loss_r)`. The twin `flame_temperature_hp_loss_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `reactants` | array reference of numbers | mol | The moles of each species in the reactants. | Same length as `thermo`. |
  | `t_reactants` | number | K | The reactant temperature. | Above 0; inside the species range. |
  | `products` | array reference of numbers | mol | The moles of each species in the products. | Same length as `thermo`. |
  | `heat_loss_r` | number | mol K | The heat lost, divided by R. | Finite. |

- **Result:** The flame temperature in K. Perl gives: number.
- **Errors:** The call throws an exception object when an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(flame_temperature_hp_loss);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
printf "%.6g\n", flame_temperature_hp_loss( $thermo, [ 1, 0 ], 300, [ 0, 1 ], 100 );
```

Output:

```text
655.556
```

- **Method:** It finds the temperature at which the products hold the heat of the reactants minus the loss.

### `preheat_temperature_hp`

- **In plain words:** Tells you how warm you must heat the reactants to reach a flame temperature that you want.

- **Call:** `use Math::RiceMath::Combustion qw(preheat_temperature_hp);` then `preheat_temperature_hp($thermo, $reactants, $products, $t_flame)`. The twin `preheat_temperature_hp_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `reactants` | array reference of numbers | mol | The moles of the reactants. | Same length as `thermo`. |
  | `products` | array reference of numbers | mol | The moles of each species in the products. | Same length as `thermo`. |
  | `t_flame` | number | K | The flame temperature. | Above 0; inside the species range. |

- **Result:** The start temperature of the reactants in K. Perl gives: number.
- **Errors:** The call throws an exception object when an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(preheat_temperature_hp);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
printf "%.6g\n", preheat_temperature_hp( $thermo, [ 1, 0 ], [ 0, 1 ], 700 );
```

Output:

```text
328.571
```

- **Method:** It computes the heat of the products and searches for the reactant temperature with that heat.

### `cj_detonation`

- **In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

- **Call:** `use Math::RiceMath::Combustion qw(cj_detonation);` then `cj_detonation($gamma, $q_rt)`. The twin `cj_detonation_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | none | The heat capacity ratio. | Finite and above 1. |
  | `q_rt` | number | none | The heat released divided by R and the start temperature. | Finite and above 0. |

- **Result:** Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave. Perl gives: Detonation hash.
- **Errors:** The call throws an exception object when `gamma` or `q_rt` is not valid, or the result is not finite. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(cj_detonation);

my $d = cj_detonation( 1.4, 10 );
printf "%.6g %.6g %.6g %.6g\n", @{$d}{qw(mach p_ratio rho_ratio t_ratio)};
```

Output:

```text
3.95606 9.54606 1.63946 5.82268
```

- **Method:** It uses the closed-form Chapman-Jouguet relations for a gas with one constant gamma.

### `element_totals`

- **In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

- **Call:** `use Math::RiceMath::Combustion qw(element_totals);` then `element_totals($formula, $n, $b)`. The twin `element_totals_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `formula` | array reference of numbers | atoms | The number of atoms of each element in each species, row by row for each element. | Finite, 0 or more. |
  | `n` | array reference of numbers | mol | The moles of each species. | Same length as the species. |
  | `b` | array reference of numbers | mol | The element totals. The function writes them. | One for each element. |

- **Result:** The moles of atoms of each element, written into `b`. Perl gives: void; updates `b`.
- **Errors:** The call throws an exception object when `b` is empty, `n` has a bad number or the wrong size for `formula`, or a formula number is not finite. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(element_totals);

my @totals = (0);
element_totals( [ 1, 2 ], [ 1, 1 ], \@totals );
print "@totals\n";
```

Output:

```text
3
```

- **Method:** It multiplies the formula matrix by the moles.

### `stoichiometric_ratio`

- **In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

- **Call:** `use Math::RiceMath::Combustion qw(stoichiometric_ratio);` then `stoichiometric_ratio($valence, $fuel, $oxidizer)`. The twin `stoichiometric_ratio_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `valence` | array reference of numbers | none | The valence of each element. | One value for each element. |
  | `fuel` | array reference of numbers | mol | The moles of each element in the fuel. | Same length as `valence`. |
  | `oxidizer` | array reference of numbers | mol | The moles of each element in the oxidizer. | Same length as `valence`. |

- **Result:** The units of oxidizer for each unit of fuel. Perl gives: number.
- **Errors:** The call throws an exception object when the lists differ in length, a number is not finite, or the fuel and oxidizer sums have the wrong sign. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(stoichiometric_ratio);

printf "%.6g\n", stoichiometric_ratio( [ 4, -2 ], [ 1, 0 ], [ 0, 1 ] );
```

Output:

```text
2
```

- **Method:** It divides the valence sum of the fuel by the valence sum of the oxidizer.

### `equivalence_ratio`

- **In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

- **Call:** `use Math::RiceMath::Combustion qw(equivalence_ratio);` then `equivalence_ratio($valence, $fuel, $oxidizer, $ratio)`. The twin `equivalence_ratio_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `valence` | array reference of numbers | none | The valence of each element. | One value for each element. |
  | `fuel` | array reference of numbers | mol | The moles of each element in the fuel. | Same length as `valence`. |
  | `oxidizer` | array reference of numbers | mol | The moles of each element in the oxidizer. | Same length as `valence`. |
  | `ratio` | number | none | The fuel to oxidizer ratio. | Above 0. |

- **Result:** The equivalence ratio, with no unit. Perl gives: number.
- **Errors:** The call throws an exception object when the lists differ in length, a number is not finite, the fuel and oxidizer sums have the wrong sign, or `ratio` is not above 0. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(equivalence_ratio);

printf "%.6g\n", equivalence_ratio( [ 4, -2 ], [ 1, 0 ], [ 0, 1 ], 4 );
```

Output:

```text
0.5
```

- **Method:** It divides the stoichiometric ratio by your ratio.

### `reaction_h_r`

- **In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

- **Call:** `use Math::RiceMath::Combustion qw(reaction_h_r);` then `reaction_h_r($thermo, $nu, $t)`. The twin `reaction_h_r_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `nu` | array reference of numbers | none | The signed coefficient of each species (products above 0, reactants below 0). | Same length as `thermo`. |
  | `t` | number | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The reaction enthalpy divided by R, in K. Perl gives: number.
- **Errors:** The call throws an exception object when `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(reaction_h_r);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
printf "%.6g\n", reaction_h_r( $thermo, [ -1, 1 ], 500 );
```

Output:

```text
-1500
```

- **Method:** It adds the enthalpy of each species, weighted by its coefficient.

### `reaction_ln_kp`

- **In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

- **Call:** `use Math::RiceMath::Combustion qw(reaction_ln_kp);` then `reaction_ln_kp($thermo, $nu, $t)`. The twin `reaction_ln_kp_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `nu` | array reference of numbers | none | The signed coefficient of each species (products above 0, reactants below 0). | Same length as `thermo`. |
  | `t` | number | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The natural logarithm of the equilibrium constant, with no unit. Perl gives: number.
- **Errors:** The call throws an exception object when `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(reaction_ln_kp);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
printf "%.6g\n", reaction_ln_kp( $thermo, [ -1, 1 ], 500 );
```

Output:

```text
10.2146
```

- **Method:** It adds the free energy of each species, weighted by its coefficient, and changes the sign.

### `reaction_s_r`

- **In plain words:** Tells you how much the disorder of the energy changes in a reaction.

- **Call:** `use Math::RiceMath::Combustion qw(reaction_s_r);` then `reaction_s_r($thermo, $nu, $t)`. The twin `reaction_s_r_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `nu` | array reference of numbers | none | The signed coefficient of each species (products above 0, reactants below 0). | Same length as `thermo`. |
  | `t` | number | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The reaction entropy divided by R. Perl gives: number.
- **Errors:** The call throws an exception object when `nu` or `t` is not valid, or `t` is outside a species range. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(reaction_s_r);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
printf "%.6g\n", reaction_s_r( $thermo, [ -1, 1 ], 500 );
```

Output:

```text
7.21461
```

- **Method:** It adds the entropy of each species, weighted by its coefficient.

### `reaction_cp_r`

- **In plain words:** Tells you how the heat of a reaction changes when the temperature rises.

- **Call:** `use Math::RiceMath::Combustion qw(reaction_cp_r);` then `reaction_cp_r($thermo, $nu, $t)`. The twin `reaction_cp_r_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `nu` | array reference of numbers | none | The signed coefficient of each species (products above 0, reactants below 0). | Same length as `thermo`. |
  | `t` | number | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The reaction heat capacity divided by R. Perl gives: number.
- **Errors:** The call throws an exception object when `nu` or `t` is not valid, or `t` is outside a species range. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(reaction_cp_r);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
printf "%.6g\n", reaction_cp_r( $thermo, [ -1, 1 ], 500 );
```

Output:

```text
1
```

- **Method:** It adds the heat capacity of each species, weighted by its coefficient.

### `reaction_ln_kc`

- **In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

- **Call:** `use Math::RiceMath::Combustion qw(reaction_ln_kc);` then `reaction_ln_kc($thermo, $nu, $t, $p_ref)`. The twin `reaction_ln_kc_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `nu` | array reference of numbers | none | The signed coefficient of each species (products above 0, reactants below 0). | Same length as `thermo`. |
  | `t` | number | K | The temperature. | Finite and above 0; inside the range of each species. |
  | `p_ref` | number | none | The reference pressure. | Above 0. |

- **Result:** The natural logarithm of the concentration equilibrium constant. Perl gives: number.
- **Errors:** The call throws an exception object when `nu`, `p_ref` or `t` is not valid, or `t` is outside a species range. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(reaction_ln_kc);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
printf "%.6g\n", reaction_ln_kc( $thermo, [ -1, 1 ], 500, 1 );
```

Output:

```text
10.2146
```

- **Method:** It takes the logarithm of the pressure constant and adds a term for the change in moles.

### `arrhenius_rate`

- **In plain words:** Tells you how fast a reaction goes at a given temperature.

- **Call:** `use Math::RiceMath::Combustion qw(arrhenius_rate);` then `arrhenius_rate($a, $b, $ea_r, $t)`. The twin `arrhenius_rate_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | number | depends on the rate | The pre-exponential factor. | Finite and 0 or more. |
  | `b` | number | none | The temperature exponent. | Finite. |
  | `ea_r` | number | K | The activation energy divided by R. | Finite. |
  | `t` | number | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The rate constant, in logarithmic form. Perl gives: number.
- **Errors:** The call throws an exception object when an input is not valid or the result is not finite. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(arrhenius_rate);

printf "%.6g\n", arrhenius_rate( 1000, 0, 500, 1000 );
```

Output:

```text
606.531
```

- **Method:** It uses the Arrhenius formula in logarithmic form.

### `reverse_rate_constant`

- **In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

- **Call:** `use Math::RiceMath::Combustion qw(reverse_rate_constant);` then `reverse_rate_constant($kf, $ln_kc)`. The twin `reverse_rate_constant_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `kf` | number | depends on the reaction | The forward rate constant. | Finite and above 0. |
  | `ln_kc` | number | none | The natural logarithm of Kc. | Finite. |

- **Result:** The reverse rate constant. Perl gives: number.
- **Errors:** The call throws an exception object when an input is not valid or the result is not finite. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(reverse_rate_constant);

printf "%.6g\n", reverse_rate_constant( 100, 2 );
```

Output:

```text
13.5335
```

- **Method:** It divides the forward rate constant by the equilibrium constant.

### `rate_of_progress`

- **In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

- **Call:** `use Math::RiceMath::Combustion qw(rate_of_progress);` then `rate_of_progress($kf, $kr, $conc, $nu)`. The twin `rate_of_progress_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `kf` | number | depends on the reaction | The forward rate constant. | Finite and 0 or more. |
  | `kr` | number | none | See the call. | Finite. |
  | `conc` | array reference of numbers | mol/m3 | The concentration of each species. | 0 or more. |
  | `nu` | array reference of numbers | none | The signed coefficient of each species. | Same length as `conc`. |

- **Result:** The net rate. Perl gives: number.
- **Errors:** The call throws an exception object when an input is not valid, the lists differ in length, or the result is not finite. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(rate_of_progress);

printf "%.6g\n", rate_of_progress( 2, 0.5, [ 1, 3 ], [ -1, 1 ] );
```

Output:

```text
0.5
```

- **Method:** It uses the law of mass action for the forward and the reverse step.

### `frozen_gamma`

- **In plain words:** Tells you the gamma of a mixture at one temperature when its make-up stays fixed.

- **Call:** `use Math::RiceMath::Combustion qw(frozen_gamma);` then `frozen_gamma($thermo, $n, $t)`. The twin `frozen_gamma_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | array reference of numbers | mol | The moles of each species. | 0 or more; the total is above 0; same length as `thermo`. |
  | `t` | number | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** Gamma, with no unit. Perl gives: number.
- **Errors:** The call throws an exception object when `n` or `t` is not valid, or `t` is outside a species range. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(frozen_gamma);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
printf "%.6g\n", frozen_gamma( $thermo, [ 1, 2 ], 500 );
```

Output:

```text
1.31579
```

- **Method:** It divides the heat capacity by the heat capacity minus the total moles.

### `frozen_sound_speed`

- **In plain words:** Tells you how fast sound moves in a mixture whose make-up stays fixed.

- **Call:** `use Math::RiceMath::Combustion qw(frozen_sound_speed);` then `frozen_sound_speed($thermo, $n, $molar_mass, $t)`. The twin `frozen_sound_speed_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | array reference of numbers | mol | The moles of each species. | 0 or more; the total is above 0; same length as `thermo`. |
  | `molar_mass` | array reference of numbers | kg/mol | The molar mass of each species. | Above 0. |
  | `t` | number | K | The temperature. | Finite and above 0; inside the range of each species. |

- **Result:** The speed of sound in m/s. Perl gives: number.
- **Errors:** The call throws an exception object when `n`, `molar_mass` or `t` is not valid, or `t` is outside a species range. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(frozen_sound_speed);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
printf "%.6g\n", frozen_sound_speed( $thermo, [ 1, 2 ], [ 0.002, 0.004 ], 500 );
```

Output:

```text
1281.02
```

- **Method:** It uses gamma, the gas constant, the temperature and the mean molar mass.

### `rocket_frozen`

- **In plain words:** Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.

- **Call:** `use Math::RiceMath::Combustion qw(rocket_frozen);` then `rocket_frozen($thermo, $n, $molar_mass, $t_c, $pc_pe)`. The twin `rocket_frozen_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `thermo` | array reference of species hash references | none | The species data, one value for each species. | Not empty. Each value must hold the temperature. |
  | `n` | array reference of numbers | mol | The moles in the chamber. | 0 or more; the total is above 0. |
  | `molar_mass` | array reference of numbers | kg/mol | The molar mass of each species. | Above 0; same length as `n`. |
  | `t_c` | number | K | The chamber temperature. | Above 0; inside the species range. |
  | `pc_pe` | number | none | The chamber pressure divided by the exit pressure. | Above 1. |

- **Result:** A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s). Perl gives: Rocket hash.
- **Errors:** The call throws an exception object when an input is not valid, a temperature is outside a species range, or an inner search fails. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(rocket_frozen);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
my $r = rocket_frozen( $thermo, [ 1, 2 ], [ 0.002, 0.004 ], 2500, 50 );
printf "%.6g %.6g %.6g\n", @{$r}{qw(t_exit velocity_exit area_ratio)};
```

Output:

```text
977.659 5625.27 5.8165
```

- **Method:** It follows a smooth expansion with the heat capacity that changes with temperature, and finds the throat where the mass flow peaks.

### `characteristic_velocity`

- **In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

- **Call:** `use Math::RiceMath::Combustion qw(characteristic_velocity);` then `characteristic_velocity($gamma, $r_specific, $t_c)`. The twin `characteristic_velocity_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | none | The heat capacity ratio. | Finite and above 1. |
  | `r_specific` | number | J/(kg K) | The specific gas constant. | Above 0. |
  | `t_c` | number | K | The chamber temperature. | Above 0; inside the species range. |

- **Result:** The characteristic velocity in m/s. Perl gives: number.
- **Errors:** The call throws an exception object when an input is not finite or not in its range. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(characteristic_velocity);

printf "%.6g\n", characteristic_velocity( 1.4, 300, 3000 );
```

Output:

```text
1385.48
```

- **Method:** It uses the closed-form relation for a gas with constant gamma.

### `thrust_coefficient`

- **In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

- **Call:** `use Math::RiceMath::Combustion qw(thrust_coefficient);` then `thrust_coefficient($gamma, $pe_pc, $ambient_pc, $area_ratio)`. The twin `thrust_coefficient_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | none | The heat capacity ratio. | Finite and above 1. |
  | `pe_pc` | number | none | The exit pressure divided by the chamber pressure. | Above 0 and below 1. |
  | `ambient_pc` | number | none | The ambient pressure divided by the chamber pressure. | 0 or more. |
  | `area_ratio` | number | none | The exit area divided by the throat area. | 1 or more. |

- **Result:** The thrust coefficient, with no unit. Perl gives: number.
- **Errors:** The call throws an exception object when an input is not finite or not in its range. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(thrust_coefficient);

printf "%.6g\n", thrust_coefficient( 1.4, 0.02, 0.01, 8 );
```

Output:

```text
1.56617
```

- **Method:** It uses the closed-form relation, with a term for the outside pressure.

### `exhaust_velocity`

- **In plain words:** Tells you how fast the gas leaves the nozzle.

- **Call:** `use Math::RiceMath::Combustion qw(exhaust_velocity);` then `exhaust_velocity($gamma, $r_specific, $t_c, $pe_pc)`. The twin `exhaust_velocity_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | none | The heat capacity ratio. | Finite and above 1. |
  | `r_specific` | number | J/(kg K) | The specific gas constant. | Above 0. |
  | `t_c` | number | K | The chamber temperature. | Above 0; inside the species range. |
  | `pe_pc` | number | none | The exit pressure divided by the chamber pressure. | Above 0 and below 1. |

- **Result:** The exit speed in m/s. Perl gives: number.
- **Errors:** The call throws an exception object when an input is not finite or not in its range. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(exhaust_velocity);

printf "%.6g\n", exhaust_velocity( 1.4, 300, 3000, 0.02 );
```

Output:

```text
2059.06
```

- **Method:** It uses the closed-form relation for an ideal, smooth expansion.

### `area_ratio_from_mach`

- **In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

- **Call:** `use Math::RiceMath::Combustion qw(area_ratio_from_mach);` then `area_ratio_from_mach($gamma, $mach)`. The twin `area_ratio_from_mach_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | none | The heat capacity ratio. | Finite and above 1. |
  | `mach` | number | none | The Mach number. | Above 0. |

- **Result:** The local area divided by the throat area. Perl gives: number.
- **Errors:** The call throws an exception object when `gamma` or `mach` is not finite or not in its range. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(area_ratio_from_mach);

printf "%.6g\n", area_ratio_from_mach( 1.4, 2 );
```

Output:

```text
1.6875
```

- **Method:** It uses the closed-form area-Mach relation.

### `pressure_ratio_from_mach`

- **In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

- **Call:** `use Math::RiceMath::Combustion qw(pressure_ratio_from_mach);` then `pressure_ratio_from_mach($gamma, $mach)`. The twin `pressure_ratio_from_mach_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | none | The heat capacity ratio. | Finite and above 1. |
  | `mach` | number | none | The Mach number. | Above 0. |

- **Result:** The local pressure divided by the chamber pressure. Perl gives: number.
- **Errors:** The call throws an exception object when `gamma` or `mach` is not finite or not in its range. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(pressure_ratio_from_mach);

printf "%.6g\n", pressure_ratio_from_mach( 1.4, 2 );
```

Output:

```text
0.127805
```

- **Method:** It uses the closed-form smooth-flow pressure relation.

### `mach_from_area_ratio`

- **In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

- **Call:** `use Math::RiceMath::Combustion qw(mach_from_area_ratio);` then `mach_from_area_ratio($gamma, $area_ratio, $supersonic)`. The twin `mach_from_area_ratio_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | none | The heat capacity ratio. | Finite and above 1. |
  | `area_ratio` | number | none | The exit area divided by the throat area. | 1 or more. |
  | `supersonic` | integer, 0 or 1 | none | `true` for the supersonic answer, `false` for the subsonic one. | none |

- **Result:** The Mach number. At area ratio 1 it is 1. Perl gives: number.
- **Errors:** The call throws an exception object when an input is not valid, the search has no answer in its range, or the search does not finish. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(mach_from_area_ratio);

printf "%.6g\n", mach_from_area_ratio( 1.4, 1.6875, 1 );
```

Output:

```text
2
```

- **Method:** It solves the area-Mach relation for the branch that you choose.

### `normal_shock`

- **In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

- **Call:** `use Math::RiceMath::Combustion qw(normal_shock);` then `normal_shock($gamma, $mach)`. The twin `normal_shock_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | none | The heat capacity ratio. | Finite and above 1. |
  | `mach` | number | none | The Mach number. | Above 0. |

- **Result:** Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure. Perl gives: Shock hash.
- **Errors:** The call throws an exception object when `gamma` or `mach` is not finite or not in its range. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(normal_shock);

my $s = normal_shock( 1.4, 2 );
printf "%.6g %.6g %.6g %.6g %.6g\n", @{$s}{qw(mach p_ratio rho_ratio t_ratio p0_ratio)};
```

Output:

```text
0.57735 4.5 2.66667 1.6875 0.720874
```

- **Method:** It uses the closed-form shock relations.

### `mach_from_shock_pressure_ratio`

- **In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

- **Call:** `use Math::RiceMath::Combustion qw(mach_from_shock_pressure_ratio);` then `mach_from_shock_pressure_ratio($gamma, $p2_p1)`. The twin `mach_from_shock_pressure_ratio_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | none | The heat capacity ratio. | Finite and above 1. |
  | `p2_p1` | number | none | See the call. | Finite. |

- **Result:** The Mach number in front of the shock. Perl gives: number.
- **Errors:** The call throws an exception object when `gamma` or `p2_p1` is not finite or not in its range. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(mach_from_shock_pressure_ratio);

printf "%.6g\n", mach_from_shock_pressure_ratio( 1.4, 4.5 );
```

Output:

```text
2
```

- **Method:** It inverts the closed-form shock relation.

### `rocket_shifting`

- **In plain words:** Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.

- **Call:** `use Math::RiceMath::Combustion qw(rocket_shifting);` then `rocket_shifting($system, $molar_mass, $h_r, $pc_ratio, $pc_pe, $options, $n, $work)`. The twin `rocket_shifting_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `system` | hash reference with `thermo`, `formula`, `b` | none | The species and elements, made by `NewSystem`. | Valid `System`. |
  | `molar_mass` | array reference of numbers | kg/mol | The molar mass of each species. | Above 0; same length as `n`. |
  | `h_r` | number | mol K | The reactant enthalpy divided by R. | Finite. |
  | `pc_ratio` | number | none | The chamber pressure divided by the data pressure. | Above 0. |
  | `pc_pe` | number | none | The chamber pressure divided by the exit pressure. | Above 1. |
  | `options` | hash reference with `tol`, `max_iter` | none | The solver settings. | `Tol` between 0 and 1; `MaxIter` at least 1. |
  | `n` | array reference of numbers | mol | The start moles of each species. The function writes the result. | Same length as the species. |
  | `work` | array reference of numbers | none | A work slice that the function uses. | Length `EquilibriumWorkLen(elements, species)`. |

- **Result:** A rocket result, as for `rocket_frozen`. The exit moles are in `n`. Perl gives: Rocket hash; updates `n`, `work`.
- **Errors:** The call throws an exception object when an input is not valid, an equilibrium solve fails, or the throat search fails. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(equilibrium_work_len mixture_h_r rocket_shifting);

sub species {
    my ( $cp, $h, $s ) = @_;
    return {
        t_low  => 200,
        t_high => 3000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $hrt = $cp + $h / $t;
            my $sr  = $cp * log($t) + $s;
            return $kind == 0 ? $cp : $kind == 1 ? $hrt : $kind == 2 ? $sr : $hrt - $sr;
        },
    };
}
my $thermo = [ species( 3.5, -1000, 5 ), species( 4.5, -3000, 6 ) ];
my $system  = { thermo => $thermo, formula => [ 1, 2 ], b => [3] };
my $options = { tol => 1e-8, max_iter => 200 };
my $n       = [ 1, 1 ];
my $work    = [ (0) x equilibrium_work_len( 1, 2 ) ];
my $h_r = mixture_h_r( $thermo, [ 1, 1 ], 2500 );
my $r = rocket_shifting( $system, [ 0.002, 0.004 ], $h_r, 1, 50, $options, $n, $work );
printf "%.6g %.6g %.6g\n", @{$r}{qw(t_chamber velocity_exit area_ratio)};
```

Output:

```text
1809.52 5952.96 5.15848
```

- **Method:** It solves the chamber equilibrium and then solves equilibrium at the same entropy at each point of the expansion.

### Result hashes

| Result hash | Fields |
|---|---|
| Equilibrium | `t` (K), `n_total` (mol), `iterations` (a count) |
| Detonation | `mach`, `p_ratio`, `rho_ratio`, `t_ratio` (no unit) |
| Shock | `mach`, `p_ratio`, `rho_ratio`, `t_ratio`, `p0_ratio` (no unit) |
| Rocket | `t_chamber` (K), `t_throat` (K), `pt_pc`, `t_exit` (K), `velocity_exit` (m/s), `area_ratio`, `cstar` (m/s), `cf`, `isp_vacuum` (m/s) |
## Numbers with an uncertainty

More in the [guide](https://github.com/ricemath/ricemath-combustion/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Plain calls do not change: same signature, same return type, same result bits, no new argument.

A caller who has a measured number can pass `(value, std_dev)` for any input instead of a plain number. The two calls side by side:

```perl
use Math::RiceMath::Combustion qw(arrhenius_rate);
my $k = arrhenius_rate( 1e10, 0.5, 8000, 1000 );
print $k, "\n";
```

Output:

```text
106082597.403749
```

```perl
use Math::RiceMath::Combustion qw(arrhenius_rate);
my $k = arrhenius_rate( 1e10, 0.5, 8000, { value => 1000, std_dev => 10 } );
print $k->{value}, q{ }, $k->{std_dev}, "\n";
```

Output:

```text
106082597.403749 9017020.77931867
```

The result has the fields `value`, `std_dev` and `gradient` (one partial derivative for each input, in the order of the plain function). The value has the same bits as the plain result. A plain number mixed into the call counts as exact (`std_dev` 0).

The inputs count as independent. If they are not, use the `gradient` and your own correlation matrix: variance = sum over i and j of g[i] g[j] u[i] u[j] r[i][j].

A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`. A nominal value outside the range of the input is an error, as in the plain call.

Near a limit (nominal +/- 2 standard deviations leaves the range of an input) the call gives the full result and a `near_limit` warning that names the input. The result has a `warnings` array, and the call also runs `carp`.

An output with no correct `std_dev` (a jump of the function) is `undef`; the result has `unavailable`, which maps the output name to the reason. An `Uncertain` object of the RiceMath uncertain library gives an error, because its correlations would be lost; pass a hash `{ value => ..., std_dev => ... }`.


### `reflected_shock`

- **In plain words:** Find the shock that returns from a closed wall. The gas starts and ends at rest at the wall.

- **Call:** `use Math::RiceMath::Combustion qw(reflected_shock);` then `reflected_shock($gamma, $mach)`. The twin `reflected_shock_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `gamma` | number | none | The ratio of heat capacities of the gas. | Finite and above 1. |
  | `mach` | number | none | The Mach number of the incident shock. | Finite and at least 1. |

- **Result:** The Mach number, the pressure ratio, the density ratio and the temperature ratio of the reflected shock. Perl gives: hash reference with `mach`, `p_ratio`, `rho_ratio`, `t_ratio`.
- **Errors:** The call throws an exception object when `gamma` or `mach` is not finite or not in its range. The class is `Math::RiceMath::Combustion::Error::` and the kind name is `InvalidInput`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(reflected_shock);

my $r = reflected_shock( 1.4, 2.0 );
printf "%.6g %.6g %.6g %.6g\n", @{$r}{qw(mach p_ratio rho_ratio t_ratio)};
```

Output:

```text
1.73205 3.33333 2.25 1.48148
```

- **Method:** It uses the closed-form relations for a reflected shock.

### `equilibrium_sound_speed`

- **In plain words:** Find sound speed at equilibrium.

- **Call:** `use Math::RiceMath::Combustion qw(equilibrium_sound_speed);` then `equilibrium_sound_speed($system, $t, $p_ratio, $molar_mass, $options, $n, $work)`. The twin `equilibrium_sound_speed_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `system` | hash reference with `thermo`, `formula`, `b` | none | The species and elements, made by `NewSystem`. | Valid `System`. |
  | `t` | number | K | The temperature. | Finite and above 0. |
  | `p_ratio` | number | none | The pressure divided by the pressure of the species data. | Finite and above 0. |
  | `molar_mass` | array reference of numbers | kg/mol | The mass of one mole of each species. | Each above 0; same length as the species. |
  | `options` | hash reference with `tol`, `max_iter` | none | The solver settings. | `Tol` between 0 and 1; `MaxIter` at least 1. |
  | `n` | array reference of numbers | mol | The start moles of each species. The function writes the result. | Same length as the species. |
  | `work` | array reference of numbers | none | A work slice that the function uses. | Length `EquilibriumWorkLen(elements, species)`, or 4000 for small systems. |

- **Result:** The speed of sound in m/s. Perl gives: number; updates `n`, `work`.
- **Errors:** The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(equilibrium_sound_speed);

sub species {
    my ( $cp, $h0, $s0 ) = @_;
    return {
        t_low  => 200,
        t_high => 6000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $h = $h0 + $cp * ( $t - 298.15 );
            my $s = $s0 + $cp * log( $t / 298.15 );
            return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
        },
    };
}
my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
my $options = { tol => 1e-10, max_iter => 100 };
my $a = equilibrium_sound_speed( $system, 1000, 1, [ 0.001, 0.002 ], $options, [ 1, 0.5 ], [ (0) x 4000 ] );
printf "%.6g\n", $a;
```

Output:

```text
3722.42
```

- **Method:** It uses `gamma_s` of `equilibrium_derivatives` and the mean molar mass.

### `equilibrium_derivatives`

- **In plain words:** Find heat capacity and sound gamma at equilibrium.

- **Call:** `use Math::RiceMath::Combustion qw(equilibrium_derivatives);` then `equilibrium_derivatives($system, $t, $p_ratio, $options, $n, $work)`. The twin `equilibrium_derivatives_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `system` | hash reference with `thermo`, `formula`, `b` | none | The species and elements, made by `NewSystem`. | Valid `System`. |
  | `t` | number | K | The temperature. | Finite and above 0. |
  | `p_ratio` | number | none | The pressure divided by the pressure of the species data. | Finite and above 0. |
  | `options` | hash reference with `tol`, `max_iter` | none | The solver settings. | `Tol` between 0 and 1; `MaxIter` at least 1. |
  | `n` | array reference of numbers | mol | The start moles of each species. The function writes the result. | Same length as the species. |
  | `work` | array reference of numbers | none | A work slice that the function uses. | Length `EquilibriumWorkLen(elements, species)`, or 4000 for small systems. |

- **Result:** A hash reference with `equilibrium` (a hash with `t`, `n_total`, `iterations`), `cp_r`, `cv_r`, `dlnv_dlnt`, `dlnv_dlnp`, `gamma` and `gamma_s`. Perl gives: EquilibriumDerivatives hash; updates `n`, `work`.
- **Errors:** The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(equilibrium_derivatives);

sub species {
    my ( $cp, $h0, $s0 ) = @_;
    return {
        t_low  => 200,
        t_high => 6000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $h = $h0 + $cp * ( $t - 298.15 );
            my $s = $s0 + $cp * log( $t / 298.15 );
            return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
        },
    };
}
my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
my $options = { tol => 1e-10, max_iter => 100 };
my $d = equilibrium_derivatives( $system, 1000, 1, $options, [ 1, 0.5 ], [ (0) x 4000 ] );
printf "%.6g %.6g %.6g\n", @{$d}{qw(cp_r cv_r gamma_s)};
```

Output:

```text
5.00031 3.00007 1.66664
```

- **Method:** It solves the equilibrium and then solves the linear equations for the derivatives of the make-up.

### `equilibrium_newton_tp`

- **In plain words:** Solve at fixed temperature and pressure.

- **Call:** `use Math::RiceMath::Combustion qw(equilibrium_newton_tp);` then `equilibrium_newton_tp($system, $t, $p_ratio, $options, $n, $work)`. The twin `equilibrium_newton_tp_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `system` | hash reference with `thermo`, `formula`, `b` | none | The species and elements, made by `NewSystem`. | Valid `System`. |
  | `t` | number | K | The temperature. | Finite and above 0. |
  | `p_ratio` | number | none | The pressure divided by the pressure of the species data. | Finite and above 0. |
  | `options` | hash reference with `tol`, `max_iter` | none | The solver settings. | `Tol` between 0 and 1; `MaxIter` at least 1. |
  | `n` | array reference of numbers | mol | The start moles of each species. The function writes the result. | Same length as the species. |
  | `work` | array reference of numbers | none | A work slice that the function uses. | Length `EquilibriumWorkLen(elements, species)`, or 4000 for small systems. |

- **Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`. Perl gives: Equilibrium hash; updates `n`, `work`.
- **Errors:** The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(equilibrium_newton_tp);

sub species {
    my ( $cp, $h0, $s0 ) = @_;
    return {
        t_low  => 200,
        t_high => 6000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $h = $h0 + $cp * ( $t - 298.15 );
            my $s = $s0 + $cp * log( $t / 298.15 );
            return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
        },
    };
}
my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
my $options = { tol => 1e-10, max_iter => 100 };
my $eq = equilibrium_newton_tp( $system, 1000, 1, $options, [ 1, 0.5 ], [ (0) x 4000 ] );
printf "%.6g %.6g %d\n", @{$eq}{qw(t n_total iterations)};
```

Output:

```text
1000 1.99988 10
```

- **Method:** It solves the equilibrium conditions with a Newton iteration; it gives the same state as `equilibrium_tp`.

### `equilibrium_newton_hp`

- **In plain words:** Solve at fixed enthalpy and pressure.

- **Call:** `use Math::RiceMath::Combustion qw(equilibrium_newton_hp);` then `equilibrium_newton_hp($system, $h_r, $p_ratio, $t_start, $options, $n, $work)`. The twin `equilibrium_newton_hp_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `system` | hash reference with `thermo`, `formula`, `b` | none | The species and elements, made by `NewSystem`. | Valid `System`. |
  | `h_r` | number | K | The enthalpy divided by the gas constant R. | Finite. |
  | `p_ratio` | number | none | The pressure divided by the pressure of the species data. | Finite and above 0. |
  | `t_start` | number | K | The first guess of the temperature. | Finite and above 0. |
  | `options` | hash reference with `tol`, `max_iter` | none | The solver settings. | `Tol` between 0 and 1; `MaxIter` at least 1. |
  | `n` | array reference of numbers | mol | The start moles of each species. The function writes the result. | Same length as the species. |
  | `work` | array reference of numbers | none | A work slice that the function uses. | Length `EquilibriumWorkLen(elements, species)`, or 4000 for small systems. |

- **Result:** The temperature that was found, the total moles and the number of iterations. The moles of each species are in `n`. Perl gives: Equilibrium hash; updates `n`, `work`.
- **Errors:** The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(equilibrium_newton_hp);

sub species {
    my ( $cp, $h0, $s0 ) = @_;
    return {
        t_low  => 200,
        t_high => 6000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $h = $h0 + $cp * ( $t - 298.15 );
            my $s = $s0 + $cp * log( $t / 298.15 );
            return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
        },
    };
}
my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
my $options = { tol => 1e-10, max_iter => 100 };
my $eq = equilibrium_newton_hp( $system, 1000, 1, 1000, $options, [ 1, 0.5 ], [ (0) x 4000 ] );
printf "%.6g %.6g %d\n", @{$eq}{qw(t n_total iterations)};
```

Output:

```text
498.298 1.99943 9
```

- **Method:** It adds the temperature to the Newton unknowns and keeps the enthalpy fixed.

### `equilibrium_newton_sp`

- **In plain words:** Solve at fixed entropy and pressure.

- **Call:** `use Math::RiceMath::Combustion qw(equilibrium_newton_sp);` then `equilibrium_newton_sp($system, $s_r, $p_ratio, $t_start, $options, $n, $work)`. The twin `equilibrium_newton_sp_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `system` | hash reference with `thermo`, `formula`, `b` | none | The species and elements, made by `NewSystem`. | Valid `System`. |
  | `s_r` | number | none | The entropy divided by the gas constant R. | Finite. |
  | `p_ratio` | number | none | The pressure divided by the pressure of the species data. | Finite and above 0. |
  | `t_start` | number | K | The first guess of the temperature. | Finite and above 0. |
  | `options` | hash reference with `tol`, `max_iter` | none | The solver settings. | `Tol` between 0 and 1; `MaxIter` at least 1. |
  | `n` | array reference of numbers | mol | The start moles of each species. The function writes the result. | Same length as the species. |
  | `work` | array reference of numbers | none | A work slice that the function uses. | Length `EquilibriumWorkLen(elements, species)`, or 4000 for small systems. |

- **Result:** The temperature that was found, the total moles and the number of iterations. The moles of each species are in `n`. Perl gives: Equilibrium hash; updates `n`, `work`.
- **Errors:** The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(equilibrium_newton_sp);

sub species {
    my ( $cp, $h0, $s0 ) = @_;
    return {
        t_low  => 200,
        t_high => 6000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $h = $h0 + $cp * ( $t - 298.15 );
            my $s = $s0 + $cp * log( $t / 298.15 );
            return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
        },
    };
}
my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
my $options = { tol => 1e-10, max_iter => 100 };
my $eq = equilibrium_newton_sp( $system, 50, 1, 1000, $options, [ 1, 0.5 ], [ (0) x 4000 ] );
printf "%.6g %.6g %d\n", @{$eq}{qw(t n_total iterations)};
```

Output:

```text
2203.06 1.99997 11
```

- **Method:** It adds the temperature to the Newton unknowns and keeps the entropy fixed.

### `equilibrium_condensed_tp`

- **In plain words:** Finds the gas and solid or liquid amounts at a given temperature and pressure.

- **Call:** `use Math::RiceMath::Combustion qw(equilibrium_condensed_tp);` then `equilibrium_condensed_tp($system, $gas_species, $t, $p_ratio, $options, $n, $work)`. The twin `equilibrium_condensed_tp_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `system` | hash reference with `thermo`, `formula`, `b` | none | The species and elements, made by `NewSystem`. | Valid `System`. |
  | `gas_species` | integer | none | The number of species that are gas. The species after them are condensed. | From 0 to the number of species. |
  | `t` | number | K | The temperature. | Finite and above 0. |
  | `p_ratio` | number | none | The pressure divided by the pressure of the species data. | Finite and above 0. |
  | `options` | hash reference with `tol`, `max_iter` | none | The solver settings. | `Tol` between 0 and 1; `MaxIter` at least 1. |
  | `n` | array reference of numbers | mol | The start moles of each species. The function writes the result. | Same length as the species. |
  | `work` | array reference of numbers | none | A work slice that the function uses. | Length `EquilibriumWorkLen(elements, species)`, or 4000 for small systems. |

- **Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`. Perl gives: Equilibrium hash; updates `n`, `work`.
- **Errors:** The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(equilibrium_condensed_tp);

sub species {
    my ( $cp, $h0, $s0 ) = @_;
    return {
        t_low  => 200,
        t_high => 6000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $h = $h0 + $cp * ( $t - 298.15 );
            my $s = $s0 + $cp * log( $t / 298.15 );
            return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
        },
    };
}
my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
my $options = { tol => 1e-10, max_iter => 100 };
my $eq = equilibrium_condensed_tp( $system, 1, 1000, 1, $options, [ 1, 0.5 ], [ (0) x 4000 ] );
printf "%.6g %.6g %d\n", @{$eq}{qw(t n_total iterations)};
```

Output:

```text
1000 2 6
```

- **Method:** It solves the gas equilibrium and adds or drops the condensed species until the conditions hold.

### `equilibrium_ions_tp`

- **In plain words:** Finds charged gas amounts while keeping total charge zero.

- **Call:** `use Math::RiceMath::Combustion qw(equilibrium_ions_tp);` then `equilibrium_ions_tp($system, $charges, $electron, $t, $p_ratio, $options, $n, $work)`. The twin `equilibrium_ions_tp_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `system` | hash reference with `thermo`, `formula`, `b` | none | The species and elements, made by `NewSystem`. | Valid `System`. |
  | `charges` | array reference of numbers | e | The electric charge of each species, in units of the proton charge. | One whole number for each species; at least one positive. |
  | `electron` | integer | none | The index of the electron species. | The index of an atomless species of charge -1. |
  | `t` | number | K | The temperature. | Finite and above 0. |
  | `p_ratio` | number | none | The pressure divided by the pressure of the species data. | Finite and above 0. |
  | `options` | hash reference with `tol`, `max_iter` | none | The solver settings. | `Tol` between 0 and 1; `MaxIter` at least 1. |
  | `n` | array reference of numbers | mol | The start moles of each species. The function writes the result. | Same length as the species. |
  | `work` | array reference of numbers | none | A work slice that the function uses. | Length `EquilibriumWorkLen(elements, species)`, or 4000 for small systems. |

- **Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`. Perl gives: Equilibrium hash; updates `n`, `work`.
- **Errors:** The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**
  This example uses a system with no electron species, so it shows the error that the function gives. Use a system that has an atomless species of charge -1 for a real solve.

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(equilibrium_ions_tp);

sub species {
    my ( $cp, $h0, $s0 ) = @_;
    return {
        t_low  => 200,
        t_high => 6000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $h = $h0 + $cp * ( $t - 298.15 );
            my $s = $s0 + $cp * log( $t / 298.15 );
            return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
        },
    };
}
my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
my $options = { tol => 1e-10, max_iter => 100 };
my $ok = eval { equilibrium_ions_tp( $system, [ 1, 0 ], 1, 1000, 1, $options, [ 1, 0.5 ], [ (0) x 4000 ] ); 1 };
if ( !$ok ) {
    my $error = $@;
    die $error if !ref $error || !$error->isa('Math::RiceMath::Combustion::Error');
    printf "%s %s\n", $error->kind_name, $error->field;
}
```

Output:

```text
invalid_input electron
```

- **Method:** It adds the charge balance to the atom balance and solves for the ion and electron moles.

### `rocket_finite_area`

- **In plain words:** Find the gas states and nozzle performance when the combustion chamber has a finite area.

- **Call:** `use Math::RiceMath::Combustion qw(rocket_finite_area);` then `rocket_finite_area($system, $molar_mass, $h_r, $pinj_ratio, $pinj_pe, $ac_at, $n_injector, $n_combustor, $n_exit, $work)`. The twin `rocket_finite_area_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `system` | hash reference with `thermo`, `formula`, `b` | none | The species and elements, made by `NewSystem`. | Valid `System`. |
  | `molar_mass` | array reference of numbers | kg/mol | The mass of one mole of each species. | Each above 0; same length as the species. |
  | `h_r` | number | K | The enthalpy divided by the gas constant R. | Finite. |
  | `pinj_ratio` | number | none | The injector pressure divided by the pressure of the species data. | Finite and above 0. |
  | `pinj_pe` | number | none | The injector pressure divided by the exit pressure. | Finite and above 1. |
  | `ac_at` | number | none | The combustor area divided by the throat area. | Finite and above 1. |
  | `n_injector` | array reference of numbers | mol | The moles of each species at the injector. The function writes the result here. | One value for each species. |
  | `n_combustor` | array reference of numbers | mol | The moles of each species at the end of the combustor. The function writes the result here. | One value for each species. |
  | `n_exit` | array reference of numbers | mol | The moles of each species at the exit. The function writes the result here. | One value for each species. |
  | `work` | array reference of numbers | none | A work slice that the function uses. | Length `EquilibriumWorkLen(elements, species)`, or 4000 for small systems. |

- **Result:** A hash reference with `injector` and `combustor` (each a hash with `t`, `p_ratio`, `velocity`, `n_total`), `p_inf_ratio` and `rocket` (a hash with `t_chamber`, `t_throat`, `pt_pc`, `t_exit`, `velocity_exit`, `area_ratio`, `cstar`, `cf`, `isp_vacuum`). Perl gives: FiniteAreaRocket hash; updates `n_injector`, `n_combustor`, `n_exit`, `work`.
- **Errors:** The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(rocket_finite_area);

sub species {
    my ( $cp, $h0, $s0 ) = @_;
    return {
        t_low  => 200,
        t_high => 6000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $h = $h0 + $cp * ( $t - 298.15 );
            my $s = $s0 + $cp * log( $t / 298.15 );
            return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
        },
    };
}
my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
my $options = { tol => 1e-10, max_iter => 100 };
my $r = rocket_finite_area(
    $system, [ 0.001, 0.002 ], 15000, 1, 100, 2, [ 1, 0.5 ], [ 1, 0.5 ], [ 1, 0.5 ], [ (0) x 4000 ]
);
printf "%.6g %.6g %.6g\n", $r->{injector}{t}, $r->{combustor}{p_ratio}, $r->{rocket}{isp_vacuum};
```

Output:

```text
3298.16 0.87095 11131.1
```

- **Method:** It solves the injector state, the combustor state with momentum loss, and then the nozzle expansion.

### `rocket_finite_area_with_options`

- **In plain words:** Find the finite-area chamber and nozzle result with your chosen solve limits.

- **Call:** `use Math::RiceMath::Combustion qw(rocket_finite_area_with_options);` then `rocket_finite_area_with_options($system, $molar_mass, $h_r, $pinj_ratio, $pinj_pe, $ac_at, $options, $n_injector, $n_combustor, $n_exit, $work)`. The twin `rocket_finite_area_with_options_f32` takes the same arguments and uses single precision (binary32).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `system` | hash reference with `thermo`, `formula`, `b` | none | The species and elements, made by `NewSystem`. | Valid `System`. |
  | `molar_mass` | array reference of numbers | kg/mol | The mass of one mole of each species. | Each above 0; same length as the species. |
  | `h_r` | number | K | The enthalpy divided by the gas constant R. | Finite. |
  | `pinj_ratio` | number | none | The injector pressure divided by the pressure of the species data. | Finite and above 0. |
  | `pinj_pe` | number | none | The injector pressure divided by the exit pressure. | Finite and above 1. |
  | `ac_at` | number | none | The combustor area divided by the throat area. | Finite and above 1. |
  | `options` | hash reference with `tol`, `max_iter` | none | The solver settings. | `Tol` between 0 and 1; `MaxIter` at least 1. |
  | `n_injector` | array reference of numbers | mol | The moles of each species at the injector. The function writes the result here. | One value for each species. |
  | `n_combustor` | array reference of numbers | mol | The moles of each species at the end of the combustor. The function writes the result here. | One value for each species. |
  | `n_exit` | array reference of numbers | mol | The moles of each species at the exit. The function writes the result here. | One value for each species. |
  | `work` | array reference of numbers | none | A work slice that the function uses. | Length `EquilibriumWorkLen(elements, species)`, or 4000 for small systems. |

- **Result:** A hash reference with `injector` and `combustor` (each a hash with `t`, `p_ratio`, `velocity`, `n_total`), `p_inf_ratio` and `rocket` (a hash with `t_chamber`, `t_throat`, `pt_pc`, `t_exit`, `velocity_exit`, `area_ratio`, `cstar`, `cf`, `isp_vacuum`). Perl gives: FiniteAreaRocket hash; updates `n_injector`, `n_combustor`, `n_exit`, `work`.
- **Errors:** The call throws an exception object when an input or a list size is not valid, a temperature is outside the range of a species, the iteration does not settle in the limit, or the matrix cannot be solved. The class is `Math::RiceMath::Combustion::Error::` and a kind name such as `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`. Read `kind_name`, `field` and `reason`, then correct that input. See [Errors](#errors).
- **Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Combustion qw(rocket_finite_area_with_options);

sub species {
    my ( $cp, $h0, $s0 ) = @_;
    return {
        t_low  => 200,
        t_high => 6000,
        eval   => sub {
            my ( undef, $kind, $t ) = @_;
            my $h = $h0 + $cp * ( $t - 298.15 );
            my $s = $s0 + $cp * log( $t / 298.15 );
            return $kind == 0 ? $cp : $kind == 1 ? $h / $t : $kind == 2 ? $s : $h / $t - $s;
        },
    };
}
my $system  = { thermo => [ species( 2.5, 0, 20 ), species( 3.5, -1000, 30 ) ], formula => [ 1, 2 ], b => [2] };
my $options = { tol => 1e-10, max_iter => 100 };
my $r = rocket_finite_area_with_options(
    $system, [ 0.001, 0.002 ], 15000, 1, 100, 2, $options, [ 1, 0.5 ], [ 1, 0.5 ], [ 1, 0.5 ], [ (0) x 4000 ]
);
printf "%.6g %.6g %.6g\n", $r->{injector}{t}, $r->{combustor}{p_ratio}, $r->{rocket}{isp_vacuum};
```

Output:

```text
3298.16 0.87095 11131.1
```

- **Method:** It is the method of `rocket_finite_area`, with the `tol` and `max_iter` of `options`.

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

## Number types

- Unsuffixed functions use binary64 (a Perl number as a C double). The `_f32` twins round the inputs to binary32 and return Perl numbers.
- Counts and `supersonic` are integers. `equilibrium_work_len` returns an integer in both precisions.
- Both precisions use the Rust core and its libm math.

## Accuracy

Equal inputs and callback results give the result bits of the Rust core, because the module calls the same compiled library. Perl callbacks that do their own math need not match those bits. The tests replay the results that the native library gives for the test table, and compare the Perl results with them. The largest difference that the tests accept is zero bits for a call that has no Perl callback math.

## Release notes

Newest first. Only the changes that a Perl user can see are here.

- Released: the Perl module version 0.1.2 is on CPAN. Install it with `cpanm Math::RiceMath::Combustion`. You can also build it from a checkout (see [Install](#install)).

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-combustion/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-combustion/issues).

## Technical notes

### Why this route

FFI::Platypus calls the existing shared C library without an XS extension or a
second numerical implementation. Both precisions use the Rust core and its libm
math. The binding owns native argument buffers and a separate error detail for
each call. Equal inputs and callback results give the core's result bits;
Perl callbacks that evaluate their own mathematics need not match libm bits.
See [the C interface](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) for units, domains, validation order and ABI details.

### Lint and tests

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


The test `perl/t/22-page-examples.t` runs the example of each function section of this page and compares its output with the text block after it. `perl/t/20-docs.t` checks the quick start program and its output.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
