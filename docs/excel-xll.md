# Excel XLL

## Which route

Use the [Office.js add-in](excel.md) on web, Mac and Windows where that add-in
is supported. Use the XLL on Windows desktop when no web server is wanted;
native calls can be faster on large sheets. No comparative benchmark is claimed.
Both routes register the same names, `COMBUSTION.<ID>`. Load only one route
in a workbook session to avoid name conflicts.

## Functions

Enter `=COMBUSTION.ID(arguments)` in Excel. Use your locale's argument separator.
The table names every registered UDF and the double-precision C function it calls.
The C boundary's pointer lengths, output pointers and optional detail argument
are supplied internally; Excel arguments appear in positional order below.

A range is read row by row. `thermo` uses one NASA7 species per row:
`t_low, t_mid, t_high, low[7], high[7]` (17 columns). Bounds are positive,
`t_low < t_mid < t_high`; coefficients are finite. Temperatures are in K and
must lie in every species interval; the lower interval wins at `t_mid`.
NASA9 records are supported by the Rust and wasm APIs but are not exposed by
these Excel range functions.

A `system` range has a first row with the element totals, padded to the width
of the species rows. Each following row contains the 17 NASA7 fields followed
by one count for each element. The number of elements is the row width minus
17; the first entries of the first row supply the totals. Element counts and
totals are finite and nonnegative; species and totals are nonempty.
`options` is one row `[tol, max_iter]`; `tol > 0` is finite, and `max_iter` is
an integer in 1..4294967295. `work` and `n` are supplied as cell ranges; results
spill into cells, leaving the input ranges unchanged. Keep the spill area free.
For equilibrium, allocate at least `EQUILIBRIUM_WORK_LEN(elements,species)`
workspace values. Positive finite `n` starts enable warm starts.

Values with `_r` are divided by `R = 8.31446261815324 J/(mol K)`:
heat capacities and entropies have units mol, enthalpies have units mol K,
for the caller's mole amounts. Pressure ratios are dimensionless and refer to
the pressure of the supplied species data unless chamber/exit is specified.

