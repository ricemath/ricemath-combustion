# ricemath-combustion for COBOL

Call the C library with `CALL "rm_combustion_<name>"` and the copybooks in `cobol/copybooks/`. Build with GnuCOBOL 3 or later and link `libricemath_combustion_capi.a`.

## reflected_shock

`CALL "rm_combustion_reflected_shock" USING BY VALUE GAMMA-D BY VALUE MACH-D BY REFERENCE RM-REFLECTED-SHOCK BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`. Inputs: `gamma` above 1 and `mach` at least 1. Result: the record `RM-REFLECTED-SHOCK` with the Mach number, and the pressure, density and temperature ratios. Error: a status other than 0 (for example InvalidInput for a NaN gamma). The test `cobol/test/check_functions.cob` compares it with `tests/data/reflected_shock.tsv`.

## Functions that COBOL cannot offer

`equilibrium_condensed_tp`, `equilibrium_derivatives`, `equilibrium_ions_tp`, `equilibrium_newton_tp`, `equilibrium_newton_hp`, `equilibrium_newton_sp`, `equilibrium_sound_speed`, `rocket_finite_area` and `rocket_finite_area_with_options` take the struct `RmCombustionSystem` (and some `RmCombustionOptions`) by value. A COBOL `CALL` cannot do that, so the small C shim `cobol/shim/rm_cobol_shim.c` offers each of them as `rm_cobol_<name>` with the same arguments, but with the system and the options BY REFERENCE (records `RM-SYSTEM` and `RM-OPTIONS` in the copybooks). Link the shim with your program: `cobc -x prog.cob cobol/shim/rm_cobol_shim.c -I capi/include libricemath_combustion_capi.a`. Result: the record of the library function (`RM-EQUILIBRIUM`, `RM-EQUILIBRIUM-DERIVATIVES`, `RM-FINITE-AREA-ROCKET`) or a COMP-2 for the sound speed. Error: a status other than 0. Limit: GnuCOBOL cannot write a C callback, so the thermo callbacks that `RM-SYS-THERMO` points to must come from a C helper of the caller. The test `cobol/test/check_functions.cob` calls each of the nine shim functions with an empty system and checks that a status comes back; the comparison with the reference tables is done in Fortran (`fortran/test/check_tables.f90`) and not yet in COBOL.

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
