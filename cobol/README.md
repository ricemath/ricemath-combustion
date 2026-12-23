# ricemath-combustion for COBOL

Call the C library with `CALL "rm_combustion_<name>"` and the copybooks in `cobol/copybooks/`. Build with GnuCOBOL 3 or later and link `libricemath_combustion_capi.a`.

## reflected_shock

`CALL "rm_combustion_reflected_shock" USING BY VALUE GAMMA-D BY VALUE MACH-D BY REFERENCE RM-REFLECTED-SHOCK BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`. Inputs: `gamma` above 1 and `mach` at least 1. Result: the record `RM-REFLECTED-SHOCK` with the Mach number, and the pressure, density and temperature ratios. Error: a status other than 0 (for example InvalidInput for a NaN gamma). The test `cobol/test/check_functions.cob` compares it with `tests/data/reflected_shock.tsv`.

## Functions that COBOL cannot offer

`equilibrium_condensed_tp`, `equilibrium_derivatives`, `equilibrium_ions_tp`, `equilibrium_newton_tp`, `equilibrium_newton_hp`, `equilibrium_newton_sp`, `equilibrium_sound_speed`, `rocket_finite_area` and `rocket_finite_area_with_options` take the struct `RmCombustionSystem` (and some `RmCombustionOptions`) by value. A COBOL `CALL` cannot do that, so the small C shim `cobol/shim/rm_cobol_shim.c` offers each of them as `rm_cobol_<name>` with the same arguments, but with the system and the options BY REFERENCE (records `RM-SYSTEM` and `RM-OPTIONS` in the copybooks). Link the shim with your program: `cobc -x prog.cob cobol/shim/rm_cobol_shim.c -I capi/include libricemath_combustion_capi.a`. Result: the record of the library function (`RM-EQUILIBRIUM`, `RM-EQUILIBRIUM-DERIVATIVES`, `RM-FINITE-AREA-ROCKET`) or a COMP-2 for the sound speed. Error: a status other than 0. Limit: GnuCOBOL cannot write a C callback, so the thermo callbacks that `RM-SYS-THERMO` points to must come from a C helper of the caller. The test `cobol/test/check_functions.cob` calls each of the nine shim functions with an empty system and checks that a status comes back; the comparison with the reference tables is done in Fortran (`fortran/test/check_tables.f90`) and not yet in COBOL.
