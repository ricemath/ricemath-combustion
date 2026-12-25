# ricemath-combustion for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-combustion/blob/main/docs/pages/under-construction.md#vb)

Call the C library with `CALL "rm_combustion_<name>"` and the copybooks in `cobol/copybooks/`. Build with GnuCOBOL 3 or later and link `libricemath_combustion_capi.a`.

## reflected_shock

`CALL "rm_combustion_reflected_shock" USING BY VALUE GAMMA-D BY VALUE MACH-D BY REFERENCE RM-REFLECTED-SHOCK BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`. Inputs: `gamma` above 1 and `mach` at least 1. Result: the record `RM-REFLECTED-SHOCK` with the Mach number, and the pressure, density and temperature ratios. Error: a status other than 0 (for example InvalidInput for a NaN gamma). The test `cobol/test/check_functions.cob` compares it with `tests/data/reflected_shock.tsv`.

## Functions that COBOL cannot offer

`equilibrium_condensed_tp`, `equilibrium_derivatives`, `equilibrium_ions_tp`, `equilibrium_newton_tp`, `equilibrium_newton_hp`, `equilibrium_newton_sp`, `equilibrium_sound_speed`, `rocket_finite_area` and `rocket_finite_area_with_options` take the struct `RmCombustionSystem` (and some `RmCombustionOptions`) by value. A COBOL `CALL` cannot do that, so the small C shim `cobol/shim/rm_cobol_shim.c` offers each of them as `rm_cobol_<name>` with the same arguments, but with the system and the options BY REFERENCE (records `RM-SYSTEM` and `RM-OPTIONS` in the copybooks). Link the shim with your program: `cobc -x prog.cob cobol/shim/rm_cobol_shim.c -I capi/include libricemath_combustion_capi.a`. Result: the record of the library function (`RM-EQUILIBRIUM`, `RM-EQUILIBRIUM-DERIVATIVES`, `RM-FINITE-AREA-ROCKET`) or a COMP-2 for the sound speed. Error: a status other than 0. Limit: GnuCOBOL cannot write a C callback, so the thermo callbacks that `RM-SYS-THERMO` points to must come from a C helper of the caller. The test `cobol/test/check_functions.cob` calls each of the nine shim functions with an empty system and checks that a status comes back; the comparison with the reference tables is done in Fortran (`fortran/test/check_tables.f90`) and not yet in COBOL.

## element_totals, stoichiometric_ratio, equivalence_ratio

`CALL "rm_combustion_element_totals" USING BY REFERENCE FORMULA BY VALUE FORMULA-LEN BY REFERENCE N BY VALUE N-LEN BY REFERENCE B BY VALUE B-LEN BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`. The formula is a table of COMP-2 (one row for each element), `n` is the moles of each species (mol), and `b` receives the moles of each element (mol). Example: with the species X2, Y2, X2Y, XY, X, Y and the moles 0.2, 0.05, 1.6, 0.1, 0.3, 0.02 the result is X = 4.0 and Y = 1.82.

`rm_combustion_stoichiometric_ratio` takes the tables `valence`, `fuel` and `oxidizer` (each BY REFERENCE with its length BY VALUE as BINARY-DOUBLE UNSIGNED) and gives the fuel-to-oxidizer ratio (no unit) in a COMP-2. Example: valence 1, -2, 0, fuel 2, 0, 0 and oxidizer 0, 2, 0 give 0.5. `rm_combustion_equivalence_ratio` takes the same three tables and a `ratio` COMP-2 BY VALUE; with the same tables and a ratio of 0.25 it gives 2.0. Error: a status other than 0 (for example InvalidInput for a table of the wrong length). The test `cobol/test/check_replay.cob` replays every reference row of `tests/fixtures/cases.tsv` for these functions (results and error kinds) at the same bits as the Rust function.

## falloff_rate_troe, falloff_rate_sri

`CALL "rm_combustion_falloff_rate_troe" USING BY VALUE K0 KINF M T A T3 T1 T2 HAS-T2 BY REFERENCE K RM-ERROR-DETAIL RETURNING STATUS-V` (all reals are COMP-2, HAS-T2 is BINARY-LONG: 1 when `t2` is given). `rm_combustion_falloff_rate_sri` takes `a b c d e` in place of `a t3 t1 t2 has-t2`. `k0` and `kinf` are rate constants, `m` is the third-body concentration, `t` is in K. Result: the rate constant `k` in the unit of `kinf`. Example: k0 1.5e3, kinf 2.0e6, m 40, t 1000 with Troe a 0.6, t3 100, t1 2000, t2 5000 gives 36687.3077. Error: InvalidInput for a k0 of 0 or a NaN. The test `cobol/test/check_falloff.cob` compares the seven Troe and SRI rows of `tests/data/falloff.tsv` at the relative bound 1e-13 of `tests/falloff.rs` and checks two invalid inputs.

