# ricemath-combustion for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-combustion/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-combustion/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-combustion/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-combustion/blob/main/vb/README.md)

Call the C library with `CALL "rm_combustion_<name>"` and the copybooks in `cobol/copybooks/`. Build with GnuCOBOL 3 or later and link `libricemath_combustion_capi.a`.

## Functions

### version

**COBOL:** `CALL "rm_combustion_version" RETURNING CPTR`

**Inputs:** None. Declare `CPTR` as `USAGE POINTER`.

**Result:** A pointer to static, NUL-terminated version text. Read it through a based `PIC X` field; do not free it. This call has no status or error-detail argument. `cobol/test/check_replay.cob` already checks this call.


Each function is a C function of the library: `CALL "rm_combustion_<name>"` with the types of the copybooks. A real is a COMP-2 and a size is a BINARY-DOUBLE UNSIGNED. The result of a call is the status, and the answer comes back BY REFERENCE. The sections follow the order of the page of all functions.

### equilibrium_condensed_work_len

**In plain words:** Tells you how much work memory to reserve for phase equilibrium.

**COBOL:** `CALL "rm_combustion_equilibrium_condensed_work_len" USING BY VALUE ELEMENTS BY VALUE SPECIES BY REFERENCE WORK-LEN BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `elements`, the number of elements, and `species`, the number of species (BINARY-DOUBLE UNSIGNED).

**Result:** `work-len` (BINARY-DOUBLE UNSIGNED): the length that the work table must have.

**Error:** a status other than 0.

### equilibrium_condensed_tp

**In plain words:** Finds the gas and solid or liquid amounts at a given temperature and pressure.

**COBOL:** `CALL "rm_cobol_equilibrium_condensed_tp" USING BY REFERENCE RM-SYSTEM BY VALUE GAS BY VALUE T BY VALUE P-RATIO BY REFERENCE RM-OPTIONS BY REFERENCE N BY VALUE N-LEN BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE RM-EQUILIBRIUM BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `RM-SYSTEM` (the first `GAS` species are gases, each other species is a pure solid or liquid), `T` in K inside every species range, `P-RATIO` above 0, `RM-OPTIONS`, the table `N` that receives the moles and the table `WORK`.

**Result:** The record `RM-EQUILIBRIUM` (temperature in K, total gas moles, iterations). The moles of each species are in `N`.

**Error:** a status other than 0 (an input or a size is not valid, the temperature is outside a species range, the matrix is singular or the iteration does not settle).

### equilibrium_ions_work_len

**In plain words:** Tells you how much work memory to reserve for ion equilibrium.

**COBOL:** `CALL "rm_combustion_equilibrium_ions_work_len" USING BY VALUE ELEMENTS BY VALUE SPECIES BY REFERENCE WORK-LEN BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `elements`, the number of elements, and `species`, the number of species (BINARY-DOUBLE UNSIGNED).

**Result:** `work-len` (BINARY-DOUBLE UNSIGNED): the length that the work table must have.

**Error:** a status other than 0.

### equilibrium_ions_tp

**In plain words:** Finds charged gas amounts while keeping total charge zero.

**COBOL:** `CALL "rm_cobol_equilibrium_ions_tp" USING BY REFERENCE RM-SYSTEM BY REFERENCE CHARGES BY VALUE CHARGES-LEN BY VALUE ELECTRON BY VALUE T BY VALUE P-RATIO BY REFERENCE RM-OPTIONS BY REFERENCE N BY VALUE N-LEN BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE RM-EQUILIBRIUM BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `RM-SYSTEM`, `CHARGES` (a COMP-2 table with the charge of each species), `ELECTRON` (the index of the electron: no atoms and charge -1), `T` in K inside every species range, `P-RATIO` above 0, `RM-OPTIONS`, `N` and `WORK`.

**Result:** The record `RM-EQUILIBRIUM` (temperature in K, total moles with the electrons, iterations). The moles of each species are in `N`.

**Error:** a status other than 0 (an input or a size is not valid, the temperature is outside a species range, the matrix is singular or the iteration does not settle).

### element_totals

**In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

