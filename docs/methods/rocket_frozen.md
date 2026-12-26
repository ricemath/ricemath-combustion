# Methods: rocket_frozen

## frozen_gamma

`gamma = Cp/(Cp - N)` with `Cp/R = mixture_cp_r(n, t)` and `N = sum n_j`. Derivation: for an ideal gas `cp - cv = R` per mole, so `Cv/R = Cp/R - N` for the mixture and `gamma = Cp/Cv`. Errors: those of `mixture_cp_r` (`"n"`, `"t"`).

## frozen_sound_speed

`a = sqrt(gamma N R t / m)`, `m = sum n_j M_j` (`M_j` in kg/mol), in m/s. Derivation: for an ideal gas at fixed composition `a^2 = (dp/d rho)_s = gamma p/rho`, and `p/rho = R_specific t = N R t/m`. Errors: those of `frozen_gamma`, then `"molar_mass"` (length, each finite and > 0).

## rocket_frozen

Ideal frozen-composition expansion from a chamber at rest at `t_c` through the throat to the exit pressure `p_c/pc_pe`. Steps: `H_c = mixture_h_r(n, t_c)`, `S_c = mixture_s_r(n, t_c, 1)`; for a pressure `p` (relative to `p_c`) `T(p) = temperature_from_entropy(n, S_c, p)`, `u(p) = sqrt(2 R (H_c - H(p))/m)`, `flux(p) = p u/(N T)`; the throat pressure `p_t` is the maximum of the flux, found by golden-section search on `[0.25, 0.95]` (stop at `hi - lo <= sqrt(eps) hi`); `1/pc_pe` must be below `p_t`; then `cstar = N R T_t/(p_t m u_t)`, `area_ratio = (p_t u_t/T_t)/(p_e u_e/T_e)`, `cf = u_e/cstar`, `isp_vacuum = u_e + N R T_e/(m u_e)`. Checks in order: `n`, `molar_mass`, `t_c` (common range), `pc_pe` finite and > 1.

Gap: the relations are those of Sutton and Biblarz and of NASA RP-1311; only the report was read (equation (6.3) and section 6.5); Sutton and Biblarz was not, and no full derivation is written here.