| Excel name | Arguments, units and ranges (in call order) | C function |
|---|---|---|
| `COMBUSTION.SOLVE_DENSE` | `n`: Matrix order, integer 1..4294967295, no unit.<br>`a`: Finite n by n matrix, no unit; read row by row.<br>`b`: Finite right side of length n, no unit; read row by row. | `rm_combustion_solve_dense` |
| `COMBUSTION.EQUILIBRIUM_CONDENSED_WORK_LEN` | `elements`, `species`: dimensionless integers 0..4294967295; returns floating workspace count. | `rm_combustion_equilibrium_condensed_work_len` |
| `COMBUSTION.EQUILIBRIUM_DERIVATIVES_WORK_LEN` | `elements`, `species`: dimensionless integers 0..4294967295; returns floating workspace count. | `rm_combustion_equilibrium_derivatives_work_len` |
| `COMBUSTION.EQUILIBRIUM_IONS_WORK_LEN` | `elements`, `species`: dimensionless integers 0..4294967295; returns floating workspace count. | `rm_combustion_equilibrium_ions_work_len` |
| `COMBUSTION.EQUILIBRIUM_NEWTON_WORK_LEN` | `elements`, `species`: dimensionless integers 0..4294967295; returns floating workspace count. | `rm_combustion_equilibrium_newton_work_len` |
| `COMBUSTION.VERSION` | No arguments; returns the loaded core library version as cell text. | `rm_combustion_version` |
| `COMBUSTION.EQUILIBRIUM_WORK_LEN` | `elements`: Element count, integer 0..4294967295, no unit.<br>`species`: Species count, integer 0..4294967295, no unit. | `rm_combustion_equilibrium_work_len` |
| `COMBUSTION.EQUILIBRIUM_TP` | `system`: First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.<br>`t`: Temperature in K, finite, positive, within every species range.<br>`p_ratio`: Pressure divided by data pressure, finite and positive, no unit.<br>`options`: One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.<br>`n`: Moles, one per species; positive finite starts are warm; read row by row.<br>`work`: Workspace, at least equilibrium_work_len values; read row by row. | `rm_combustion_equilibrium_tp` |
| `COMBUSTION.MIXTURE_CP_R` | `thermo`: One row per NASA7 species: t_low, t_mid, t_high (K), low[7], high[7] coefficients; ordered positive bounds.<br>`n`: Moles, one finite nonnegative value per species, positive sum; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `rm_combustion_mixture_cp_r` |
| `COMBUSTION.MIXTURE_H_R` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`n`: Moles, one finite nonnegative entry per species, positive sum; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `rm_combustion_mixture_h_r` |
| `COMBUSTION.MIXTURE_S_R` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`n`: Moles, one finite nonnegative entry per species, positive sum; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range.<br>`p_ratio`: Pressure divided by reference pressure, finite and positive, no unit. | `rm_combustion_mixture_s_r` |
| `COMBUSTION.TEMPERATURE_FROM_ENTHALPY` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`n`: Moles, one finite nonnegative entry per species, positive sum; read row by row.<br>`h_r`: Finite enthalpy H/R in mol K, reachable in the common species range. | `rm_combustion_temperature_from_enthalpy` |
| `COMBUSTION.TEMPERATURE_FROM_ENTROPY` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`n`: Moles, one finite nonnegative entry per species, positive sum; read row by row.<br>`s_r`: Finite entropy S/R in mol, reachable in the common species range.<br>`p_ratio`: Pressure divided by reference pressure, finite and positive, no unit. | `rm_combustion_temperature_from_entropy` |
| `COMBUSTION.MIXTURE_U_R` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`n`: Moles, one finite nonnegative entry per species, positive sum; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `rm_combustion_mixture_u_r` |
| `COMBUSTION.FLAME_TEMPERATURE_HP` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`reactants`: Reactant moles in species order, finite and nonnegative, positive sum; read row by row.<br>`t_reactants`: Reactant temperature in K, finite, positive, within the common species range.<br>`products`: Product moles in species order, finite and nonnegative, positive sum; read row by row. | `rm_combustion_flame_temperature_hp` |
| `COMBUSTION.FLAME_TEMPERATURE_UV` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`reactants`: Reactant moles in species order, finite and nonnegative, positive sum; read row by row.<br>`t_reactants`: Reactant temperature in K, finite, positive, within the common species range.<br>`products`: Product moles in species order, finite and nonnegative, positive sum; read row by row. | `rm_combustion_flame_temperature_uv` |
| `COMBUSTION.EXPLOSION_PRESSURE_RATIO` | `reactants`: Reactant moles in species order, finite and nonnegative, positive sum; read row by row.<br>`t_reactants`: Reactant temperature in K, finite and positive.<br>`products`: Product moles in species order, finite and nonnegative, positive sum; read row by row.<br>`t_products`: Product temperature in K, finite and positive. | `rm_combustion_explosion_pressure_ratio` |
| `COMBUSTION.FLAME_TEMPERATURE_HP_LOSS` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`reactants`: Reactant moles in species order, finite and nonnegative, positive sum; read row by row.<br>`t_reactants`: Reactant temperature in K, finite, positive, within the common species range.<br>`products`: Product moles in species order, finite and nonnegative, positive sum; read row by row.<br>`heat_loss_r`: Finite heat removed divided by R in mol K; negative adds heat. | `rm_combustion_flame_temperature_hp_loss` |
| `COMBUSTION.PREHEAT_TEMPERATURE_HP` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`reactants`: Reactant moles in species order, finite and nonnegative, positive sum; read row by row.<br>`products`: Product moles in species order, finite and nonnegative, positive sum; read row by row.<br>`t_flame`: Flame temperature in K, finite, positive, within every species range. | `rm_combustion_preheat_temperature_hp` |
| `COMBUSTION.CJ_DETONATION` | `gamma`: Heat capacity ratio, finite and greater than 1, no unit.<br>`q_rt`: Heat release q/(R_specific T1), finite and nonnegative, no unit. | `rm_combustion_cj_detonation` |
| `COMBUSTION.ELEMENT_TOTALS` | `formula`: Finite element counts, one row per element and column per species, no unit.<br>`n`: Finite nonnegative species moles, one per formula column; read row by row.<br>`b`: Nonempty element totals workspace in mol of atoms; read row by row. | `rm_combustion_element_totals` |
| `COMBUSTION.STOICHIOMETRIC_RATIO` | `valence`: Finite signed valences, one per element, no unit; read row by row.<br>`fuel`: Finite atoms per fuel unit, one per valence, positive valence sum; read row by row.<br>`oxidizer`: Finite atoms per oxidizer unit, one per valence, negative valence sum; read row by row. | `rm_combustion_stoichiometric_ratio` |
| `COMBUSTION.EQUIVALENCE_RATIO` | `valence`: Finite signed valences, one per element, no unit; read row by row.<br>`fuel`: Finite atoms per fuel unit, one per valence, positive valence sum; read row by row.<br>`oxidizer`: Finite atoms per oxidizer unit, one per valence, negative valence sum; read row by row.<br>`ratio`: Oxidizer units per fuel unit, same mole or mass basis, finite and positive. | `rm_combustion_equivalence_ratio` |
| `COMBUSTION.REACTION_H_R` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`nu`: Finite signed reaction coefficients, one per species, negative for reactants; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `rm_combustion_reaction_h_r` |
| `COMBUSTION.REACTION_LN_KP` | `thermo`: NASA7 rows: positive ordered bounds t_low, t_mid, t_high (K), then low[7], high[7].<br>`nu`: Finite signed reaction coefficients, one per species, negative for reactants; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `rm_combustion_reaction_ln_kp` |
| `COMBUSTION.EQUILIBRIUM_HP` | `system`: First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.<br>`h_r`: Finite enthalpy H/R in mol K, in the moles of system element totals.<br>`p_ratio`: Pressure divided by data pressure, finite and positive, no unit.<br>`options`: One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.<br>`n`: Moles, one per species; positive finite starts are warm; read row by row.<br>`work`: Workspace, at least equilibrium_work_len values; read row by row. | `rm_combustion_equilibrium_hp` |
| `COMBUSTION.EQUILIBRIUM_SP` | `system`: First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.<br>`s_r`: Finite entropy S/R in mol, in the moles of system element totals.<br>`p_ratio`: Pressure divided by data pressure, finite and positive, no unit.<br>`options`: One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.<br>`n`: Moles, one per species; positive finite starts are warm; read row by row.<br>`work`: Workspace, at least equilibrium_work_len values; read row by row. | `rm_combustion_equilibrium_sp` |
| `COMBUSTION.REACTION_S_R` | `thermo`: NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].<br>`nu`: Finite signed coefficients, one per species; negative for reactants; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `rm_combustion_reaction_s_r` |
| `COMBUSTION.REACTION_CP_R` | `thermo`: NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].<br>`nu`: Finite signed coefficients, one per species; negative for reactants; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `rm_combustion_reaction_cp_r` |
| `COMBUSTION.REACTION_LN_KC` | `thermo`: NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].<br>`nu`: Finite signed coefficients, one per species; negative for reactants; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range.<br>`p_ref`: Finite positive species reference pressure in Pa. | `rm_combustion_reaction_ln_kc` |
| `COMBUSTION.ARRHENIUS_RATE` | `a`: Finite positive prefactor; rate units divided by K^b.<br>`b`: Finite temperature exponent, no unit.<br>`ea_r`: Finite activation energy divided by R in K.<br>`t`: Finite positive temperature in K. | `rm_combustion_arrhenius_rate` |
| `COMBUSTION.FALLOFF_RATE_LINDEMANN` | `k0`: Finite nonnegative low-pressure limit rate constant.<br>`kinf`: Finite positive high-pressure limit rate constant.<br>`m`: Finite nonnegative third-body concentration in units consistent with k0 and kinf. | `rm_combustion_falloff_rate_lindemann` |
| `COMBUSTION.FALLOFF_RATE_TROE` | `k0`: Finite nonnegative low-pressure limit rate constant.<br>`kinf`: Finite positive high-pressure limit rate constant.<br>`m`: Finite nonnegative third-body concentration in units consistent with k0 and kinf.<br>`t`: Finite positive temperature in K.<br>`a`: Broadening parameter.<br>`t3`: Broadening parameter.<br>`t1`: Broadening parameter.<br>`t2`: Broadening parameter.<br>`has_t2`: 1 reads t2; 0 ignores it. | `rm_combustion_falloff_rate_troe` |
| `COMBUSTION.FALLOFF_RATE_SRI` | `k0`: Finite nonnegative low-pressure limit rate constant.<br>`kinf`: Finite positive high-pressure limit rate constant.<br>`m`: Finite nonnegative third-body concentration in units consistent with k0 and kinf.<br>`t`: Finite positive temperature in K.<br>`a`: Broadening parameter.<br>`b`: Broadening parameter.<br>`c`: Broadening parameter.<br>`d`: Broadening parameter.<br>`e`: Broadening parameter. | `rm_combustion_falloff_rate_sri` |
| `COMBUSTION.REVERSE_RATE_CONSTANT` | `kf`: Finite nonnegative forward rate constant, reaction-dependent units.<br>`ln_kc`: Finite logarithm of Kc in concentration units, no unit. | `rm_combustion_reverse_rate_constant` |
| `COMBUSTION.RATE_OF_PROGRESS` | `kf`: Finite nonnegative forward constant, units consistent with conc and nu.<br>`kr`: Finite nonnegative reverse constant, units consistent with conc and nu.<br>`conc`: Finite nonnegative concentrations in a consistent concentration unit; read row by row.<br>`nu`: Finite signed coefficients, one per concentration, negative for reactants; read row by row. | `rm_combustion_rate_of_progress` |
| `COMBUSTION.FROZEN_GAMMA` | `thermo`: NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].<br>`n`: Finite nonnegative moles, one per species, positive finite sum; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `rm_combustion_frozen_gamma` |
| `COMBUSTION.FROZEN_SOUND_SPEED` | `thermo`: NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].<br>`n`: Finite nonnegative moles, one per species, positive finite sum; read row by row.<br>`molar_mass`: Finite positive molar masses in kg/mol, one per species; read row by row.<br>`t`: Temperature in K, finite, positive, within every species range. | `rm_combustion_frozen_sound_speed` |
| `COMBUSTION.ROCKET_FROZEN` | `thermo`: NASA7 rows: positive ordered t_low, t_mid, t_high (K), then low[7], high[7].<br>`n`: Finite nonnegative moles, one per species, positive finite sum; read row by row.<br>`molar_mass`: Finite positive molar masses in kg/mol, one per species; read row by row.<br>`t_c`: Finite positive chamber temperature in K. Within every species range.<br>`pc_pe`: Finite chamber/exit pressure ratio greater than 1, exit below throat, no unit. | `rm_combustion_rocket_frozen` |
| `COMBUSTION.CHARACTERISTIC_VELOCITY` | `gamma`: Finite heat capacity ratio greater than 1, no unit.<br>`r_specific`: Finite positive specific gas constant in J/(kg K).<br>`t_c`: Finite positive chamber temperature in K. | `rm_combustion_characteristic_velocity` |
| `COMBUSTION.THRUST_COEFFICIENT` | `gamma`: Finite heat capacity ratio greater than 1, no unit.<br>`pe_pc`: Exit/chamber pressure ratio in (0, 1], finite, no unit.<br>`ambient_pc`: Finite nonnegative ambient/chamber pressure ratio, no unit.<br>`area_ratio`: Finite exit/throat area ratio at least 1, no unit. | `rm_combustion_thrust_coefficient` |
| `COMBUSTION.EXHAUST_VELOCITY` | `gamma`: Finite heat capacity ratio greater than 1, no unit.<br>`r_specific`: Finite positive specific gas constant in J/(kg K).<br>`t_c`: Finite positive chamber temperature in K.<br>`pe_pc`: Exit/chamber pressure ratio in (0, 1], finite, no unit. | `rm_combustion_exhaust_velocity` |
| `COMBUSTION.AREA_RATIO_FROM_MACH` | `gamma`: Finite heat capacity ratio greater than 1, no unit.<br>`mach`: Finite Mach number greater than 0, no unit. | `rm_combustion_area_ratio_from_mach` |
| `COMBUSTION.PRESSURE_RATIO_FROM_MACH` | `gamma`: Finite heat capacity ratio greater than 1, no unit.<br>`mach`: Finite Mach number greater than 0, no unit. | `rm_combustion_pressure_ratio_from_mach` |
| `COMBUSTION.NORMAL_SHOCK` | `gamma`: Finite heat capacity ratio greater than 1, no unit.<br>`mach`: Finite Mach number at least 1, no unit. | `rm_combustion_normal_shock` |
| `COMBUSTION.MACH_FROM_AREA_RATIO` | `gamma`: Finite heat capacity ratio greater than 1, no unit.<br>`area_ratio`: Finite area/throat area ratio at least 1, no unit.<br>`supersonic`: 1 selects the supersonic branch; 0 selects subsonic, no unit. | `rm_combustion_mach_from_area_ratio` |
| `COMBUSTION.MACH_FROM_SHOCK_PRESSURE_RATIO` | `gamma`: Finite heat capacity ratio greater than 1, no unit.<br>`p2_p1`: Finite downstream/upstream pressure ratio at least 1, no unit. | `rm_combustion_mach_from_shock_pressure_ratio` |
| `COMBUSTION.ROCKET_SHIFTING` | `system`: First row: element totals (mol), padded; species rows: NASA7's 17 fields then finite element counts; nonempty species and totals.<br>`molar_mass`: Finite positive molar masses in kg/mol, one per species; read row by row.<br>`h_r`: Finite reactant enthalpy H/R in mol K, reachable in the common species range.<br>`pc_ratio`: Finite positive chamber/reference pressure ratio, no unit.<br>`pc_pe`: Finite chamber/exit pressure ratio greater than 1, exit below throat, no unit.<br>`options`: One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.<br>`n`: Moles workspace, one per species; positive finite starts are warm; read row by row.<br>`work`: Workspace of at least equilibrium_work_len values; read row by row. | `rm_combustion_rocket_shifting` |
| `COMBUSTION.EQUILIBRIUM_NEWTON_TP` | `system`: First row: element totals (mol), padded; remaining rows: NASA7's 17 fields then element counts per species.<br>`t`: Temperature in K, finite, positive, within every species range.<br>`p_ratio`: Pressure divided by data pressure, finite and positive, no unit.<br>`options`: One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.<br>`n`: Moles, one per species; positive finite starts are warm; read row by row.<br>`work`: Workspace, at least equilibrium_work_len values; read row by row. | `rm_combustion_equilibrium_newton_tp` |
| `COMBUSTION.EQUILIBRIUM_NEWTON_HP` | `system`: As for EQUILIBRIUM_TP.<br>`h_r`: Finite enthalpy H/R in mol K, in the moles of system element totals.<br>`p_ratio`: Pressure divided by data pressure, finite and positive, no unit.<br>`t_start`: Start temperature in K, finite and positive.<br>`options`: One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.<br>`n`: Moles, one per species; read row by row.<br>`work`: Workspace, at least equilibrium_work_len values; read row by row. | `rm_combustion_equilibrium_newton_hp` |
| `COMBUSTION.EQUILIBRIUM_NEWTON_SP` | `system`: As for EQUILIBRIUM_TP.<br>`s_r`: Finite entropy S/R in mol, in the moles of system element totals.<br>`p_ratio`: Pressure divided by data pressure, finite and positive, no unit.<br>`t_start`: Start temperature in K, finite and positive.<br>`options`: One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.<br>`n`: Moles, one per species; read row by row.<br>`work`: Workspace, at least equilibrium_work_len values; read row by row. | `rm_combustion_equilibrium_newton_sp` |
| `COMBUSTION.EQUILIBRIUM_DERIVATIVES` | `system`: As for EQUILIBRIUM_TP.<br>`t`: Temperature in K, finite, positive, within every species range.<br>`p_ratio`: Pressure divided by data pressure, finite and positive, no unit.<br>`options`: One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.<br>`n`: Moles, one per species; read row by row.<br>`work`: Workspace, at least equilibrium_work_len values; read row by row. | `rm_combustion_equilibrium_derivatives` |
| `COMBUSTION.EQUILIBRIUM_SOUND_SPEED` | `system`: As for EQUILIBRIUM_TP.<br>`t`: Temperature in K, finite and positive.<br>`p_ratio`: Pressure divided by data pressure, finite and positive, no unit.<br>`molar_mass`: Finite positive molar masses in kg/mol, one per species; read row by row.<br>`options`: One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.<br>`n`: Moles, one per species; read row by row.<br>`work`: Workspace, at least equilibrium_work_len values; read row by row. | `rm_combustion_equilibrium_sound_speed` |
| `COMBUSTION.EQUILIBRIUM_CONDENSED_TP` | `system`: As for EQUILIBRIUM_TP; gas species come first, condensed species after them.<br>`gas_species`: Count of gas species, integer, no unit.<br>`t`: Temperature in K, finite and positive.<br>`p_ratio`: Pressure divided by data pressure, finite and positive, no unit.<br>`options`: One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.<br>`n`: Moles, one per species; read row by row.<br>`work`: Workspace; read row by row. | `rm_combustion_equilibrium_condensed_tp` |
| `COMBUSTION.EQUILIBRIUM_IONS_TP` | `system`: As for EQUILIBRIUM_TP.<br>`charges`: Finite charge per species in elementary charges; read row by row.<br>`electron`: Index of the electron species, integer, no unit.<br>`t`: Temperature in K, finite and positive.<br>`p_ratio`: Pressure divided by data pressure, finite and positive, no unit.<br>`options`: One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.<br>`n`: Moles, one per species; read row by row.<br>`work`: Workspace; read row by row. | `rm_combustion_equilibrium_ions_tp` |
| `COMBUSTION.REFLECTED_SHOCK` | `gamma`: Heat capacity ratio, finite and greater than 1, no unit.<br>`mach`: Incident shock Mach number, finite and greater than 1, no unit. | `rm_combustion_reflected_shock` |
| `COMBUSTION.ROCKET_FINITE_AREA` | `system`: First row: element totals (mol), padded; species rows: NASA7's 17 fields then finite element counts.<br>`molar_mass`: Finite positive molar masses in kg/mol, one per species; read row by row.<br>`h_r`: Finite reactant enthalpy H/R in mol K.<br>`pinj_ratio`: Finite positive injector/reference pressure ratio, no unit.<br>`pinj_pe`: Finite injector/exit pressure ratio, no unit.<br>`ac_at`: Finite combustor/throat area ratio, no unit.<br>`n_injector`, `n_combustor`, `n_exit`: Moles per species at each station; read row by row.<br>`work`: Workspace of at least equilibrium_work_len values; read row by row. | `rm_combustion_rocket_finite_area` |
| `COMBUSTION.ROCKET_FINITE_AREA_WITH_OPTIONS` | `system`, `molar_mass`, `h_r`, `pinj_ratio`, `pinj_pe`, `ac_at`: As for ROCKET_FINITE_AREA.<br>`options`: One row: positive finite tolerance, integer max_iter 1..4294967295, no unit.<br>`n_injector`, `n_combustor`, `n_exit`: Moles per species at each station; read row by row.<br>`work`: Workspace of at least equilibrium_work_len values; read row by row. | `rm_combustion_rocket_finite_area_with_options` |