**COBOL:** `CALL "rm_combustion_element_totals" USING BY REFERENCE FORMULA BY VALUE FORMULA-LEN BY REFERENCE N BY VALUE N-LEN BY REFERENCE B BY VALUE B-LEN BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `formula`, a table of COMP-2 (one row for each element), and `n`, the moles of each species (mol). The lengths are BINARY-DOUBLE UNSIGNED.

**Result:** `b` receives the moles of each element (mol). Example: with the species X2, Y2, X2Y, XY, X, Y and the moles 0.2, 0.05, 1.6, 0.1, 0.3, 0.02 the result is X = 4.0 and Y = 1.82.

**Error:** a status other than 0 (for example InvalidInput for a table of the wrong length). The test `cobol/test/check_replay.cob` replays every row of the reference table of the library tests for this function (results and error kinds) at the same bits as the Rust function.

### stoichiometric_ratio

**In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

**COBOL:** `CALL "rm_combustion_stoichiometric_ratio" USING BY REFERENCE VALENCE BY VALUE VALENCE-LEN BY REFERENCE FUEL BY VALUE FUEL-LEN BY REFERENCE OXIDIZER BY VALUE OXIDIZER-LEN BY REFERENCE RATIO BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** The tables `valence`, `fuel` and `oxidizer` (COMP-2, each BY REFERENCE with its length BY VALUE as BINARY-DOUBLE UNSIGNED).

**Result:** `RATIO`, a COMP-2: the fuel-to-oxidizer ratio (no unit). Example: valence 1, -2, 0, fuel 2, 0, 0 and oxidizer 0, 2, 0 give 0.5.

**Error:** a status other than 0 (for example InvalidInput for a table of the wrong length). The test `cobol/test/check_replay.cob` replays every row of the reference table of the library tests for this function (results and error kinds) at the same bits as the Rust function.

### equivalence_ratio

**In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

**COBOL:** `CALL "rm_combustion_equivalence_ratio" USING BY REFERENCE VALENCE BY VALUE VALENCE-LEN BY REFERENCE FUEL BY VALUE FUEL-LEN BY REFERENCE OXIDIZER BY VALUE OXIDIZER-LEN BY VALUE RATIO BY REFERENCE PHI BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** The same three tables and a `ratio` COMP-2 BY VALUE (the fuel-to-oxidizer ratio of the mixture).

**Result:** `PHI`, a COMP-2: the equivalence ratio (no unit). With the same tables and a ratio of 0.25 it gives 2.0.

**Error:** a status other than 0 (for example InvalidInput for a table of the wrong length). The test `cobol/test/check_replay.cob` replays every row of the reference table of the library tests for this function (results and error kinds) at the same bits as the Rust function.

### cj_detonation

**In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

**COBOL:** `CALL "rm_combustion_cj_detonation" USING BY VALUE GAMMA BY VALUE Q-RT BY REFERENCE RM-DETONATION BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `gamma` above 1. `q_rt`, the heat that the reaction releases divided by R times the start temperature, 0 or more (no unit).

**Result:** The record `RM-DETONATION`: the Mach number of the wave (`RM-DET-MACH`) and the ratios of pressure, density and temperature behind it.

**Error:** a status other than 0 (`gamma` or `q_rt` is not valid, or the result is not finite).

### equilibrium_work_len

**In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

**COBOL:** `CALL "rm_combustion_equilibrium_work_len" USING BY VALUE ELEMENTS BY VALUE SPECIES BY REFERENCE WORK-LEN BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `elements`, the number of elements, and `species`, the number of species (BINARY-DOUBLE UNSIGNED).

**Result:** `work-len` (BINARY-DOUBLE UNSIGNED): the length that the work table must have.

**Error:** a status other than 0.

### solve_dense

**In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

**COBOL:** `CALL "rm_combustion_solve_dense" USING BY VALUE N BY REFERENCE A BY VALUE A-LEN BY REFERENCE B BY VALUE B-LEN BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `n`, the number of equations, at least 1. `a`, a COMP-2 table of the `n` by `n` numbers, row by row. `b`, a COMP-2 table of the `n` right-hand numbers. The lengths are BINARY-DOUBLE UNSIGNED.

