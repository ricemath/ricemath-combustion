# Methods: equilibrium_derivatives

## equilibrium_derivatives_work_len

Number of float values for `work`: `2 (e + 1)^2 + 2 (e + 1) + 2 s`: two copies of the `(e + 1)` square matrix, two right sides, and the `2 s` values that `equilibrium_tp` needs. Integer arithmetic; no error.

## equilibrium_derivatives

Calculates, after `equilibrium_tp` converged at `t` and `p_ratio`, the equilibrium heat capacities and the volume derivatives of the gas mixture (per the moles of `b`, in units of `R`).

Steps: check `work` length; call `equilibrium_tp`. Build the `(e + 1)` matrix `M[k][i] = sum_j a_kj a_ij n_j` (last row and column use 1 for the mole-sum row, and `M[e][e] = sum n_j - N`). Two right sides: for `ln t`, `-sum_j a_kj n_j h_j` (the last row `-sum n_j h_j`); for `ln p`, `sum_j a_kj n_j`. Solve both with `solve_dense` (the matrix is copied for the second solve). Then `dlnN_t`, `dlnN_p` are the last entries, and
`cp/R = sum n_j cp_j + sum n_j h_j (dlnN_t + sum_i a_ij pi_i + h_j)`,
`(d ln V/d ln t)_p = 1 + dlnN_t`, `(d ln V/d ln p)_t = dlnN_p - 1`,
`cv/R = cp/R + N (d ln V/d ln t)^2 / (d ln V/d ln p)`, `gamma = cp/cv`, `gamma_s = -gamma / (d ln V/d ln p)_t`.
Range and errors: those of `equilibrium_tp`; `Singular` when a matrix is singular; short `work` is `InvalidInput`. Gas phase only.

Source: NASA RP-1311 part 1, equations 2.49a to 2.49c, 2.50, 2.70 to 2.74; read directly.

## equilibrium_sound_speed

Calculates the equilibrium speed of sound `a = sqrt(gamma_s N R t / m)` in m/s, with `m = sum n_j M_j` (kg, `M_j` in kg/mol) and `N` the total moles. Steps: check `molar_mass` (length, each finite and > 0); call `equilibrium_derivatives`; form `m` from the final `n`; return the root. Errors: `InvalidInput "molar_mass"` first, then those of `equilibrium_derivatives`.

Source: NASA RP-1311 part 1, equation 2.74; read directly.