Scalar functions return one number. Range functions return one horizontal row:

- `SOLVE_DENSE`: eliminated matrix row by row, then the solution vector.
- `ELEMENT_TOTALS`: element totals in mol of atoms.
- `EQUILIBRIUM_TP`, `EQUILIBRIUM_HP`, `EQUILIBRIUM_SP`: temperature (K),
  total moles (mol), iteration count, species moles, workspace.
- `CJ_DETONATION`: Mach number, pressure ratio, density ratio, temperature ratio.
- `NORMAL_SHOCK`: downstream Mach number, pressure ratio, density ratio,
  temperature ratio, stagnation pressure ratio.
- `ROCKET_FROZEN`: chamber temperature (K), throat temperature (K),
  throat/chamber pressure ratio, exit temperature (K), exit velocity (m/s),
  area ratio, characteristic velocity (m/s), thrust coefficient,
  vacuum specific impulse expressed as velocity (m/s).
- `ROCKET_SHIFTING`: the same rocket fields, then species moles and workspace.
- `EQUILIBRIUM_NEWTON_TP`, `EQUILIBRIUM_NEWTON_HP`, `EQUILIBRIUM_NEWTON_SP`: the
  same fields as `EQUILIBRIUM_TP`.
- `EQUILIBRIUM_DERIVATIVES`: temperature (K), total moles (mol), iteration
  count, cp/R, cv/R, dlnv/dlnt, dlnv/dlnp, gamma, isentropic gamma, species
  moles, workspace.
