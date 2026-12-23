# ricemath-combustion for COBOL

Call the C library with `CALL "rm_combustion_<name>"` and the copybooks in `cobol/copybooks/`. Build with GnuCOBOL 3 or later and link `libricemath_combustion_capi.a`.

## reflected_shock

`CALL "rm_combustion_reflected_shock" USING BY VALUE GAMMA-D BY VALUE MACH-D BY REFERENCE RM-REFLECTED-SHOCK BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`. Inputs: `gamma` above 1 and `mach` at least 1. Result: the record `RM-REFLECTED-SHOCK` with the Mach number, and the pressure, density and temperature ratios. Error: a status other than 0 (for example InvalidInput for a NaN gamma). The test `cobol/test/check_functions.cob` compares it with `tests/data/reflected_shock.tsv`.

## Functions that COBOL cannot offer

`equilibrium_condensed_tp`, `equilibrium_derivatives`, `equilibrium_ions_tp`, `equilibrium_newton_tp`, `equilibrium_newton_hp`, `equilibrium_newton_sp`, `equilibrium_sound_speed`, `rocket_finite_area` and `rocket_finite_area_with_options` take the struct `RmCombustionSystem` by value, together with thermo callbacks. GnuCOBOL cannot pass a struct by value or write a C callback, so these are not offered. The result structs are in `ricemath-structs.cpy` for a caller with a C helper.
