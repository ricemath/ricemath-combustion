# Methods: rocket_shifting

## rocket_shifting

Ideal expansion with the composition at chemical equilibrium at every pressure (shifting equilibrium). Inputs: `system`, `molar_mass` (kg/mol for each species), `h_r` (`H/R` of the reactants, mol K), `pc_ratio` (chamber pressure over the reference pressure), `pc_pe` (chamber over exit pressure), `options`, `n` (moles, in and out), `work`. Result: `Rocket` with `[t_c, t_throat, pt_pc, t_exit, exit velocity, area_ratio, cstar, cf, isp_vacuum]`.

Steps of the code, in order:
1. Checks: `"molar_mass"` (length = species, each finite and > 0), `"h_r"` finite, `"pc_ratio"` > 0, `"pc_pe"` finite and > 1, `options.validate()`, `"n"` length, `"work"` at least `equilibrium_work_len`.
2. Chamber: `equilibrium_hp(system, h_r, pc_ratio, ..)` gives `t_c` and the moles `n`. `H_c = mixture_h_r(n, t_c)`, `S_c = mixture_s_r(n, t_c, pc_ratio)`, `m = sum n_j M_j`.
3. State at a pressure `p` (relative to `p_c`): `equilibrium_sp(system, S_c, pc_ratio p, ..)` gives `T(p)`, `N(p)` and the moles; `H(p) = mixture_h_r`; `u(p) = sqrt(2 R (H_c - H(p))/m)`.
4. Throat: `p_t` maximizes `flux(p) = p u(p)/(N(p) T(p))`, found by `max_flux` of `rocket_frozen`. `1/pc_pe` must be below `p_t` (else `InvalidInput "pc_pe"`).
5. Exit state at `p_e = 1/pc_pe`; `cstar = N_t R T_t/(p_t m u_t)`, `area_ratio = (p_t u_t/(N_t T_t))/(p_e u_e/(N_e T_e))`, `cf = u_e/cstar`, `isp_vacuum = u_e + N_e R T_e/(m u_e)`.

Each equilibrium call starts from the moles of the call before; at the end `n` holds the exit composition. Errors: `InvalidInput` as listed, and those of `equilibrium_hp` and `equilibrium_sp` (`NoSolution`, `NoConvergence`, `OutOfRange`).

Gap: the relations are those of Sutton and Biblarz and of NASA RP-1311; only the report was read (equation (6.3) and section 6.3); Sutton and Biblarz was not, and no full derivation is written here. The velocity step is the energy equation `H_c - H = u^2 m/(2 R)` for a chamber at rest, with the entropy `S_c` held fixed; the throat rule is the maximum of mass flux per area.