## Functions that COBOL cannot offer yet

These take a callback (`RmCombustionThermo` with an `eval` function pointer) and GnuCOBOL cannot write a C callback: `mixture_cp_r`, `mixture_h_r`, `mixture_s_r`, `mixture_u_r`, `temperature_from_enthalpy`, `temperature_from_entropy`, `frozen_gamma`, `frozen_sound_speed`, `rocket_frozen`, `reaction_h_r`, `reaction_s_r`, `reaction_cp_r`, `reaction_ln_kp`, `reaction_ln_kc`, `flame_temperature_hp`, `flame_temperature_hp_loss`, `flame_temperature_uv`, `preheat_temperature_hp`, `explosion_pressure_ratio`. `equilibrium_tp`, `equilibrium_hp`, `equilibrium_sp` and `rocket_shifting` take `RmCombustionSystem` by value and also need that callback. A C helper of the caller must build the thermo table; a shim for them is not written yet.

## Numbers with an uncertainty

More in the [guide](https://github.com/ricemath/ricemath-combustion/blob/main/docs/guide/numbers-with-an-uncertainty.md).

A plain call does not change. For numbers with an uncertainty, `copybooks/ricemath-uncertain.cpy`
has entries whose names end in `-U` (for example `RM-ARRHENIUS-RATE-U`): one group of inputs
(`-VALUE`, `-STD-DEV`), outputs (`-OUT-VALUE`, `-OUT-STD-DEV`, `-OUT-NOTE`) and the gradient
(`-OUT-GRAD`). Call the C function with the ending `_propagate` BY REFERENCE with the items of the group,
because COBOL passes arrays by reference; pass `RM-NULL-CORR` BY VALUE when there is no correlation
matrix. `std_dev` 0 is an exact input. Plain and uncertain call side by side:

```cobol
CALL "rm_combustion_arrhenius_rate" USING BY VALUE A B EA-R T BY REFERENCE K RM-ERROR-DETAIL
    RETURNING WS-STATUS
CALL "rm_combustion_arrhenius_rate_propagate" USING
    BY REFERENCE RM-ARRHENIUS-RATE-U-VALUE(1) BY REFERENCE RM-ARRHENIUS-RATE-U-STD-DEV(1)
    BY VALUE RM-NULL-CORR BY REFERENCE RM-ARRHENIUS-RATE-U-OUT-VALUE(1)
    BY REFERENCE RM-ARRHENIUS-RATE-U-OUT-STD-DEV(1) BY REFERENCE RM-ARRHENIUS-RATE-U-OUT-NOTE(1)
    BY REFERENCE RM-ARRHENIUS-RATE-U-OUT-GRAD(1) BY REFERENCE RM-ERROR-DETAIL
    RETURNING WS-STATUS
```

The note field is `-OUT-NOTE`: 0 is nothing; otherwise kind + 256 * (input position + 1). Kind 1,
near_limit: the result is complete and the status is 0. Kind 2, unavailable: value and std_dev are
NaN. `CALL "rm_cobol_note_text" USING BY VALUE note BY REFERENCE RM-NOTE-TEXT BY VALUE RM-NOTE-TEXT-LEN`
gives the text (the shim `shim/rm_cobol_note.c`). A negative, infinite or NaN `std_dev` gives status 9
and the input name (for example `t`) in the field of the error detail, with a reason that names `std_dev`. The program `examples/uncertain_example.cob` tests the
note. Plain calls do not change.

## Forms with an uncertainty of falloff_rate_troe and falloff_rate_sri

The copybook has the groups `RM-FALLOFF-RATE-TROE-U` and `RM-FALLOFF-RATE-SRI-U`; call the C `rm_combustion_falloff_rate_troe_propagate` and `rm_combustion_falloff_rate_sri_propagate` BY REFERENCE. For Troe, `RM-FALLOFF-RATE-TROE-U-HAS-T2` is 1 when `t2` is given. The single-precision (`_f32`) forms are not offered: COBOL has COMP-2 (double) only.