- `EQUILIBRIUM_SOUND_SPEED`: sound speed in m/s.
- `EQUILIBRIUM_CONDENSED_TP`, `EQUILIBRIUM_IONS_TP`: the same fields as
  `EQUILIBRIUM_TP`.
- `REFLECTED_SHOCK`: Mach number, pressure ratio, density ratio, temperature ratio.
- `ROCKET_FINITE_AREA`, `ROCKET_FINITE_AREA_WITH_OPTIONS`: injector and
  combustor states (t, p ratio, velocity, total moles), infinite-area pressure
  ratio, the rocket fields, then the three mole ranges and workspace.

Other output units follow the function: temperatures in K, sound speed and
rocket velocities in m/s, gamma, Mach, equilibrium logarithms and pressure/area
ratios dimensionless, and rates in the units chosen for the inputs.
`REACTION_CP_R` and `REACTION_S_R` are per stoichiometric reaction, divided by R;
`REACTION_H_R` is reaction enthalpy divided by R. `RATE_OF_PROGRESS` returns
concentration per time for consistent rate constants and concentration units.

The branch enum for `MACH_FROM_AREA_RATIO` is numeric: 0 = subsonic,
1 = supersonic; other numbers are invalid. There is no species-kind argument:
only NASA7 rows are accepted. Internally the C thermodynamic callback uses
0 = cp/R, 1 = h/(RT), 2 = s/R, 3 = g/(RT).
Each input range and each output row is limited to 32768 cells; at most 1024
species are accepted. Result rows include workspace where shown and must fit
that same cell limit. Input ranges are copied, so output spills do not mutate them.