**Result:** Nothing. The answer replaces the table `B` (and `A` is overwritten).

**Error:** a status other than 0 (a size is wrong, a number is not finite, or the matrix is singular).

### characteristic_velocity

**In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

**COBOL:** `CALL "rm_combustion_characteristic_velocity" USING BY VALUE GAMMA BY VALUE R-SPECIFIC BY VALUE T-C BY REFERENCE CSTAR BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `gamma` above 1. `r-specific`, the gas constant for one kilogram in J/(kg K), above 0. `t-c`, the chamber temperature in K, above 0.

**Result:** `CSTAR`, a COMP-2: the characteristic velocity in m/s.

**Error:** a status other than 0 (an input is not finite or not in its range).

### thrust_coefficient

**In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

**COBOL:** `CALL "rm_combustion_thrust_coefficient" USING BY VALUE GAMMA BY VALUE PE-PC BY VALUE PA-PC BY VALUE AREA-RATIO BY REFERENCE CF BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `gamma` above 1. `pe-pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1. `pa-pc`, the outside pressure divided by the chamber pressure, 0 or more. `area-ratio`, the exit area divided by the throat area, at least 1.

**Result:** `CF`, a COMP-2: the thrust coefficient (no unit).

**Error:** a status other than 0 (an input is not finite or not in its range).

### exhaust_velocity

**In plain words:** Tells you how fast the gas leaves the nozzle.

**COBOL:** `CALL "rm_combustion_exhaust_velocity" USING BY VALUE GAMMA BY VALUE R-SPECIFIC BY VALUE T-C BY VALUE PE-PC BY REFERENCE VE BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `gamma` above 1. `r-specific`, the gas constant for one kilogram in J/(kg K), above 0. `t-c`, the chamber temperature in K, above 0. `pe-pc`, the exit pressure divided by the chamber pressure, above 0 and at most 1.

**Result:** `VE`, a COMP-2: the exhaust velocity in m/s.

**Error:** a status other than 0 (an input is not finite or not in its range).

### area_ratio_from_mach

**In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

**COBOL:** `CALL "rm_combustion_area_ratio_from_mach" USING BY VALUE GAMMA BY VALUE MACH BY REFERENCE AREA-RATIO BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `gamma` above 1. `mach` above 0.

**Result:** `AREA-RATIO`, a COMP-2: the local area divided by the throat area.

**Error:** a status other than 0 (an input is not finite or not in its range).

### pressure_ratio_from_mach

**In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

**COBOL:** `CALL "rm_combustion_pressure_ratio_from_mach" USING BY VALUE GAMMA BY VALUE MACH BY REFERENCE P-RATIO BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `gamma` above 1. `mach`, 0 or more.

**Result:** `P-RATIO`, a COMP-2: the local pressure divided by the chamber pressure.

**Error:** a status other than 0 (an input is not finite or not in its range).

### mach_from_area_ratio

**In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

**COBOL:** `CALL "rm_combustion_mach_from_area_ratio" USING BY VALUE GAMMA BY VALUE AREA-RATIO BY VALUE SUPERSONIC BY REFERENCE MACH BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `gamma` above 1. `area-ratio`, at least 1. `supersonic`, a BINARY-LONG: 1 for the supersonic answer, 0 for the subsonic answer.

**Result:** `MACH`, a COMP-2: the Mach number.

**Error:** a status other than 0 (an input is not finite or not in its range).

### normal_shock

**In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

**COBOL:** `CALL "rm_combustion_normal_shock" USING BY VALUE GAMMA BY VALUE MACH BY REFERENCE RM-SHOCK BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `gamma` above 1. `mach`, the Mach number in front of the shock, at least 1.

**Result:** The record `RM-SHOCK`: the Mach number behind the shock and the ratios of pressure, density, temperature and total pressure.

**Error:** a status other than 0 (an input is not finite or not in its range).

### mach_from_shock_pressure_ratio

**In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

