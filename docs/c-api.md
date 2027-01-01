# ricemath-combustion, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-combustion/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-combustion/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-combustion/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-combustion/blob/main/vb/README.md)

When a fuel burns, the gas gets hot and its parts change. This library calculates what happens. It tells you how hot a flame gets. It tells you which gases are in the hot mixture. It tells you how fast the gas leaves a rocket nozzle. Engineers who design engines, burners and rockets use it. Students and researchers use it too. For example, you can ask: "If I burn hydrogen in oxygen at a set pressure, how hot is the flame, and how much water is in it?" You give the library the data of each gas. The library does the sums and gives you the answer.

## Install

Build the C library from a checkout:

```sh
cargo build --release -p ricemath-combustion-capi
```

- Versions: you need a Rust toolchain to build, and a C99 compiler (or a C++11 compiler) to use the header.
- Platforms: on Linux the build gives `target/release/libricemath_combustion_capi.a` and `target/release/libricemath_combustion_capi.so`. File names and system link flags depend on the platform.
- Include line: `#include "ricemath_combustion.h"`, with `-I capi/include`. The header is [capi/include/ricemath_combustion.h](https://github.com/ricemath/ricemath-combustion/blob/main/capi/include/ricemath_combustion.h). The header also works in C++ (it has `extern "C"`).
- Link line: `cc -std=c99 -I capi/include main.c target/release/libricemath_combustion_capi.a -ldl -lpthread -lm -o main`

## Prebuilt archives

Get versioned archives from [GitHub Releases](https://github.com/ricemath/ricemath-combustion/releases).
The archive name is `ricemath-combustion-capi-<version>-<target>.tar.gz`.
On Windows, the name is `ricemath-combustion-capi-<version>-<target>.zip`.

| Archive name ending | Platform | Processor level |
|---|---|---|
| `<target>` (normal, recommended) | every target below | baseline |
| `x86_64-unknown-linux-gnu-x86-64-v3` | Linux, x86_64 | x86-64-v3 |
| `x86_64-unknown-linux-gnu-x86-64-v4` | Linux, x86_64 | x86-64-v4 |
| `x86_64-pc-windows-msvc-x86-64-v3` | Windows, x86_64 | x86-64-v3 |
| `x86_64-pc-windows-msvc-x86-64-v4` | Windows, x86_64 | x86-64-v4 |

The normal archive is the first choice. It runs on every processor of its target.
These targets have a normal archive:

| Target | Platform |
|---|---|
| `x86_64-unknown-linux-gnu` | Linux, x86_64, GNU libc |
| `aarch64-unknown-linux-gnu` | Linux, ARM64, GNU libc |
| `x86_64-apple-darwin` | macOS, Intel |
| `aarch64-apple-darwin` | macOS, Apple silicon |
| `x86_64-pc-windows-msvc` | Windows, x86_64, MSVC |
| `aarch64-pc-windows-msvc` | Windows, ARM64, MSVC |

A level archive is named `ricemath-combustion-capi-<version>-<target>-<level>`.
It is built for a fixed processor level, with no fused multiply-add, so its results have the same bits as the normal archive.
A program that uses a level archive stops on a processor below that level.
To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`.
The end of its output lists the levels that the processor supports (for example `x86-64-v3 (supported, searched)`).
When a release runner has no x86-64-v4 processor, the archive is built and not run.
The release text then has a line `<target> <level>: built and not run`.

Each archive has an `include/` folder with the C99 header.
The `lib/` folder has the shared and static libraries.
The Windows archive also has the DLL import library.
Each archive includes `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.
Linux archives use Ubuntu 24.04 and require a compatible GNU libc.

Download all ten archives and `SHA256SUMS.txt` to one folder.
In that folder, run this command:

```sh
sha256sum -c SHA256SUMS.txt
```

Each archive must show `OK`.
To check one archive, select its line from `SHA256SUMS.txt`:

```sh
grep 'ricemath-combustion-capi-<version>-<target>.tar.gz$' SHA256SUMS.txt | sha256sum -c -
```

For Windows, use the `.zip` file name in the command.
Extract the archive after the check passes.
Use its `include/` folder for the compiler include path.
Use its `lib/` folder for the linker library path.
Put its shared library on the runtime library path when you use shared linking.
The shared library is named by its file name (SONAME on Linux, `@rpath` install name on macOS), so a program finds it in a standard folder or through the rpath you set, not in the build folder.

Tag pushes for `v<version>` or `c-v<version>` attach the archives to a release.
The tag version must match `Cargo.toml`.
A manual workflow run builds workflow artifacts only.
The build uses a fixed Rust version and locked dependencies.
Archive entries have a fixed order, timestamp, and file mode.

## Quick start

This complete program gets a result:

```c
#include "ricemath_combustion.h"
#include <stdio.h>

int main(void) {
    RmCombustionShock out;
    RmCombustionErrorDetail detail;
    int32_t code = rm_combustion_normal_shock(1.4, 2.0, &out, &detail);
    if (code != 0) {
        return 1;
    }
    printf("p_ratio=%.15g mach=%.15g\n", out.p_ratio, out.mach);
    return 0;
}
```

```text
p_ratio=4.5 mach=0.577350269189626
```

This complete program shows an error. The call has gamma 1, which is not allowed:

```c
#include "ricemath_combustion.h"
#include <stdio.h>

int main(void) {
    double out;
    RmCombustionErrorDetail detail;
    int32_t code = rm_combustion_area_ratio_from_mach(1.0, 2.0, &out, &detail);
    printf("kind=%s position=%d field=%s\n", rm_combustion_error_kind_name(code), (int)(code / 256 - 1), detail.field);
    return 0;
}
```

```text
kind=invalid_input position=0 field=gamma
```

## Functions

Each function below has a double precision version and a single precision version with the suffix `_f32`. The `_f32` version uses `float` and the structs with the suffix `_f32`. Computation names are `rm_combustion_` followed by the function name. The sections are named with the function name without that prefix.

Species data comes from your code. A species is a `RmCombustionThermo` value: a context pointer `ctx`, the temperature bounds `t_low` and `t_high` in K, and a callback `eval(ctx, kind, t)`. The kinds are 0 for cp/R, 1 for h/(R t), 2 for s/R and 3 for g/(R t). The examples below use toy species with a constant heat capacity. They are not real substances. Each example is the body of `main` after these lines:

```c
#include "ricemath_combustion.h"
#include <math.h>
#include <stdio.h>

/* A toy species: its heat capacity is constant (3.5 R). */
static double toy_eval(void *ctx, int32_t kind, double t) {
    const double h0 = *(const double *)ctx;
    const double h = 3.5 + h0 / t; /* h/(R t) */
    const double s = 3.5 * log(t) + 1.0; /* s/R */
    return kind == 0 ? 3.5 : kind == 1 ? h : kind == 2 ? s : h - s;
}

static double offset[2] = {0.0, -10000.0}; /* species B has a lower energy than species A */

int main(void) {
    const RmCombustionThermo thermo[2] = {{&offset[0], 200.0, 6000.0, toy_eval},
                                          {&offset[1], 200.0, 6000.0, toy_eval}};
    const double formula2[2] = {1.0, 1.0};
    const double b1[1] = {1.0};
    const RmCombustionSystem sys = {thermo, 2, formula2, 2, b1, 1};
    const RmCombustionOptions opts = {1e-10, 200};
    const double nmol[2] = {1.0, 2.0};
    const double nprod[2] = {2.0, 2.0};
    const double fuel[2] = {1.0, 0.0};
    const double burnt[2] = {0.0, 1.0};
    const double nu[2] = {-1.0, 1.0};
    const double molar[2] = {0.028, 0.03};
    const double valence[3] = {4.0, 1.0, -2.0};
    const double fuelatoms[3] = {1.0, 4.0, 0.0};
    const double oxatoms[3] = {0.0, 0.0, 2.0};
    RmCombustionErrorDetail detail;
```

Not in this language: Nasa7::new, Nasa9::new, System::new, Options::validate. In C you build a species with the callback.

| Function | C name | Use |
|---|---|---|
| [`mixture_cp_r`](#mixture_cp_r) | `rm_combustion_mixture_cp_r` | Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. |
| [`mixture_h_r`](#mixture_h_r) | `rm_combustion_mixture_h_r` | Tells you how much heat energy a gas mixture holds at constant pressure. |
| [`mixture_s_r`](#mixture_s_r) | `rm_combustion_mixture_s_r` | Tells you the entropy of a gas mixture. |
| [`temperature_from_enthalpy`](#temperature_from_enthalpy) | `rm_combustion_temperature_from_enthalpy` | Tells you the temperature of a mixture when you know how much heat energy it holds. |
| [`temperature_from_entropy`](#temperature_from_entropy) | `rm_combustion_temperature_from_entropy` | Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. |
| [`element_totals`](#element_totals) | `rm_combustion_element_totals` | Counts how many atoms of each element are in a mixture. |
| [`stoichiometric_ratio`](#stoichiometric_ratio) | `rm_combustion_stoichiometric_ratio` | Tells you how much oxidizer a fuel needs to burn completely. |
| [`equivalence_ratio`](#equivalence_ratio) | `rm_combustion_equivalence_ratio` | Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). |
| [`reaction_h_r`](#reaction_h_r) | `rm_combustion_reaction_h_r` | Tells you how much heat a reaction gives or takes. |
| [`reaction_ln_kp`](#reaction_ln_kp) | `rm_combustion_reaction_ln_kp` | Tells you which side of a reaction the balance favors. |
| [`mixture_u_r`](#mixture_u_r) | `rm_combustion_mixture_u_r` | Tells you how much heat energy a gas holds in a closed box of fixed size. |
| [`flame_temperature_hp`](#flame_temperature_hp) | `rm_combustion_flame_temperature_hp` | Tells you how hot a flame gets at constant pressure when you know the burnt gases. |
| [`flame_temperature_uv`](#flame_temperature_uv) | `rm_combustion_flame_temperature_uv` | Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. |
| [`explosion_pressure_ratio`](#explosion_pressure_ratio) | `rm_combustion_explosion_pressure_ratio` | Tells you how many times the pressure rises when a mixture burns in a closed vessel. |
| [`flame_temperature_hp_loss`](#flame_temperature_hp_loss) | `rm_combustion_flame_temperature_hp_loss` | Tells you how hot a flame gets at constant pressure when some heat leaves the flame. |
| [`preheat_temperature_hp`](#preheat_temperature_hp) | `rm_combustion_preheat_temperature_hp` | Tells you how warm you must heat the reactants to reach a flame temperature that you want. |
| [`cj_detonation`](#cj_detonation) | `rm_combustion_cj_detonation` | Tells you how a detonation wave moves through a gas. |
| [`equilibrium_work_len`](#equilibrium_work_len) | `rm_combustion_equilibrium_work_len` | Tells you how much work space the equilibrium functions need. |
| [`equilibrium_tp`](#equilibrium_tp) | `rm_combustion_equilibrium_tp` | Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled. |
| [`equilibrium_hp`](#equilibrium_hp) | `rm_combustion_equilibrium_hp` | Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. |
| [`equilibrium_sp`](#equilibrium_sp) | `rm_combustion_equilibrium_sp` | Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure. |
| [`solve_dense`](#solve_dense) | `rm_combustion_solve_dense` | Solves a small set of linear equations. |
| [`characteristic_velocity`](#characteristic_velocity) | `rm_combustion_characteristic_velocity` | Tells you how well a rocket chamber turns heat into thrust. |
| [`thrust_coefficient`](#thrust_coefficient) | `rm_combustion_thrust_coefficient` | Tells you how much a nozzle multiplies the chamber pressure into thrust. |
| [`exhaust_velocity`](#exhaust_velocity) | `rm_combustion_exhaust_velocity` | Tells you how fast the gas leaves the nozzle. |
| [`area_ratio_from_mach`](#area_ratio_from_mach) | `rm_combustion_area_ratio_from_mach` | Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number. |
| [`pressure_ratio_from_mach`](#pressure_ratio_from_mach) | `rm_combustion_pressure_ratio_from_mach` | Tells you how far the pressure drops in a nozzle at a given Mach number. |
| [`mach_from_area_ratio`](#mach_from_area_ratio) | `rm_combustion_mach_from_area_ratio` | Tells you the Mach number at a place in the nozzle when you know its area. |
| [`normal_shock`](#normal_shock) | `rm_combustion_normal_shock` | Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state. |
| [`mach_from_shock_pressure_ratio`](#mach_from_shock_pressure_ratio) | `rm_combustion_mach_from_shock_pressure_ratio` | Tells you how fast a shock moves when you know how much it raises the pressure. |
| [`frozen_gamma`](#frozen_gamma) | `rm_combustion_frozen_gamma` | Tells you the gamma of a mixture at one temperature when its make-up stays fixed. |
| [`frozen_sound_speed`](#frozen_sound_speed) | `rm_combustion_frozen_sound_speed` | Tells you how fast sound moves in a mixture whose make-up stays fixed. |
| [`rocket_frozen`](#rocket_frozen) | `rm_combustion_rocket_frozen` | Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. |
| [`rocket_shifting`](#rocket_shifting) | `rm_combustion_rocket_shifting` | Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. |
| [`reaction_s_r`](#reaction_s_r) | `rm_combustion_reaction_s_r` | Tells you how much the disorder of the energy changes in a reaction. |
| [`reaction_cp_r`](#reaction_cp_r) | `rm_combustion_reaction_cp_r` | Tells you how the heat of a reaction changes when the temperature rises. |
| [`reaction_ln_kc`](#reaction_ln_kc) | `rm_combustion_reaction_ln_kc` | Tells you which side of a reaction the balance favors, in terms of concentration and not pressure. |
| [`arrhenius_rate`](#arrhenius_rate) | `rm_combustion_arrhenius_rate` | Tells you how fast a reaction goes at a given temperature. |
| [`reverse_rate_constant`](#reverse_rate_constant) | `rm_combustion_reverse_rate_constant` | Tells you how fast a reaction runs backward when you know its forward speed and its balance. |
| [`rate_of_progress`](#rate_of_progress) | `rm_combustion_rate_of_progress` | Tells you how fast a reaction moves forward, net of the backward movement. |

### `mixture_cp_r`

- **In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

- **Call:** The C declaration from the header. The function `rm_combustion_mixture_cp_r_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_mixture_cp_r(const RmCombustionThermo *thermo, size_t thermo_len, const double *n, size_t n_len, double t, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | the species. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `n` | `const double *` | mol | the moles of each species (0 or more, total above 0). The caller owns the memory | must not be NULL, even for an empty list |
  | `n_len` | `size_t` | count | Number of elements of `n`, not bytes | must match the list |
  | `t` | `double` | K | the temperature in K, above 0 and inside the range of each species | above 0 |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The heat capacity divided by R, in the unit of `n` (moles). The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `n` has the wrong length or a bad number, `t` is not valid, or `t` is outside the range of a species. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_mixture_cp_r(thermo, 2, nmol, 2, 300.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=10.5
  ```

- **Method:** It adds the heat capacity of each species, weighted by its moles.

### `mixture_h_r`

- **In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

- **Call:** The C declaration from the header. The function `rm_combustion_mixture_h_r_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_mixture_h_r(const RmCombustionThermo *thermo, size_t thermo_len, const double *n, size_t n_len, double t, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | the species. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `n` | `const double *` | mol | the moles (0 or more, total above 0). The caller owns the memory | must not be NULL, even for an empty list |
  | `n_len` | `size_t` | count | Number of elements of `n`, not bytes | must match the list |
  | `t` | `double` | K | the temperature in K, inside the range of each species | inside the range of each species |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The enthalpy divided by R, in mole kelvin. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `n` is not valid, `t` is not valid, or `t` is outside a species range. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_mixture_h_r(thermo, 2, nmol, 2, 300.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=-16850
  ```

- **Method:** It adds the enthalpy of each species, weighted by its moles.

### `mixture_s_r`

- **In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

- **Call:** The C declaration from the header. The function `rm_combustion_mixture_s_r_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_mixture_s_r(const RmCombustionThermo *thermo, size_t thermo_len, const double *n, size_t n_len, double t, double p_ratio, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | the species. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `n` | `const double *` | mol | the moles (0 or more, total above 0). The caller owns the memory | must not be NULL, even for an empty list |
  | `n_len` | `size_t` | count | Number of elements of `n`, not bytes | must match the list |
  | `t` | `double` | K | the temperature in K | finite number |
  | `p_ratio` | `double` | none | the pressure divided by the pressure of the species data, above 0, no unit | above 0 |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The entropy divided by R, with the term for the mixing of the species. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `n`, `t` or `p_ratio` is not valid, or `t` is outside a species range. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_mixture_s_r(thermo, 2, nmol, 2, 300.0, 1.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=64.7992584887745
  ```

- **Method:** It adds the entropy of each species, the mixing term and the pressure term.

### `temperature_from_enthalpy`

- **In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

- **Call:** The C declaration from the header. The function `rm_combustion_temperature_from_enthalpy_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_temperature_from_enthalpy(const RmCombustionThermo *thermo, size_t thermo_len, const double *n, size_t n_len, double h_r, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | the species. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `n` | `const double *` | mol | the moles (0 or more, total above 0). The caller owns the memory | must not be NULL, even for an empty list |
  | `n_len` | `size_t` | count | Number of elements of `n`, not bytes | must match the list |
  | `h_r` | `double` | mol K | the enthalpy divided by R in mole kelvin | finite number |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The temperature in K. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `n` or `h_r` is not valid, the species ranges do not overlap, `h_r` is outside the range, or the search does not finish in 200 steps. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_temperature_from_enthalpy(thermo, 2, nmol, 2, 11500.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=3000
  ```

- **Method:** It searches the temperature range with a bracketing root search.

### `temperature_from_entropy`

- **In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

- **Call:** The C declaration from the header. The function `rm_combustion_temperature_from_entropy_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_temperature_from_entropy(const RmCombustionThermo *thermo, size_t thermo_len, const double *n, size_t n_len, double s_r, double p_ratio, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | the species. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `n` | `const double *` | mol | the moles. The caller owns the memory | must not be NULL, even for an empty list |
  | `n_len` | `size_t` | count | Number of elements of `n`, not bytes | must match the list |
  | `s_r` | `double` | mol | the entropy divided by R | finite number |
  | `p_ratio` | `double` | none | the new pressure divided by the data pressure, above 0, no unit | above 0 |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The temperature in K. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when an input is not valid, the species ranges do not overlap, `s_r` is outside the range, or the search does not finish in 200 steps. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_temperature_from_entropy(thermo, 2, nmol, 2, 76.0, 1.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=871.764886028813
  ```

- **Method:** It searches the temperature range with a bracketing root search.

### `element_totals`

- **In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

- **Call:** The C declaration from the header. The function `rm_combustion_element_totals_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_element_totals(const double *formula, size_t formula_len, const double *n, size_t n_len, double *b, size_t b_len, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `formula` | `const double *` | see meaning | the atoms of each element in each species (one row for each element, one column for each species). The caller owns the memory | must not be NULL, even for an empty list |
  | `formula_len` | `size_t` | count | Number of elements of `formula`, not bytes | must match the list |
  | `n` | `const double *` | mol | the moles of each species (0 or more). The caller owns the memory | must not be NULL, even for an empty list |
  | `n_len` | `size_t` | count | Number of elements of `n`, not bytes | must match the list |
  | `b` | `double *` | see meaning | the output list for the totals. The caller owns the memory | must not be NULL, even for an empty list |
  | `b_len` | `size_t` | count | Number of elements of `b`, not bytes | must match the list |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The moles of atoms of each element, written into `b`. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `b` is empty, `n` has a bad number or the wrong size for `formula`, or a formula number is not finite. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  const double formula[2] = {1.0, 1.0};
  double b[1] = {0.0};
  int32_t code = rm_combustion_element_totals(formula, 2, nmol, 2, b, 1, &detail);
  printf("code=%d b = %.15g\n", (int)code, b[0]);
  ```

  ```text
  code=0 b = 3
  ```

- **Method:** It multiplies the formula matrix by the moles.

### `stoichiometric_ratio`

- **In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

- **Call:** The C declaration from the header. The function `rm_combustion_stoichiometric_ratio_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_stoichiometric_ratio(const double *valence, size_t valence_len, const double *fuel, size_t fuel_len, const double *oxidizer, size_t oxidizer_len, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `valence` | `const double *` | see meaning | the signed charge number of each element. The caller owns the memory | must not be NULL, even for an empty list |
  | `valence_len` | `size_t` | count | Number of elements of `valence`, not bytes | must match the list |
  | `fuel` | `const double *` | see meaning | the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass). The caller owns the memory | must not be NULL, even for an empty list |
  | `fuel_len` | `size_t` | count | Number of elements of `fuel`, not bytes | must match the list |
  | `oxidizer` | `const double *` | see meaning | the atoms of each element in one unit of fuel and of oxidizer, on the same basis (moles or mass). The caller owns the memory | must not be NULL, even for an empty list |
  | `oxidizer_len` | `size_t` | count | Number of elements of `oxidizer`, not bytes | must match the list |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The units of oxidizer for each unit of fuel. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when the lists differ in length, a number is not finite, or the fuel and oxidizer sums have the wrong sign. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_stoichiometric_ratio(valence, 3, fuelatoms, 3, oxatoms, 3, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=2
  ```

- **Method:** It divides the valence sum of the fuel by the valence sum of the oxidizer.

### `equivalence_ratio`

- **In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

- **Call:** The C declaration from the header. The function `rm_combustion_equivalence_ratio_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_equivalence_ratio(const double *valence, size_t valence_len, const double *fuel, size_t fuel_len, const double *oxidizer, size_t oxidizer_len, double ratio, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `valence` | `const double *` | see meaning | `fuel` and `oxidizer` as for `stoichiometric_ratio`. The caller owns the memory | must not be NULL, even for an empty list |
  | `valence_len` | `size_t` | count | Number of elements of `valence`, not bytes | must match the list |
  | `fuel` | `const double *` | see meaning | `fuel` and `oxidizer` as for `stoichiometric_ratio`. The caller owns the memory | must not be NULL, even for an empty list |
  | `fuel_len` | `size_t` | count | Number of elements of `fuel`, not bytes | must match the list |
  | `oxidizer` | `const double *` | see meaning | `fuel` and `oxidizer` as for `stoichiometric_ratio`. The caller owns the memory | must not be NULL, even for an empty list |
  | `oxidizer_len` | `size_t` | count | Number of elements of `oxidizer`, not bytes | must match the list |
  | `ratio` | `double` | none | the units of oxidizer for each unit of fuel in your mixture, above 0 | above 0 |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The equivalence ratio, with no unit. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when the lists differ in length, a number is not finite, the fuel and oxidizer sums have the wrong sign, or `ratio` is not above 0. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_equivalence_ratio(valence, 3, fuelatoms, 3, oxatoms, 3, 0.25, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=8
  ```

- **Method:** It divides the stoichiometric ratio by your ratio.

### `reaction_h_r`

- **In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

- **Call:** The C declaration from the header. The function `rm_combustion_reaction_h_r_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_reaction_h_r(const RmCombustionThermo *thermo, size_t thermo_len, const double *nu, size_t nu_len, double t, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | the species. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `nu` | `const double *` | see meaning | the coefficient of each species (negative for reactants, positive for products). The caller owns the memory | must not be NULL, even for an empty list |
  | `nu_len` | `size_t` | count | Number of elements of `nu`, not bytes | must match the list |
  | `t` | `double` | K | the temperature in K, inside the range of every species | inside the range of every species |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The reaction enthalpy divided by R, in K. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_reaction_h_r(thermo, 2, nu, 2, 1000.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=-10000
  ```

- **Method:** It adds the enthalpy of each species, weighted by its coefficient.

### `reaction_ln_kp`

- **In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

- **Call:** The C declaration from the header. The function `rm_combustion_reaction_ln_kp_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_reaction_ln_kp(const RmCombustionThermo *thermo, size_t thermo_len, const double *nu, size_t nu_len, double t, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | the species. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `nu` | `const double *` | see meaning | the coefficient of each species (negative for reactants). The caller owns the memory | must not be NULL, even for an empty list |
  | `nu_len` | `size_t` | count | Number of elements of `nu`, not bytes | must match the list |
  | `t` | `double` | K | the temperature in K, inside the range of every species | inside the range of every species |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The natural logarithm of the equilibrium constant, with no unit. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `nu` has the wrong length or a bad number, or `t` is not valid or outside a species range. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_reaction_ln_kp(thermo, 2, nu, 2, 1000.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=10
  ```

- **Method:** It adds the free energy of each species, weighted by its coefficient, and changes the sign.

### `mixture_u_r`

- **In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

- **Call:** The C declaration from the header. The function `rm_combustion_mixture_u_r_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_mixture_u_r(const RmCombustionThermo *thermo, size_t thermo_len, const double *n, size_t n_len, double t, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | the species. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `n` | `const double *` | mol | the moles (0 or more, total above 0). The caller owns the memory | must not be NULL, even for an empty list |
  | `n_len` | `size_t` | count | Number of elements of `n`, not bytes | must match the list |
  | `t` | `double` | K | the temperature in K, inside the range of each species | inside the range of each species |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The internal energy divided by R, in mole kelvin. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `n` or `t` is not valid, or `t` is outside a species range. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_mixture_u_r(thermo, 2, nmol, 2, 300.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=-17750
  ```

- **Method:** It takes the enthalpy and subtracts the moles times the temperature.

### `flame_temperature_hp`

- **In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

- **Call:** The C declaration from the header. The function `rm_combustion_flame_temperature_hp_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_flame_temperature_hp(const RmCombustionThermo *thermo, size_t thermo_len, const double *reactants, size_t reactants_len, double t_reactants, const double *products, size_t products_len, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | the species. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `reactants` | `const double *` | mol | the moles of each species (0 or more, totals above 0). The caller owns the memory | must not be NULL, even for an empty list |
  | `reactants_len` | `size_t` | count | Number of elements of `reactants`, not bytes | must match the list |
  | `t_reactants` | `double` | K | the start temperature in K, inside the common range | inside the common range |
  | `products` | `const double *` | mol | the moles of each species (0 or more, totals above 0). The caller owns the memory | must not be NULL, even for an empty list |
  | `products_len` | `size_t` | count | Number of elements of `products`, not bytes | must match the list |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The flame temperature in K. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when an input is not valid, the species ranges do not overlap, the heat target is not reached in the range, or the search does not finish. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_flame_temperature_hp(thermo, 2, fuel, 2, 300.0, burnt, 2, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=3157.14285714286
  ```

- **Method:** It finds the temperature at which the products hold the heat energy of the reactants.

### `flame_temperature_uv`

- **In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

- **Call:** The C declaration from the header. The function `rm_combustion_flame_temperature_uv_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_flame_temperature_uv(const RmCombustionThermo *thermo, size_t thermo_len, const double *reactants, size_t reactants_len, double t_reactants, const double *products, size_t products_len, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | the species. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `reactants` | `const double *` | mol | the moles. The caller owns the memory | must not be NULL, even for an empty list |
  | `reactants_len` | `size_t` | count | Number of elements of `reactants`, not bytes | must match the list |
  | `t_reactants` | `double` | K | the start temperature in K, inside the common range | inside the common range |
  | `products` | `const double *` | mol | the moles. The caller owns the memory | must not be NULL, even for an empty list |
  | `products_len` | `size_t` | count | Number of elements of `products`, not bytes | must match the list |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The flame temperature in K. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when an input is not valid, the species ranges do not overlap, the energy target is not reached in the range, or the search does not finish. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_flame_temperature_uv(thermo, 2, fuel, 2, 300.0, burnt, 2, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=4300
  ```

- **Method:** It finds the temperature at which the products hold the internal energy of the reactants.

### `explosion_pressure_ratio`

- **In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

- **Call:** The C declaration from the header. The function `rm_combustion_explosion_pressure_ratio_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_explosion_pressure_ratio(const double *reactants, size_t reactants_len, double t_reactants, const double *products, size_t products_len, double t_products, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `reactants` | `const double *` | mol | the moles (equal lengths, totals above 0). The caller owns the memory | must not be NULL, even for an empty list |
  | `reactants_len` | `size_t` | count | Number of elements of `reactants`, not bytes | must match the list |
  | `t_reactants` | `double` | K | the temperatures in K, above 0 | above 0 |
  | `products` | `const double *` | mol | the moles (equal lengths, totals above 0). The caller owns the memory | must not be NULL, even for an empty list |
  | `products_len` | `size_t` | count | Number of elements of `products`, not bytes | must match the list |
  | `t_products` | `double` | K | the temperatures in K, above 0 | above 0 |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The final pressure divided by the start pressure, with no unit. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when a list or a temperature is not valid, or the lists differ in length. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_explosion_pressure_ratio(nmol, 2, 300.0, nprod, 2, 1200.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=5.33333333333333
  ```

- **Method:** It uses the ideal gas law for the total moles and the temperatures.

### `flame_temperature_hp_loss`

- **In plain words:** Tells you how hot a flame gets at constant pressure when some heat leaves the flame.

- **Call:** The C declaration from the header. The function `rm_combustion_flame_temperature_hp_loss_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_flame_temperature_hp_loss(const RmCombustionThermo *thermo, size_t thermo_len, const double *reactants, size_t reactants_len, double t_reactants, const double *products, size_t products_len, double heat_loss_r, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | A list that the caller owns. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `reactants` | `const double *` | mol | A list that the caller owns. The caller owns the memory | must not be NULL, even for an empty list |
  | `reactants_len` | `size_t` | count | Number of elements of `reactants`, not bytes | must match the list |
  | `t_reactants` | `double` | K | See the plain words above | finite number |
  | `products` | `const double *` | mol | A list that the caller owns. The caller owns the memory | must not be NULL, even for an empty list |
  | `products_len` | `size_t` | count | Number of elements of `products`, not bytes | must match the list |
  | `heat_loss_r` | `double` | mol K | As `flame_temperature_hp`, plus `heat_loss_r`, the heat removed divided by R in mole kelvin | finite number |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The flame temperature in K. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_flame_temperature_hp_loss(thermo, 2, fuel, 2, 300.0, burnt, 2, 1000.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=2871.42857142857
  ```

- **Method:** It finds the temperature at which the products hold the heat of the reactants minus the loss.

### `preheat_temperature_hp`

- **In plain words:** Tells you how warm you must heat the reactants to reach a flame temperature that you want.

- **Call:** The C declaration from the header. The function `rm_combustion_preheat_temperature_hp_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_preheat_temperature_hp(const RmCombustionThermo *thermo, size_t thermo_len, const double *reactants, size_t reactants_len, const double *products, size_t products_len, double t_flame, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | the species. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `reactants` | `const double *` | mol | the moles. The caller owns the memory | must not be NULL, even for an empty list |
  | `reactants_len` | `size_t` | count | Number of elements of `reactants`, not bytes | must match the list |
  | `products` | `const double *` | mol | the moles. The caller owns the memory | must not be NULL, even for an empty list |
  | `products_len` | `size_t` | count | Number of elements of `products`, not bytes | must match the list |
  | `t_flame` | `double` | K | the wanted flame temperature in K, inside every species range | inside every species range |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The start temperature of the reactants in K. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when an input is not valid, the species ranges do not overlap, the target is not reached, or the search does not finish in 200 steps. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_preheat_temperature_hp(thermo, 2, fuel, 2, burnt, 2, 3500.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=642.857142857143
  ```

- **Method:** It computes the heat of the products and searches for the reactant temperature with that heat.

### `cj_detonation`

- **In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

- **Call:** The C declaration from the header. The function `rm_combustion_cj_detonation_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_cj_detonation(double gamma, double q_rt, RmCombustionDetonation *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` | none | above 1, no unit | finite number |
  | `q_rt` | `double` | none | the heat released divided by R times the start temperature, 0 or more, no unit | finite number |
  | `out` | `RmCombustionDetonation *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** Four numbers: the Mach number of the wave, and the ratios of pressure, density and temperature behind the wave. The `out` struct `RmCombustionDetonation` has these fields: `mach`, `p_ratio`, `rho_ratio`, `t_ratio`. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `gamma` or `q_rt` is not valid, or the result is not finite. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  RmCombustionDetonation out;
  int32_t code = rm_combustion_cj_detonation(1.4, 10.0, &out, &detail);
  printf("code=%d mach=%.15g p_ratio=%.15g rho_ratio=%.15g t_ratio=%.15g\n", (int)code, out.mach, out.p_ratio, out.rho_ratio, out.t_ratio);
  ```

  ```text
  code=0 mach=3.95605732278171 p_ratio=9.54606056566195 rho_ratio=1.63946053280142 t_ratio=5.82268397114151
  ```

- **Method:** It uses the closed-form Chapman-Jouguet relations for a gas with one constant gamma.

### `equilibrium_work_len`

- **In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

- **Call:** The C declaration from the header. The function `rm_combustion_equilibrium_work_len_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_equilibrium_work_len(size_t elements, size_t species, size_t *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `elements` | `size_t` | count | the number of elements | finite number |
  | `species` | `size_t` | count | the number of species | finite number |
  | `out` | `size_t *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The length that the `work` list must have. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when it does not fail. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  size_t out;
  int32_t code = rm_combustion_equilibrium_work_len(1, 2, &out, &detail);
  printf("code=%d out=%zu\n", (int)code, out);
  ```

  ```text
  code=0 out=10
  ```

- **Method:** It computes the size of the matrix and the vectors that the solver uses.

### `equilibrium_tp`

- **In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

- **Call:** The C declaration from the header. The function `rm_combustion_equilibrium_tp_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_equilibrium_tp(RmCombustionSystem system, double t, double p_ratio, RmCombustionOptions options, double *n, size_t n_len, double *work, size_t work_len, RmCombustionEquilibrium *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `system` | `RmCombustionSystem` | see meaning | the species and the atom totals | finite number |
  | `t` | `double` | K | the temperature in K, inside every species range | inside every species range |
  | `p_ratio` | `double` | none | the pressure divided by the data pressure, above 0 | above 0 |
  | `options` | `RmCombustionOptions` | see meaning | the iteration settings | finite number |
  | `n` | `double *` | mol | the list that receives the moles of each species. The caller owns the memory | must not be NULL, even for an empty list |
  | `n_len` | `size_t` | count | Number of elements of `n`, not bytes | must match the list |
  | `work` | `double *` | see meaning | the work list. The caller owns the memory | must not be NULL, even for an empty list |
  | `work_len` | `size_t` | count | Number of elements of `work`, not bytes | must match the list |
  | `out` | `RmCombustionEquilibrium *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The temperature, the total moles and the number of iterations. The moles of each species are in `n`. The `out` struct `RmCombustionEquilibrium` has these fields: `t`, `n_total`, `iterations`. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when an input or a list size is not valid, the temperature ranges do not overlap, the iteration does not settle in the limit, or the matrix cannot be solved. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double n[2] = {0.0, 0.0};
  double work[10] = {0.0};
  RmCombustionEquilibrium out;
  int32_t code = rm_combustion_equilibrium_tp(sys, 1500.0, 1.0, opts, n, 2, work, 10, &out, &detail);
  printf("code=%d t=%.15g n_total=%.15g iterations=%.15g\n", (int)code, out.t, out.n_total, (double)out.iterations);
  printf("n = %.15g, %.15g\n", n[0], n[1]);
  ```

  ```text
  code=0 t=1500 n_total=1 iterations=11
  n = 0.00127101626308136, 0.998728983736919
  ```

- **Method:** It minimizes the free energy of the gas with Newton steps, and keeps the atom totals fixed.

### `equilibrium_hp`

- **In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

- **Call:** The C declaration from the header. The function `rm_combustion_equilibrium_hp_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_equilibrium_hp(RmCombustionSystem system, double h_r, double p_ratio, RmCombustionOptions options, double *n, size_t n_len, double *work, size_t work_len, RmCombustionEquilibrium *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `system` | `RmCombustionSystem` | see meaning |  | finite number |
  | `h_r` | `double` | mol K | the enthalpy divided by R in mole kelvin | finite number |
  | `p_ratio` | `double` | none | the pressure ratio, above 0 | above 0 |
  | `options` | `RmCombustionOptions` | see meaning |  | finite number |
  | `n` | `double *` | mol | as for `equilibrium_tp`. The caller owns the memory | must not be NULL, even for an empty list |
  | `n_len` | `size_t` | count | Number of elements of `n`, not bytes | must match the list |
  | `work` | `double *` | see meaning | as for `equilibrium_tp`. The caller owns the memory | must not be NULL, even for an empty list |
  | `work_len` | `size_t` | count | Number of elements of `work`, not bytes | must match the list |
  | `out` | `RmCombustionEquilibrium *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The temperature, the total moles and the iterations. The moles are in `n`. The `out` struct `RmCombustionEquilibrium` has these fields: `t`, `n_total`, `iterations`. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when an input is not valid, `h_r` is outside the range of the data, or the inner solve fails. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double n[2] = {0.0, 0.0};
  double work[10] = {0.0};
  RmCombustionEquilibrium out;
  int32_t code = rm_combustion_equilibrium_hp(sys, 0.0, 1.0, opts, n, 2, work, 10, &out, &detail);
  printf("code=%d t=%.15g n_total=%.15g iterations=%.15g\n", (int)code, out.t, out.n_total, (double)out.iterations);
  printf("n = %.15g, %.15g\n", n[0], n[1]);
  ```

  ```text
  code=0 t=2780.85611097239 n_total=1 iterations=49
  n = 0.0267003611596642, 0.973299638840336
  ```

- **Method:** It searches the temperature at which the equilibrium mixture holds the given enthalpy.

### `equilibrium_sp`

- **In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

- **Call:** The C declaration from the header. The function `rm_combustion_equilibrium_sp_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_equilibrium_sp(RmCombustionSystem system, double s_r, double p_ratio, RmCombustionOptions options, double *n, size_t n_len, double *work, size_t work_len, RmCombustionEquilibrium *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `system` | `RmCombustionSystem` | see meaning |  | finite number |
  | `s_r` | `double` | mol | the entropy divided by R | finite number |
  | `p_ratio` | `double` | none | the pressure ratio, above 0 | above 0 |
  | `options` | `RmCombustionOptions` | see meaning |  | finite number |
  | `n` | `double *` | mol | as for `equilibrium_tp`. The caller owns the memory | must not be NULL, even for an empty list |
  | `n_len` | `size_t` | count | Number of elements of `n`, not bytes | must match the list |
  | `work` | `double *` | see meaning | as for `equilibrium_tp`. The caller owns the memory | must not be NULL, even for an empty list |
  | `work_len` | `size_t` | count | Number of elements of `work`, not bytes | must match the list |
  | `out` | `RmCombustionEquilibrium *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The temperature, the total moles and the iterations. The moles are in `n`. The `out` struct `RmCombustionEquilibrium` has these fields: `t`, `n_total`, `iterations`. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when an input is not valid, `s_r` is outside the range of the data, or the inner solve fails. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double n[2] = {0.0, 0.0};
  double work[10] = {0.0};
  RmCombustionEquilibrium out;
  int32_t code = rm_combustion_equilibrium_sp(sys, 26.0, 1.0, opts, n, 2, work, 10, &out, &detail);
  printf("code=%d t=%.15g n_total=%.15g iterations=%.15g\n", (int)code, out.t, out.n_total, (double)out.iterations);
  printf("n = %.15g, %.15g\n", n[0], n[1]);
  ```

  ```text
  code=0 t=1263.85889516631 n_total=1 iterations=63
  n = 0.000366086163144847, 0.999633913836856
  ```

- **Method:** It searches the temperature at which the equilibrium mixture has the given entropy.

### `solve_dense`

- **In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

- **Call:** The C declaration from the header. The function `rm_combustion_solve_dense_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_solve_dense(size_t n, double *a, size_t a_len, double *b, size_t b_len, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `size_t` | count | Number of equations | at least 1 |
  | `a` | `double *` | see meaning | the `n` by `n` numbers, row by row. The caller owns the memory | must not be NULL, even for an empty list |
  | `a_len` | `size_t` | count | Number of elements of `a`, not bytes | must match the list |
  | `b` | `double *` | see meaning | the `n` right-hand numbers. The caller owns the memory | must not be NULL, even for an empty list |
  | `b_len` | `size_t` | count | Number of elements of `b`, not bytes | must match the list |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** Nothing. The answer replaces `b`. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when a size is wrong, a number is not finite, or the matrix is singular (has no single answer). A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double a[4] = {2.0, 0.0, 0.0, 4.0};
  double b[2] = {6.0, 8.0};
  int32_t code = rm_combustion_solve_dense(2, a, 4, b, 2, &detail);
  printf("code=%d b = %.15g, %.15g\n", (int)code, b[0], b[1]);
  ```

  ```text
  code=0 b = 3, 2
  ```

- **Method:** Gaussian elimination with partial pivoting.

### `characteristic_velocity`

- **In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

- **Call:** The C declaration from the header. The function `rm_combustion_characteristic_velocity_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_characteristic_velocity(double gamma, double r_specific, double t_c, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` | none | above 1 | finite number |
  | `r_specific` | `double` | J/(kg K) | the gas constant for one kilogram, in J/(kg K), above 0 | above 0 |
  | `t_c` | `double` | K | the chamber temperature in K, above 0 | above 0 |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The characteristic velocity in m/s. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when an input is not finite or not in its range. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_characteristic_velocity(1.4, 287.0, 3000.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=1355.13104901334
  ```

- **Method:** It uses the closed-form relation for a gas with constant gamma.

### `thrust_coefficient`

- **In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

- **Call:** The C declaration from the header. The function `rm_combustion_thrust_coefficient_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_thrust_coefficient(double gamma, double pe_pc, double pa_pc, double area_ratio, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` | none | above 1 | finite number |
  | `pe_pc` | `double` | none | the exit pressure divided by the chamber pressure, above 0 and at most 1 | above 0 |
  | `pa_pc` | `double` | none | See the plain words above | finite number |
  | `area_ratio` | `double` | none | the exit area divided by the throat area, at least 1 | at least 1 |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The thrust coefficient, with no unit. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when an input is not finite or not in its range. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_thrust_coefficient(1.4, 0.02, 0.0, 10.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=1.68617173534865
  ```

- **Method:** It uses the closed-form relation, with a term for the outside pressure.

### `exhaust_velocity`

- **In plain words:** Tells you how fast the gas leaves the nozzle.

- **Call:** The C declaration from the header. The function `rm_combustion_exhaust_velocity_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_exhaust_velocity(double gamma, double r_specific, double t_c, double pe_pc, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` | none | above 1 | finite number |
  | `r_specific` | `double` | J/(kg K) | in J/(kg K), above 0 | above 0 |
  | `t_c` | `double` | K | in K, above 0 | above 0 |
  | `pe_pc` | `double` | none | the exit pressure divided by the chamber pressure, above 0 and at most 1 | above 0 |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The exit speed in m/s. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when an input is not finite or not in its range. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_exhaust_velocity(1.4, 287.0, 3000.0, 0.02, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=2013.957462737
  ```

- **Method:** It uses the closed-form relation for an ideal, smooth expansion.

### `area_ratio_from_mach`

- **In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

- **Call:** The C declaration from the header. The function `rm_combustion_area_ratio_from_mach_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_area_ratio_from_mach(double gamma, double mach, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` | none | above 1 | finite number |
  | `mach` | `double` | none | above 0 | above 0 |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The local area divided by the throat area. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `gamma` or `mach` is not finite or not in its range. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_area_ratio_from_mach(1.4, 2.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=1.6875
  ```

- **Method:** It uses the closed-form area-Mach relation.

### `pressure_ratio_from_mach`

- **In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

- **Call:** The C declaration from the header. The function `rm_combustion_pressure_ratio_from_mach_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_pressure_ratio_from_mach(double gamma, double mach, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` | none | above 1 | finite number |
  | `mach` | `double` | none | above 0 | above 0 |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The local pressure divided by the chamber pressure. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `gamma` or `mach` is not finite or not in its range. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_pressure_ratio_from_mach(1.4, 2.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=0.127804525462951
  ```

- **Method:** It uses the closed-form smooth-flow pressure relation.

### `mach_from_area_ratio`

- **In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

- **Call:** The C declaration from the header. The function `rm_combustion_mach_from_area_ratio_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_mach_from_area_ratio(double gamma, double area_ratio, int32_t supersonic, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` | none | above 1 | finite number |
  | `area_ratio` | `double` | none | at least 1 | at least 1 |
  | `supersonic` | `int32_t` | see meaning | true for the faster answer and false for the slower one | finite number |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The Mach number. At area ratio 1 it is 1. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when an input is not valid, the search has no answer in its range, or the search does not finish. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_mach_from_area_ratio(1.4, 2.0, 1, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=2.19719812165219
  ```

- **Method:** It solves the area-Mach relation for the branch that you choose.

### `normal_shock`

- **In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

- **Call:** The C declaration from the header. The function `rm_combustion_normal_shock_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_normal_shock(double gamma, double mach, RmCombustionShock *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` | none | above 1 | finite number |
  | `mach` | `double` | none | the Mach number in front of the shock, at least 1 | at least 1 |
  | `out` | `RmCombustionShock *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** Five numbers: the Mach number behind the shock, and the ratios of pressure, density, temperature and total pressure. The `out` struct `RmCombustionShock` has these fields: `mach`, `p_ratio`, `rho_ratio`, `t_ratio`, `p0_ratio`. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `gamma` or `mach` is not finite or not in its range. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  RmCombustionShock out;
  int32_t code = rm_combustion_normal_shock(1.4, 2.0, &out, &detail);
  printf("code=%d mach=%.15g p_ratio=%.15g rho_ratio=%.15g t_ratio=%.15g p0_ratio=%.15g\n", (int)code, out.mach, out.p_ratio, out.rho_ratio, out.t_ratio, out.p0_ratio);
  ```

  ```text
  code=0 mach=0.577350269189626 p_ratio=4.5 rho_ratio=2.66666666666667 t_ratio=1.6875 p0_ratio=0.720873861484745
  ```

- **Method:** It uses the closed-form shock relations.

### `mach_from_shock_pressure_ratio`

- **In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

- **Call:** The C declaration from the header. The function `rm_combustion_mach_from_shock_pressure_ratio_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_mach_from_shock_pressure_ratio(double gamma, double p2_p1, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `gamma` | `double` | none | above 1 | finite number |
  | `p2_p1` | `double` | none | the pressure behind the shock divided by the pressure in front, at least 1 | at least 1 |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The Mach number in front of the shock. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `gamma` or `p2_p1` is not finite or not in its range. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_mach_from_shock_pressure_ratio(1.4, 4.5, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=2
  ```

- **Method:** It inverts the closed-form shock relation.

### `frozen_gamma`

- **In plain words:** Tells you the gamma of a mixture at one temperature when its make-up stays fixed.

- **Call:** The C declaration from the header. The function `rm_combustion_frozen_gamma_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_frozen_gamma(const RmCombustionThermo *thermo, size_t thermo_len, const double *n, size_t n_len, double t, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | the species. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `n` | `const double *` | mol | the moles (0 or more, total above 0). The caller owns the memory | must not be NULL, even for an empty list |
  | `n_len` | `size_t` | count | Number of elements of `n`, not bytes | must match the list |
  | `t` | `double` | K | the temperature in K, inside every species range | inside every species range |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** Gamma, with no unit. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `n` or `t` is not valid, or `t` is outside a species range. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_frozen_gamma(thermo, 2, nmol, 2, 300.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=1.4
  ```

- **Method:** It divides the heat capacity by the heat capacity minus the total moles.

### `frozen_sound_speed`

- **In plain words:** Tells you how fast sound moves in a mixture whose make-up stays fixed.

- **Call:** The C declaration from the header. The function `rm_combustion_frozen_sound_speed_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_frozen_sound_speed(const RmCombustionThermo *thermo, size_t thermo_len, const double *n, size_t n_len, const double *molar_mass, size_t molar_mass_len, double t, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | the species. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `n` | `const double *` | mol | the moles. The caller owns the memory | must not be NULL, even for an empty list |
  | `n_len` | `size_t` | count | Number of elements of `n`, not bytes | must match the list |
  | `molar_mass` | `const double *` | kg/mol | the mass of one mole of each species in kg/mol, above 0. The caller owns the memory | must not be NULL, even for an empty list |
  | `molar_mass_len` | `size_t` | count | Number of elements of `molar_mass`, not bytes | must match the list |
  | `t` | `double` | K | the temperature in K | finite number |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The speed of sound in m/s. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `n`, `molar_mass` or `t` is not valid, or `t` is outside a species range. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_frozen_sound_speed(thermo, 2, nmol, 2, molar, 2, 300.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=345.033313590433
  ```

- **Method:** It uses gamma, the gas constant, the temperature and the mean molar mass.

### `rocket_frozen`

- **In plain words:** Tells you the performance of a rocket nozzle when the gas keeps its make-up while it expands. You get temperatures, speeds and the nozzle shape.

- **Call:** The C declaration from the header. The function `rm_combustion_rocket_frozen_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_rocket_frozen(const RmCombustionThermo *thermo, size_t thermo_len, const double *n, size_t n_len, const double *molar_mass, size_t molar_mass_len, double t_c, double pc_pe, RmCombustionRocket *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | the species. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `n` | `const double *` | mol | the moles in the chamber. The caller owns the memory | must not be NULL, even for an empty list |
  | `n_len` | `size_t` | count | Number of elements of `n`, not bytes | must match the list |
  | `molar_mass` | `const double *` | kg/mol | in kg/mol. The caller owns the memory | must not be NULL, even for an empty list |
  | `molar_mass_len` | `size_t` | count | Number of elements of `molar_mass`, not bytes | must match the list |
  | `t_c` | `double` | K | the chamber temperature in K | finite number |
  | `pc_pe` | `double` | none | the chamber pressure divided by the exit pressure, above 1 | finite number |
  | `out` | `RmCombustionRocket *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** A rocket result with the temperatures (K), the throat pressure ratio, the exit velocity (m/s), the area ratio, the characteristic velocity (m/s), the thrust coefficient and the vacuum specific impulse as a velocity (m/s). The `out` struct `RmCombustionRocket` has these fields: `t_chamber`, `t_throat`, `pt_pc`, `t_exit`, `velocity_exit`, `area_ratio`, `cstar`, `cf`, `isp_vacuum`. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when an input is not valid, a temperature is outside a species range, or an inner search fails. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  RmCombustionRocket out;
  int32_t code = rm_combustion_rocket_frozen(thermo, 2, nmol, 2, molar, 2, 3000.0, 50.0, &out, &detail);
  printf("code=%d t_chamber=%.15g t_throat=%.15g pt_pc=%.15g t_exit=%.15g velocity_exit=%.15g area_ratio=%.15g cstar=%.15g cf=%.15g isp_vacuum=%.15g\n", (int)code, out.t_chamber, out.t_throat, out.pt_pc, out.t_exit, out.velocity_exit, out.area_ratio, out.cstar, out.cf, out.isp_vacuum);
  ```

  ```text
  code=0 t_chamber=3000 t_throat=2499.9999856889 pt_pc=0.528281777132766 t_exit=981.072841356875 velocity_exit=2001.45453408141 area_ratio=5.15847779033401 cstar=1346.71820656842 cf=1.48617173534865 isp_vacuum=2140.39485324985
  ```

- **Method:** It follows a smooth expansion with the heat capacity that changes with temperature, and finds the throat where the mass flow peaks.

### `rocket_shifting`

- **In plain words:** Tells you the performance of a rocket nozzle when the gas keeps changing its make-up to stay in equilibrium. It is more exact for hot engines than the frozen case.

- **Call:** The C declaration from the header. The function `rm_combustion_rocket_shifting_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_rocket_shifting(RmCombustionSystem system, const double *molar_mass, size_t molar_mass_len, double h_r, double pc_ratio, double pc_pe, RmCombustionOptions options, double *n, size_t n_len, double *work, size_t work_len, RmCombustionRocket *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `system` | `RmCombustionSystem` | see meaning |  | finite number |
  | `molar_mass` | `const double *` | kg/mol | in kg/mol. The caller owns the memory | must not be NULL, even for an empty list |
  | `molar_mass_len` | `size_t` | count | Number of elements of `molar_mass`, not bytes | must match the list |
  | `h_r` | `double` | mol K | the reactant enthalpy divided by R in mole kelvin | finite number |
  | `pc_ratio` | `double` | none | the chamber pressure divided by the data pressure | finite number |
  | `pc_pe` | `double` | none | the chamber pressure divided by the exit pressure, above 1 | finite number |
  | `options` | `RmCombustionOptions` | see meaning |  | finite number |
  | `n` | `double *` | mol | as for `equilibrium_tp`. The caller owns the memory | must not be NULL, even for an empty list |
  | `n_len` | `size_t` | count | Number of elements of `n`, not bytes | must match the list |
  | `work` | `double *` | see meaning | as for `equilibrium_tp`. The caller owns the memory | must not be NULL, even for an empty list |
  | `work_len` | `size_t` | count | Number of elements of `work`, not bytes | must match the list |
  | `out` | `RmCombustionRocket *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** A rocket result, as for `rocket_frozen`. The exit moles are in `n`. The `out` struct `RmCombustionRocket` has these fields: `t_chamber`, `t_throat`, `pt_pc`, `t_exit`, `velocity_exit`, `area_ratio`, `cstar`, `cf`, `isp_vacuum`. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when an input is not valid, an equilibrium solve fails, or the throat search fails. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double n[2] = {0.0, 0.0};
  double work[40] = {0.0};
  RmCombustionRocket out;
  int32_t code = rm_combustion_rocket_shifting(sys, molar, 2, 0.0, 100.0, 50.0, opts, n, 2, work, 40, &out, &detail);
  printf("code=%d t_chamber=%.15g t_throat=%.15g pt_pc=%.15g t_exit=%.15g velocity_exit=%.15g area_ratio=%.15g cstar=%.15g cf=%.15g isp_vacuum=%.15g\n", (int)code, out.t_chamber, out.t_throat, out.pt_pc, out.t_exit, out.velocity_exit, out.area_ratio, out.cstar, out.cf, out.isp_vacuum);
  ```

  ```text
  code=0 t_chamber=2780.85611097239 t_throat=2357.45770734249 pt_pc=0.534311818930981 t_exit=941.879316183456 velocity_exit=1929.29524162236 area_ratio=5.22638076136829 cstar=1296.73788227371 cf=1.48780664773941 isp_vacuum=2064.84016003141
  ```

- **Method:** It solves the chamber equilibrium and then solves equilibrium at the same entropy at each point of the expansion.

### `reaction_s_r`

- **In plain words:** Tells you how much the disorder of the energy changes in a reaction.

- **Call:** The C declaration from the header. The function `rm_combustion_reaction_s_r_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_reaction_s_r(const RmCombustionThermo *thermo, size_t thermo_len, const double *nu, size_t nu_len, double t, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | the species. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `nu` | `const double *` | see meaning | the signed coefficients. The caller owns the memory | must not be NULL, even for an empty list |
  | `nu_len` | `size_t` | count | Number of elements of `nu`, not bytes | must match the list |
  | `t` | `double` | K | the temperature in K | finite number |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The reaction entropy divided by R. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `nu` or `t` is not valid, or `t` is outside a species range. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_reaction_s_r(thermo, 2, nu, 2, 1000.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=0
  ```

- **Method:** It adds the entropy of each species, weighted by its coefficient.

### `reaction_cp_r`

- **In plain words:** Tells you how the heat of a reaction changes when the temperature rises.

- **Call:** The C declaration from the header. The function `rm_combustion_reaction_cp_r_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_reaction_cp_r(const RmCombustionThermo *thermo, size_t thermo_len, const double *nu, size_t nu_len, double t, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | the species. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `nu` | `const double *` | see meaning | the signed coefficients. The caller owns the memory | must not be NULL, even for an empty list |
  | `nu_len` | `size_t` | count | Number of elements of `nu`, not bytes | must match the list |
  | `t` | `double` | K | the temperature in K | finite number |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The reaction heat capacity divided by R. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `nu` or `t` is not valid, or `t` is outside a species range. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_reaction_cp_r(thermo, 2, nu, 2, 1000.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=0
  ```

- **Method:** It adds the heat capacity of each species, weighted by its coefficient.

### `reaction_ln_kc`

- **In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

- **Call:** The C declaration from the header. The function `rm_combustion_reaction_ln_kc_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_reaction_ln_kc(const RmCombustionThermo *thermo, size_t thermo_len, const double *nu, size_t nu_len, double t, double p_ref, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `thermo` | `const RmCombustionThermo *` | see meaning | the species. The caller owns the memory | must not be NULL, even for an empty list |
  | `thermo_len` | `size_t` | count | Number of elements of `thermo`, not bytes | must match the list |
  | `nu` | `const double *` | see meaning | the signed coefficients. The caller owns the memory | must not be NULL, even for an empty list |
  | `nu_len` | `size_t` | count | Number of elements of `nu`, not bytes | must match the list |
  | `t` | `double` | K | the temperature in K | finite number |
  | `p_ref` | `double` | none | the reference pressure in Pa, above 0 | above 0 |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The natural logarithm of the concentration equilibrium constant. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when `nu`, `p_ref` or `t` is not valid, or `t` is outside a species range. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_reaction_ln_kc(thermo, 2, nu, 2, 1000.0, 1.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=10
  ```

- **Method:** It takes the logarithm of the pressure constant and adds a term for the change in moles.

### `arrhenius_rate`

- **In plain words:** Tells you how fast a reaction goes at a given temperature.

- **Call:** The C declaration from the header. The function `rm_combustion_arrhenius_rate_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_arrhenius_rate(double a, double b, double ea_r, double t, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` | see meaning | the rate factor, above 0 | above 0 |
  | `b` | `double` | see meaning | the temperature exponent | finite number |
  | `ea_r` | `double` | K | the activation energy divided by R in K | finite number |
  | `t` | `double` | K | the temperature in K, above 0 | above 0 |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The rate constant, in logarithmic form. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when an input is not valid or the result is not finite. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_arrhenius_rate(1.0e6, 0.5, 1000.0, 800.0, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=8103579.38809259
  ```

- **Method:** It uses the Arrhenius formula in logarithmic form.

### `reverse_rate_constant`

- **In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

- **Call:** The C declaration from the header. The function `rm_combustion_reverse_rate_constant_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_reverse_rate_constant(double kf, double ln_kc, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `kf` | `double` | see meaning | the forward rate constant, 0 or more | finite number |
  | `ln_kc` | `double` | see meaning | the natural logarithm of the concentration equilibrium constant | finite number |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The reverse rate constant. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when an input is not valid or the result is not finite. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_reverse_rate_constant(2.0, 0.5, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=1.21306131942527
  ```

- **Method:** It divides the forward rate constant by the equilibrium constant.

### `rate_of_progress`

- **In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

- **Call:** The C declaration from the header. The function `rm_combustion_rate_of_progress_f32` has the same arguments with `float` and the `_f32` struct types.

  ```c
  int32_t rm_combustion_rate_of_progress(double kf, double kr, const double *conc, size_t conc_len, const double *nu, size_t nu_len, double *out, RmCombustionErrorDetail *detail);
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `kf` | `double` | see meaning | the forward and reverse rate constants | finite number |
  | `kr` | `double` | see meaning | the forward and reverse rate constants | finite number |
  | `conc` | `const double *` | mol/m3 | the concentrations (0 or more). The caller owns the memory | must not be NULL, even for an empty list |
  | `conc_len` | `size_t` | count | Number of elements of `conc`, not bytes | must match the list |
  | `nu` | `const double *` | see meaning | the signed coefficients, one for each concentration. The caller owns the memory | must not be NULL, even for an empty list |
  | `nu_len` | `size_t` | count | Number of elements of `nu`, not bytes | must match the list |
  | `out` | `double *` | see Result | Receives the result. The caller owns it | must not be NULL |
  | `detail` | `RmCombustionErrorDetail *` | none | Optional error detail. Pass `NULL` to omit it. The caller owns it | may be NULL |

- **Result:** The net rate. The return value is an `int32_t` status code. Zero is success. Read `out` only after success.

- **Errors:** The call returns a non-zero code when an input is not valid, the lists differ in length, or the result is not finite. A required pointer that is null gives `RM_COMBUSTION_NULL_POINTER`. Read the kind with `rm_combustion_error_kind(code)`. Read `detail.field` and `detail.reason` to see what to correct.

- **Example:**

  ```c
  double out;
  int32_t code = rm_combustion_rate_of_progress(2.0, 1.0, nmol, 2, nu, 2, &out, &detail);
  printf("code=%d out=%.15g\n", (int)code, out);
  ```

  ```text
  code=0 out=0
  ```

- **Method:** It uses the law of mass action for the forward and the reverse step.

## Errors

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

- Correct the argument that the position names. `detail.field` gives the name, and `detail.reason` gives the cause.
- A required pointer that is null returns `RM_COMBUSTION_NULL_POINTER`. Required pointers are checked first, in argument order.

## Number types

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

The library stores no process or thread error state. Each call uses caller-owned
buffers and detail, so independent calls can run concurrently. Give concurrent
calls disjoint writable memory and ensure any shared callback context is safe for
concurrent access. Static strings from the name and version helpers are immutable;
`rm_combustion_version()` returns the core version as a nul-terminated string.

## Accuracy

The test values come from independent routes: a calculation with 40 digits in the Python library mpmath, a second check of the mathematics, and checks of properties such as round trips and atom balance. The validation report records 1,258 rows for double precision and 1,245 rows for single precision. The largest error is 1.736 times the allowed unit for double precision and 2.562 times for single precision. Both are for the Mach number inversion. The checks use toy species, not measured data of real substances. The C wrapper gives the bits of the Rust result for the chosen precision. See the [validation report](https://github.com/ricemath/ricemath-combustion/blob/main/docs/validation-report.json).

## Release notes

- Build from source: `cargo build --release -p ricemath-combustion-capi`. The library has 83 functions and a header. The crate version is 0.1.2.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-combustion/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-combustion/issues).

## Reflected shock and finite-area chamber

### reflected_shock

**In plain words:** Find the shock that returns from a closed wall. The gas starts and ends at rest at the wall.

```c
RmCombustionReflectedShock r;
rm_combustion_reflected_shock(1.4, 1.0, &r, NULL);
/* r.mach = r.p_ratio = r.rho_ratio = r.t_ratio = 1 */
```

Give dimensionless finite `gamma > 1` and incident `mach >= 1`. The result holds
reflected Mach relative to region 2 and pressure, density and temperature ratios
of region 3 to region 2. Invalid inputs name `gamma` first, then `mach`.
The single precision form uses the `_f32` suffix.

### rocket_finite_area

**In plain words:** Find the gas states and nozzle performance when the combustion chamber has a finite area.

```c
rm_combustion_rocket_finite_area(system, mass, 1, 10500, 10, 10, 2, ni, 1, nc, 1, ne, 1, work, 8, &r, &detail);
```

Give a species system, masses in kg/mol, enthalpy divided by R in mol K,
positive injector/reference pressure, injector/exit pressure above one, and
combustor/throat area at least one. Each composition buffer has one slot per species.
C and ctypes work buffers need `equilibrium_work_len(elements, species)` slots.
The result holds injector and combustor states (K, static/reference pressure, m/s, mol),
fictitious stagnation/reference pressure, and a Rocket record. The three buffers hold
the station compositions. Nozzle `t_chamber`, `pt_pc` and `cstar` use fictitious
stagnation conditions. The exit must be below throat pressure.

For a single species with constant cp/R of 3.5, a temperature range of 100 to 6000 K,
formula and element total of one, and mass 0.028 kg/mol, this call gives
`injector.t = 3000 K`, `injector.velocity = 0 m/s`, and each composition is one mole.
The reference replay tests check this example in both precisions.

Invalid masses, scalar inputs, options or buffer lengths give input errors. Species
range errors, no-solution errors and iteration-limit errors propagate.
This form uses default tolerance and 200 iterations.

### rocket_finite_area_with_options

**In plain words:** Find the finite-area chamber and nozzle result with your chosen solve limits.

```c
rm_combustion_rocket_finite_area_with_options(system, mass, 1, 10500, 10, 10, 2, options, ni, 1, nc, 1, ne, 1, work, 8, &r, &detail);
```

Give a species system, masses in kg/mol, enthalpy divided by R in mol K,
positive injector/reference pressure, injector/exit pressure above one, and
combustor/throat area at least one. Each composition buffer has one slot per species.
C and ctypes work buffers need `equilibrium_work_len(elements, species)` slots.
The result holds injector and combustor states (K, static/reference pressure, m/s, mol),
fictitious stagnation/reference pressure, and a Rocket record. The three buffers hold
the station compositions. Nozzle `t_chamber`, `pt_pc` and `cstar` use fictitious
stagnation conditions. The exit must be below throat pressure.

For a single species with constant cp/R of 3.5, a temperature range of 100 to 6000 K,
formula and element total of one, and mass 0.028 kg/mol, this call gives
`injector.t = 3000 K`, `injector.velocity = 0 m/s`, and each composition is one mole.
The reference replay tests check this example in both precisions.

Invalid masses, scalar inputs, options or buffer lengths give input errors. Species
range errors, no-solution errors and iteration-limit errors propagate.
This form takes tolerance and maximum iterations in `options`.

## Extended equilibrium

The plain calls below use the caller-owned `n`, `work`, `out` and optional error
detail buffers. Each has an `_f32` form with float values and float structs.
The full runnable example is `capi/tests/equilibrium_examples.c`; it is compiled
and its output is checked against this page. It defines `system` with one synthetic
species whose cp/R and h/(R T) are 3.5 and whose s/R is 3.5 ln(T), one atom per
species and one mole of atoms. The examples start with default options
`{sqrt(DBL_EPSILON), 200}`. `mass` is .028 kg/mol.

| Plain C call | Result |
|---|---|
| `rm_combustion_equilibrium_newton_work_len(1, 1, &len, &detail)` | 14 float values |
| `rm_combustion_equilibrium_derivatives_work_len(1, 1, &len, &detail)` | 14 float values |
| `rm_combustion_equilibrium_condensed_work_len(2, 3, &len, &detail)` | 68 float values |
| `rm_combustion_equilibrium_ions_work_len(1, 3, &len, &detail)` | 54 float values |
| `rm_combustion_equilibrium_newton_tp(system, 1500, 1, options, n, 1, work, 14, &out, &detail)` | Equilibrium at 1500 K |
| `rm_combustion_equilibrium_newton_hp(system, 5250, 1, 1000, options, n, 1, work, 14, &out, &detail)` | Equilibrium at 1500 K |
| `rm_combustion_equilibrium_newton_sp(system, 3.5 * log(1500), 1, 1000, options, n, 1, work, 14, &out, &detail)` | Equilibrium at 1500 K |
| `rm_combustion_equilibrium_derivatives(system, 1500, 1, options, n, 1, work, 14, &derivatives, &detail)` | cp/R = 3.5 mol, cv/R = 2.5 mol, gamma_s = 1.4 |
| `rm_combustion_equilibrium_sound_speed(system, 1500, 1, &mass, 1, options, n, 1, work, 14, &speed, &detail)` | 789.6738 m/s |
| `rm_combustion_equilibrium_condensed_tp(condensed, 2, 1000, 1, options, n, 3, work, 68, &out, &detail)` | n[2] = 1.418023 mol |
| `rm_combustion_equilibrium_ions_tp(ions, charges, 3, 2, 1000, 1, options, n, 3, work, 54, &out, &detail)` | n[1] = 1.037191 mol |

The condensed example has X(g), Y(g), X(s), constant g/(R T) values 0, 0, -1,
formula `{1, 0, 1, 0, 1, 0}` and totals `{2, 1}`. The ion example has X, X+, e-,
constant g/(R T) values 0, 1, 0, formula `{1, 1, 0}`, total `{2}` and charges
`{0, 1, -1}`. These callbacks give zero cp/R and h/(R T), and s/R = -g/(R T).

Inputs use K for temperature and start temperature, a positive reference-pressure
ratio, mol for atom totals, mol K for enthalpy/R and mol for entropy/R. Molar masses
are in kg/mol. Gas species precede pure phases. Charges are integers and the
electron index starts at zero. The equilibrium struct gives `t`, `n_total` and
`iterations`. `RmCombustionEquilibriumDerivatives` gives `equilibrium`, `cp_r`,
`cv_r`, `dlnv_dlnt`, `dlnv_dlnp`, `gamma` and `gamma_s`. Derivatives of log volume
and both gamma values have no units.

After the plain call, change `options.tol` or `options.max_iter` if needed.
Invalid inputs or short buffers return an input status; temperatures outside
species data return an out-of-range status. Solvers can report singular
constraints or nonconvergence. Null required pointers are checked first. The
caller supplies a function pointer and a context pointer for each species;
callbacks must return normally and cannot throw across C.

<!-- equilibrium example output -->
```text
Newton workspace: 14
Derivative workspace: 14
Phase workspace: 68
Ion workspace: 54
TP temperature: 1500 K
HP temperature: 1500 K
SP temperature: 1500 K
cp/R: 3.5 mol; cv/R: 2.5 mol; gamma_s: 1.4
Sound speed: 789.6738 m/s
Condensed amount: 1.418023 mol
Ion amount: 1.037191 mol
```

## Technical notes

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

The gate builds `capi/examples/example.c` against both libraries and compares each output byte for byte with the block below. A second check compiles each example of this page with the lines above and compares its output with the block after it.

<!-- expected output of capi/examples/example.c -->
```text
solve_dense = 3, 2
equilibrium_work_len = 10
explosion_pressure_ratio = 5.33333333333333
characteristic_velocity = 1355.13104901334
arrhenius_rate_f32 = 8.10358e+06
error: code=257 kind=1 name=invalid_input position=0 field=gamma reason=must be finite and above the lower bound
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Number types

The plain functions take `double`. The `_f32` functions take and return `float`
through caller-owned output pointers. For example,
`rm_combustion_area_ratio_from_mach_f32(1.4f, 1.0f, &out, NULL)`
returns status 0 and writes `1.0f`. A value above the range of `float` cannot be
passed as a finite float; an infinite input is rejected by the same checks as
the plain call.

The `_ratio` form takes `rm_ratio { int64_t num; int64_t den; }` for each real
input. For example,
`rm_combustion_area_ratio_from_mach_ratio((rm_ratio){7,5}, (rm_ratio){1,1}, &out, NULL)`
returns status 0 and writes the double `1.0`. These are rounded forms: fractions
are rounded once to double before the plain computation. A zero denominator
is an error. An integer that double cannot hold exactly is also an error,
including `{9007199254740993,1}` and equivalent reduced fractions. The index
currently has no exact-result function carried by this scalar C ABI.

The `_i64` form takes `int64_t` inputs and has the same result type as `_ratio`.
For example, `rm_combustion_area_ratio_from_mach_i64(2, 1, &out, NULL)`
returns status 0 and writes `1.0`. This form is necessary because C silently
converts an int64_t to double, including integers above 2^53. An `int32_t`
can enter `_i64` without loss. The integer `9007199254740993` is rejected.
All errors leave the output unchanged and may write caller-owned error detail.

[The generated C number-form table](../docs/c-number-forms.tsv) lists every
indexed function, each available form, and the reason for each omission.
Forms marked `-` in the shared index are absent. Lists, callback descriptors,
systems and workspaces keep their native float and double forms; integer
and ratio input buffers need a separate caller-owned conversion ABI. Fixed-size
shock output structures keep the plain double structure in rounded forms.