## Numbers with an uncertainty

Each function in the table below has a twin with `_U` at the end. The twin takes the inputs of
the plain function in the same order, then one standard deviation for each input in the same
order. Existing formulas do not change: the plain function keeps its name, its arguments and its
result. The same name cannot work for both calls, because a cell holds one number.

The `_U` result has 3 columns for each output: the value, the standard deviation (in the unit of
the value) and a note. A function with many outputs gives one row for each output, in the order of
the plain function. The value has the same bits as the plain result. A standard deviation of 0 or
an empty cell is an exact input. The note is empty, or it is `near_limit: <input>` when the input
plus or minus 2 standard deviations leaves its range. An output that is not available has `#N/A`
in its first two cells and the reason in its note. A standard deviation that is negative,
infinite or not a number gives `#NUM!`. As in the rest of this XLL, an error cell carries no
detail text.

```text
=COMBUSTION.ARRHENIUS_RATE(1e10, 0.5, 8000, 1000)               106082597.404
=COMBUSTION.ARRHENIUS_RATE_U(1e10, 0.5, 8000, 1000, 0, 0, 0, 10) 106082597.404, 9017020.77932, (empty)
```

| Excel name | Arguments, units and ranges (in call order) | C function |
|---|---|---|
| `COMBUSTION.ARRHENIUS_RATE_U` | inputs: `a`, `b`, `ea_r`, `t`; then standard deviations: `s_a`, `s_b`, `s_ea_r`, `s_t`. Same units as the plain function; an empty std_dev cell is 0. | `rm_combustion_arrhenius_rate_u` |
| `COMBUSTION.REVERSE_RATE_CONSTANT_U` | inputs: `kf`, `ln_kc`; then standard deviations: `s_kf`, `s_ln_kc`. Same units as the plain function; an empty std_dev cell is 0. | `rm_combustion_reverse_rate_constant_u` |
| `COMBUSTION.FALLOFF_RATE_LINDEMANN_U` | inputs: `k0`, `kinf`, `m`; then standard deviations: `s_k0`, `s_kinf`, `s_m`. Same units as the plain function; an empty std_dev cell is 0. | `rm_combustion_falloff_rate_lindemann_u` |
| `COMBUSTION.CHARACTERISTIC_VELOCITY_U` | inputs: `gamma`, `r_specific`, `t_c`; then standard deviations: `s_gamma`, `s_r_specific`, `s_t_c`. Same units as the plain function; an empty std_dev cell is 0. | `rm_combustion_characteristic_velocity_u` |
| `COMBUSTION.THRUST_COEFFICIENT_U` | inputs: `gamma`, `pe_pc`, `pa_pc`, `area_ratio`; then standard deviations: `s_gamma`, `s_pe_pc`, `s_pa_pc`, `s_area_ratio`. Same units as the plain function; an empty std_dev cell is 0. | `rm_combustion_thrust_coefficient_u` |
| `COMBUSTION.EXHAUST_VELOCITY_U` | inputs: `gamma`, `r_specific`, `t_c`, `pe_pc`; then standard deviations: `s_gamma`, `s_r_specific`, `s_t_c`, `s_pe_pc`. Same units as the plain function; an empty std_dev cell is 0. | `rm_combustion_exhaust_velocity_u` |
| `COMBUSTION.AREA_RATIO_FROM_MACH_U` | inputs: `gamma`, `mach`; then standard deviations: `s_gamma`, `s_mach`. Same units as the plain function; an empty std_dev cell is 0. | `rm_combustion_area_ratio_from_mach_u` |
| `COMBUSTION.PRESSURE_RATIO_FROM_MACH_U` | inputs: `gamma`, `mach`; then standard deviations: `s_gamma`, `s_mach`. Same units as the plain function; an empty std_dev cell is 0. | `rm_combustion_pressure_ratio_from_mach_u` |
| `COMBUSTION.MACH_FROM_AREA_RATIO_U` | inputs: `gamma`, `area_ratio`, `supersonic` (0 or 1); then standard deviations: `s_gamma`, `s_area_ratio`. Same units as the plain function; an empty std_dev cell is 0. | `rm_combustion_mach_from_area_ratio_u` |
| `COMBUSTION.MACH_FROM_SHOCK_PRESSURE_RATIO_U` | inputs: `gamma`, `p2_p1`; then standard deviations: `s_gamma`, `s_p2_p1`. Same units as the plain function; an empty std_dev cell is 0. | `rm_combustion_mach_from_shock_pressure_ratio_u` |
| `COMBUSTION.CJ_DETONATION_U` | inputs: `gamma`, `q_rt`; then standard deviations: `s_gamma`, `s_q_rt`. Same units as the plain function; an empty std_dev cell is 0. | `rm_combustion_cj_detonation_u` |
| `COMBUSTION.REFLECTED_SHOCK_U` | inputs: `gamma`, `mach`; then standard deviations: `s_gamma`, `s_mach`. Same units as the plain function; an empty std_dev cell is 0. | `rm_combustion_reflected_shock_u` |
| `COMBUSTION.NORMAL_SHOCK_U` | inputs: `gamma`, `mach`; then standard deviations: `s_gamma`, `s_mach`. Same units as the plain function; an empty std_dev cell is 0. | `rm_combustion_normal_shock_u` |