**COBOL:** `CALL "rm_combustion_mach_from_shock_pressure_ratio" USING BY VALUE GAMMA BY VALUE P2-P1 BY REFERENCE MACH BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `gamma` above 1. `p2-p1`, the pressure behind the shock divided by the pressure in front, at least 1.

**Result:** `MACH`, a COMP-2: the Mach number in front of the shock.

**Error:** a status other than 0 (an input is not finite or not in its range).

### arrhenius_rate

**In plain words:** Tells you how fast a reaction goes at a given temperature.

**COBOL:** `CALL "rm_combustion_arrhenius_rate" USING BY VALUE A BY VALUE B BY VALUE EA-R BY VALUE T BY REFERENCE K BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `a`, the pre-exponential factor, 0 or more. `b`, the temperature exponent. `ea-r`, the activation energy divided by R, in K. `t`, the temperature in K, above 0.

**Result:** `K`, a COMP-2: the rate constant, in the unit of `a`.

**Error:** a status other than 0 (an input is not valid or the result is not finite).

### reverse_rate_constant

**In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

**COBOL:** `CALL "rm_combustion_reverse_rate_constant" USING BY VALUE KF BY VALUE LN-KC BY REFERENCE KR BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `kf`, the forward rate constant, 0 or more. `ln-kc`, the natural logarithm of the concentration equilibrium constant.

**Result:** `KR`, a COMP-2: the reverse rate constant.

**Error:** a status other than 0 (an input is not valid or the result is not finite).

### rate_of_progress

**In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

**COBOL:** `CALL "rm_combustion_rate_of_progress" USING BY VALUE KF BY VALUE KR BY REFERENCE CONC BY VALUE CONC-LEN BY REFERENCE NU BY VALUE NU-LEN BY REFERENCE RATE BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `kf` and `kr`, the forward and reverse rate constants. `conc`, a COMP-2 table of concentrations (0 or more). `nu`, a COMP-2 table of signed coefficients, one for each concentration. The lengths are BINARY-DOUBLE UNSIGNED.

**Result:** `RATE`, a COMP-2: the net rate.

**Error:** a status other than 0 (an input is not valid, the tables differ in length, or the result is not finite).

### reflected_shock

**In plain words:** Find the shock that returns from a closed wall. The gas starts and ends at rest at the wall.

**COBOL:** `CALL "rm_combustion_reflected_shock" USING BY VALUE GAMMA-D BY VALUE MACH-D BY REFERENCE RM-REFLECTED-SHOCK BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `gamma` above 1 and `mach` at least 1.

**Result:** the record `RM-REFLECTED-SHOCK` with the Mach number, and the pressure, density and temperature ratios.

**Error:** a status other than 0 (for example InvalidInput for a NaN gamma). The test `cobol/test/check_functions.cob` compares it with `tests/data/reflected_shock.tsv`.

### rocket_finite_area

**In plain words:** Find the gas states and nozzle performance when the combustion chamber has a finite area.

**COBOL:** `CALL "rm_cobol_rocket_finite_area" USING BY REFERENCE RM-SYSTEM BY REFERENCE MOLAR-MASS BY VALUE MM-LEN BY VALUE H-R BY VALUE PINJ-RATIO BY VALUE PINJ-PE BY VALUE AC-AT BY REFERENCE N-INJECTOR BY VALUE NI-LEN BY REFERENCE N-COMBUSTOR BY VALUE NC-LEN BY REFERENCE N-EXIT BY VALUE NE-LEN BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE RM-FINITE-AREA-ROCKET BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `RM-SYSTEM`, `MOLAR-MASS` (kg/mol, above 0), `H-R`, the enthalpy divided by R in mol K, `PINJ-RATIO`, the injector pressure divided by the data pressure, `PINJ-PE`, the injector pressure divided by the exit pressure (above 1), `AC-AT`, the combustor area divided by the throat area (at least 1), the tables `N-INJECTOR`, `N-COMBUSTOR` and `N-EXIT` with their lengths, and `WORK` with its length.

**Result:** The record `RM-FINITE-AREA-ROCKET` (the states of the injector and of the combustor, the pressure ratio and the nozzle result). The moles of each species are in the three tables.

