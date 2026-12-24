# ricemath-combustion: languages under construction

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#vb)

<a id="ada"></a>
## Ada

Under construction. The Ada package will let you call the combustion functions from Ada programs. Use the [C page](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) now.

New in the Ada sources (`ada/src/ricemath_combustion_rocket_frozen.ads`, a generic package over `Real`, the numerics package and the thermo functions, like the mixture package):

- `Frozen_Gamma (Species, N, T, Value)`: gamma with no unit; `N` in mol, `T` in K. Errors: `n`, `t` (Invalid_Input), Out_Of_Range `t`.
- `Frozen_Sound_Speed (Species, N, Molar_Mass, T, Value)`: speed in m/s; `Molar_Mass` in kg/mol. Errors as `Frozen_Gamma`, then `molar_mass`.
- `Rocket_Frozen (Species, N, Molar_Mass, T_C, Pc_Pe, Value)`: the record `Rocket` (chamber, throat and exit temperature in K, `Pt_Pc`, exit velocity in m/s, area ratio, c-star in m/s, Cf, vacuum Isp in m/s). Errors, in order: `n`, `molar_mass`, `t_c` (Invalid_Input or Out_Of_Range), `pc_pe` (finite, above 1, and the exit below the throat); No_Solution and No_Convergence pass through. A status value is returned for each error; no exception crosses the call.
- Example (the reference row `xy_3500`, species X2, Y2, X2Y, XY, X, Y; `n` = 0.47, 0.15, 1.42, 0.38, 0.33, 0.1): `Frozen_Gamma` at 300 K gives 1.364446209148402; `Frozen_Sound_Speed` at 300 K gives 494.3537238840042 m/s; `Rocket_Frozen` at `T_C` = 3500 K and `Pc_Pe` = 10 gives `T_Throat` = 3132.576 K and `Velocity_Exit` = 2787.270 m/s.
- Not yet in Ada: `rocket_shifting`, `rocket_finite_area` and `rocket_finite_area_with_options`. They need the equilibrium solver inside the nozzle search and the finite-area chamber model; they are open work.
- The Ada folder has no `_U` form yet for these functions, because no uncertainty entry of the C library exists for them in Ada.

<a id="kotlin"></a>
## Kotlin

Under construction. The Kotlin package will let you call the combustion functions from Kotlin programs. Use the [C page](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) now.

<a id="php"></a>
## PHP

Under construction. The PHP package will let you call the combustion functions from PHP scripts. Use the [C page](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) now.

<a id="swift"></a>
## Swift

Under construction. The Swift package will let you call the combustion functions from Swift programs. Use the [C page](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) now.

<a id="vb"></a>
## Visual Basic

Under construction. The Visual Basic package will let you call the combustion functions from Visual Basic programs. Use the [Excel page](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) now.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