`FALLOFF_RATE_TROE` and `FALLOFF_RATE_SRI` have no `_U` twin: the library has no uncertain form
of them yet. A function that Excel does not have today is not in this list.

## Errors

| XLL or C error | Excel result |
|---|---|
| Invalid input, malformed range, invalid integer or branch, capacity exceeded | `#NUM!` |
| No solution | `#NUM!` |
| Temperature out of range | `#VALUE!` |
| No convergence, singular matrix, other C errors | `#VALUE!` |

The XLL maps the C error's low-byte kind to an Excel error cell. It does not
attach C error detail to the cell. In particular, its out-of-range mapping
is `#VALUE!`; consult the species temperature bounds when this occurs.

## Build

Run from the repository root on a host with mingw-w64 and the Rust target
`x86_64-pc-windows-gnu`.

Build the C static library, cross-build the XLL and the console harness. The output is `target/xll/ricemath_combustion.xll`, with
`target/xll/harness.exe` beside it. The Rust library build command is:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release \
  --target x86_64-pc-windows-gnu -p ricemath-combustion-capi
```

Link `excel-xll/src/xll.c` as a shared library with
`x86_64-w64-mingw32-gcc -static-libgcc -shared` and the static C library at
`target/x86_64-pc-windows-gnu/release/libricemath_combustion_capi.a`.
It obtains native system libraries with `cargo rustc --crate-type staticlib --
--print native-static-libs`; use those reported libraries when linking manually.
There is no signing step or certificate placeholder in the build.

## Install

The XLL supports **64-bit Excel for Windows only**. It is not signed and not
published. The add-in is never code-signed. The caller
supplies species coefficients and composition; no species database is included.
Calculations use double precision through the C library and Rust core.

Do these steps by hand on your computer. The add-in is never signed.
Windows SmartScreen or Excel may warn about an unsigned add-in.

1. Copy `ricemath_combustion.xll` to a trusted folder on the Windows computer.
2. Before adding a downloaded file, right-click that XLL, select **Properties**,
   tick **Unblock**, then select **Apply** and **OK**. If Unblock is absent,
   Windows has no download block flag on that copy.
3. In 64-bit Excel, select **File > Options > Add-ins**. In **Manage**, select
   **Excel Add-ins**, then **Go > Browse**. Select the XLL and enable its entry.
4. Enter a formula from the example below. Keep the XLL in that folder for later
   Excel sessions. To unload it, clear its entry in the Excel Add-ins dialog.

Unblock clears the file's download flag; it does not sign the add-in or bypass
an organization's policy. You must resolve policy restrictions before
loading it. No web server or Office.js manifest is required for this route.

## The declarations

`excel-xll/src/xll_abi.h` contains original interoperability declarations written
from facts in the public Excel C API reference. No Microsoft SDK file is in the
tree or fetched by the build. The declarations use the repository's
MIT OR Apache-2.0 licence; they are not copied SDK text. Public-reference use
is recorded in [PROVENANCE.md](../PROVENANCE.md).

Compile-time size checks require 8-byte pointers, a 24-byte offset for the
`XLOPER12` type tag, and a total size of 32 bytes. These checks pin the Win64
layout used by Excel callbacks. The console harness supplies the callbacks and
checks all 40 registrations without installing Excel.

## Example

`docs_example` in `excel-xll/tests/docs.c` prints three exported UDF results
from equilibrium workspace sizing, reaction kinetics and constant-gamma flow,
then one invalid-gamma `#NUM!` result. Numbers use `%.12g` (12 significant digits,
with trailing zeros omitted). Enter the expressions below with a leading `=`
in Excel; the harness calls the same XLL exports directly.