**Error:** a status other than 0 (an input or a size is not valid, the temperature is outside a species range, the matrix is singular or the iteration does not settle).

### rocket_finite_area_with_options

**In plain words:** Find the finite-area chamber and nozzle result with your chosen solve limits.

**COBOL:** `CALL "rm_cobol_rocket_finite_area_with_options" USING BY REFERENCE RM-SYSTEM BY REFERENCE MOLAR-MASS BY VALUE MM-LEN BY VALUE H-R BY VALUE PINJ-RATIO BY VALUE PINJ-PE BY VALUE AC-AT BY REFERENCE RM-OPTIONS BY REFERENCE N-INJECTOR BY VALUE NI-LEN BY REFERENCE N-COMBUSTOR BY VALUE NC-LEN BY REFERENCE N-EXIT BY VALUE NE-LEN BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE RM-FINITE-AREA-ROCKET BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `RM-SYSTEM`, `MOLAR-MASS` (kg/mol, above 0), `H-R`, the enthalpy divided by R in mol K, `PINJ-RATIO`, the injector pressure divided by the data pressure, `PINJ-PE`, the injector pressure divided by the exit pressure (above 1), `AC-AT`, the combustor area divided by the throat area (at least 1), the tables `N-INJECTOR`, `N-COMBUSTOR` and `N-EXIT` with their lengths, and `WORK` with its length. `RM-OPTIONS` goes after `AC-AT`.

**Result:** The record `RM-FINITE-AREA-ROCKET` (the states of the injector and of the combustor, the pressure ratio and the nozzle result). The moles of each species are in the three tables.

**Error:** a status other than 0 (an input or a size is not valid, the temperature is outside a species range, the matrix is singular or the iteration does not settle).

### equilibrium_newton_work_len

**In plain words:** Count Newton work values.

**COBOL:** `CALL "rm_combustion_equilibrium_newton_work_len" USING BY VALUE ELEMENTS BY VALUE SPECIES BY REFERENCE WORK-LEN BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `elements`, the number of elements, and `species`, the number of species (BINARY-DOUBLE UNSIGNED).

**Result:** `work-len` (BINARY-DOUBLE UNSIGNED): the length that the work table must have.

**Error:** a status other than 0.

### equilibrium_derivatives_work_len

**In plain words:** Count derivative work values.

**COBOL:** `CALL "rm_combustion_equilibrium_derivatives_work_len" USING BY VALUE ELEMENTS BY VALUE SPECIES BY REFERENCE WORK-LEN BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `elements`, the number of elements, and `species`, the number of species (BINARY-DOUBLE UNSIGNED).

**Result:** `work-len` (BINARY-DOUBLE UNSIGNED): the length that the work table must have.

**Error:** a status other than 0.

### equilibrium_newton_tp

**In plain words:** Solve at fixed temperature and pressure.

**COBOL:** `CALL "rm_cobol_equilibrium_newton_tp" USING BY REFERENCE RM-SYSTEM BY VALUE T BY VALUE P-RATIO BY REFERENCE RM-OPTIONS BY REFERENCE N BY VALUE N-LEN BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE RM-EQUILIBRIUM BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `RM-SYSTEM`, `T` in K inside every species range, `P-RATIO` above 0, `RM-OPTIONS`, `N` and `WORK`.

**Result:** The record `RM-EQUILIBRIUM` (temperature in K, total moles, iterations). The moles of each species are in `N`.

**Error:** a status other than 0 (an input or a size is not valid, the temperature is outside a species range, the matrix is singular or the iteration does not settle).

### equilibrium_newton_hp

**In plain words:** Solve at fixed enthalpy and pressure.