<!-- expected output of the XLL harness example -->
```text
COMBUSTION.EQUILIBRIUM_WORK_LEN(1,1) = 8
COMBUSTION.ARRHENIUS_RATE(2,0,0,300) = 2
COMBUSTION.AREA_RATIO_FROM_MACH(1.4,2) = 1.6875
COMBUSTION.AREA_RATIO_FROM_MACH(1,2) = #NUM!
```

## Technical notes

Run from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The gate's four XLL steps build the C static library, cross-build the XLL and
console harness, lint the C, and run the harness under Wine. Missing optional
tools cause explicit skips; `GATE GREEN` alone does not prove skipped steps ran.

### Lint and tests

The gate uses these GCC flags for the XLL and harness:

```text
-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror
-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes
-Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef
-Wnull-dereference -Wdouble-promotion -Wvla
-Icapi/include -Iexcel-xll/src
```

`clang-tidy` uses `excel-xll/.clang-tidy`, warnings as errors and the mingw
Win64 target. `cppcheck` uses `--platform=win64`, `--std=c11`, inline suppressions,
`--enable=warning,style,performance,portability` and `--error-exitcode=1`.
Exceptions use `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`.

The harness replays the generated fixtures through exported UDFs, checks errors,
registration and coercion, and checks this document through
`excel-xll/tests/docs.c`, compiled separately and linked with `harness.c`.
The documentation check requires one function-table row for every registered ID, rejects unresolved placeholders,
and compares the example block line by line. A changed example fails and prints
the first differing document line and the XLL result.

After building, the gate's replay and Wine commands are:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet \
  -p ricemath-combustion-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all \
  WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_combustion.xll \
  target/xll/fixture_results.tsv tests/fixtures
```

The Wine prefix is isolated in `target/xll/wine`. The DLL overrides disable
Mono and HTML components; the harness needs neither. Paths are relative to the
repository root, including `docs/excel-xll.md`. Wine checks do not exercise the
actual Excel UI; installation remains a step you do by hand.