**COBOL:** `CALL "rm_cobol_equilibrium_newton_hp" USING BY REFERENCE RM-SYSTEM BY VALUE H-R BY VALUE P-RATIO BY VALUE T-START BY REFERENCE RM-OPTIONS BY REFERENCE N BY VALUE N-LEN BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE RM-EQUILIBRIUM BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `RM-SYSTEM`, `H-R`, the enthalpy divided by R in mol K, `P-RATIO` above 0, `T-START`, the first guess in K inside every species range, `RM-OPTIONS`, `N` and `WORK`.

**Result:** The record `RM-EQUILIBRIUM` (temperature in K, total moles, iterations). The moles of each species are in `N`.

**Error:** a status other than 0 (an input or a size is not valid, the temperature is outside a species range, the matrix is singular or the iteration does not settle).

### equilibrium_newton_sp

**In plain words:** Solve at fixed entropy and pressure.

**COBOL:** `CALL "rm_cobol_equilibrium_newton_sp" USING BY REFERENCE RM-SYSTEM BY VALUE S-R BY VALUE P-RATIO BY VALUE T-START BY REFERENCE RM-OPTIONS BY REFERENCE N BY VALUE N-LEN BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE RM-EQUILIBRIUM BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `RM-SYSTEM`, `S-R`, the entropy divided by R in mol, `P-RATIO` above 0, `T-START`, the first guess in K inside every species range, `RM-OPTIONS`, `N` and `WORK`.

**Result:** The record `RM-EQUILIBRIUM` (temperature in K, total moles, iterations). The moles of each species are in `N`.

**Error:** a status other than 0 (an input or a size is not valid, the temperature is outside a species range, the matrix is singular or the iteration does not settle).

### equilibrium_derivatives

**In plain words:** Find heat capacity and sound gamma at equilibrium.

**COBOL:** `CALL "rm_cobol_equilibrium_derivatives" USING BY REFERENCE RM-SYSTEM BY VALUE T BY VALUE P-RATIO BY REFERENCE RM-OPTIONS BY REFERENCE N BY VALUE N-LEN BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE RM-EQUILIBRIUM-DERIVATIVES BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `RM-SYSTEM`, `T` in K inside every species range, `P-RATIO` above 0, `RM-OPTIONS`, `N` and `WORK` (its length comes from `equilibrium_derivatives_work_len`).

**Result:** The record `RM-EQUILIBRIUM-DERIVATIVES`: the equilibrium, `cp/R` and `cv/R`, the two log-volume derivatives, `gamma` and `gamma_s`.

**Error:** a status other than 0 (an input or a size is not valid, the temperature is outside a species range, the matrix is singular or the iteration does not settle).

### equilibrium_sound_speed

**In plain words:** Find sound speed at equilibrium.

**COBOL:** `CALL "rm_cobol_equilibrium_sound_speed" USING BY REFERENCE RM-SYSTEM BY VALUE T BY VALUE P-RATIO BY REFERENCE MOLAR-MASS BY VALUE MM-LEN BY REFERENCE RM-OPTIONS BY REFERENCE N BY VALUE N-LEN BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE SPEED BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V`

**Inputs:** `RM-SYSTEM`, `T` in K inside every species range, `P-RATIO` above 0, `MOLAR-MASS`, a COMP-2 table with the mass of one mole of each species in kg/mol (above 0), `RM-OPTIONS`, `N` and `WORK` (its length comes from `equilibrium_derivatives_work_len`).

**Result:** `SPEED`, a COMP-2: the sound speed in m/s.

**Error:** a status other than 0 (an input or a size is not valid, the temperature is outside a species range, the matrix is singular or the iteration does not settle).

## The shim for the functions with a system

`equilibrium_condensed_tp`, `equilibrium_derivatives`, `equilibrium_ions_tp`, `equilibrium_newton_tp`, `equilibrium_newton_hp`, `equilibrium_newton_sp`, `equilibrium_sound_speed`, `rocket_finite_area` and `rocket_finite_area_with_options` (each has a section above) take the struct `RmCombustionSystem` (and some `RmCombustionOptions`) by value. A COBOL `CALL` cannot do that, so the small C shim `cobol/shim/rm_cobol_shim.c` offers each of them as `rm_cobol_<name>` with the same arguments, but with the system and the options BY REFERENCE (records `RM-SYSTEM` and `RM-OPTIONS` in the copybooks). Link the shim with your program: `cobc -x prog.cob cobol/shim/rm_cobol_shim.c -I capi/include libricemath_combustion_capi.a`. Result: the record of the library function (`RM-EQUILIBRIUM`, `RM-EQUILIBRIUM-DERIVATIVES`, `RM-FINITE-AREA-ROCKET`) or a COMP-2 for the sound speed. Error: a status other than 0. Limit: GnuCOBOL cannot write a C callback, so the thermo callbacks that `RM-SYS-THERMO` points to must come from a C helper of the caller. The test `cobol/test/check_functions.cob` calls each of the nine shim functions with an empty system and checks that a status comes back; the comparison with the reference tables is done in Fortran (`fortran/test/check_tables.f90`) and not yet in COBOL.

## falloff_rate_troe, falloff_rate_sri

`CALL "rm_combustion_falloff_rate_troe" USING BY VALUE K0 KINF M T A T3 T1 T2 HAS-T2 BY REFERENCE K RM-ERROR-DETAIL RETURNING STATUS-V` (all reals are COMP-2, HAS-T2 is BINARY-LONG: 1 when `t2` is given). `rm_combustion_falloff_rate_sri` takes `a b c d e` in place of `a t3 t1 t2 has-t2`. `k0` and `kinf` are rate constants, `m` is the third-body concentration, `t` is in K. Result: the rate constant `k` in the unit of `kinf`. Example: k0 1.5e3, kinf 2.0e6, m 40, t 1000 with Troe a 0.6, t3 100, t1 2000, t2 5000 gives 36687.3077. Error: InvalidInput for a k0 of 0 or a NaN. The test `cobol/test/check_falloff.cob` compares the seven Troe and SRI rows of `tests/data/falloff.tsv` at the relative bound 1e-13 of `tests/falloff.rs` and checks two invalid inputs.

## Functions that COBOL does not offer

Not in this language: `Nasa7::new`, `Nasa9::new`, `System::new`, `Options::validate`, `mixture_cp_r`, `mixture_h_r`, `mixture_s_r`, `temperature_from_enthalpy`, `temperature_from_entropy`, `reaction_h_r`, `reaction_ln_kp`, `mixture_u_r`, `flame_temperature_hp`, `flame_temperature_uv`, `explosion_pressure_ratio`, `flame_temperature_hp_loss`, `preheat_temperature_hp`, `equilibrium_tp`, `equilibrium_hp`, `equilibrium_sp`, `frozen_gamma`, `frozen_sound_speed`, `rocket_frozen`, `rocket_shifting`, `reaction_s_r`, `reaction_cp_r`, `reaction_ln_kc`.

The functions that take a callback (`RmCombustionThermo` with an `eval` function pointer) are not offered, because GnuCOBOL cannot write a C callback. `equilibrium_tp`, `equilibrium_hp`, `equilibrium_sp` and `rocket_shifting` take `RmCombustionSystem` by value and also need that callback. A C helper of the caller must build the thermo table; a shim for them is not written yet. `Nasa7::new`, `Nasa9::new`, `System::new` and `Options::validate` are Rust constructors that the C library does not have: fill the records of the copybooks instead.

## Examples

One example for each group of functions (shocks and detonation, nozzle, reactions, linear equations). The program `cobol/examples/function_examples.cob` runs it, and `cobol/run_tests.sh` compares its lines with the block below. Build it with `cobc -x -free -fstatic-call -I cobol/copybooks cobol/examples/function_examples.cob libricemath_combustion_capi.a -lm -ldl -lpthread`.

```text
normal shock, Mach behind: 0.5774
normal shock, pressure ratio: 4.5000
CJ detonation Mach: 3.9561
Mach from pressure ratio 4.5: 2.0000
area ratio at Mach 2: 1.6875
pressure ratio at Mach 2: 0.1278
Mach at area ratio 1.6875: 2.0000
characteristic velocity: 1355.1310
thrust coefficient: 1.4582
exhaust velocity: 1861.7691
reverse rate constant: 1.0000
rate of progress: 5.0000
solve dense, x1: 0.8000
solve dense, x2: 1.4000
```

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

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-combustion/blob/main/CHANGELOG.md) has the other languages.

- **Unreleased:** the COBOL copybooks and the shim bind the functions of the C library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
