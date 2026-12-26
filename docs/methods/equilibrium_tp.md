# Methods: equilibrium_tp

## equilibrium_work_len

Number of float values for `work`: `(e + 1)(e + 2) + 2 s`: the `(e + 1)^2` Newton matrix, its `e + 1` right side, then `ln n_j` and `g_j` (`2 s`). Integer arithmetic; no error.

## equilibrium_tp

Calculates the moles of an ideal-gas mixture at temperature `t` (K) and `p_ratio` (pressure over the data pressure) that minimise `G/(R t) = sum_j n_j (g_j + ln(n_j/N) + ln p_ratio)` under the element balance `A n = b`.

Steps (the order of the code): check `t` on the common range of the species, `p_ratio`, options, `n` length, `work` length. Start from the input `n` when all values are finite and positive, else `ln n_j = ln(0.1/s)`. Each iteration: `mu_j = g_j + ln n_j - ln N + ln p`; build the `(e + 1)` matrix and right side; solve with `solve_dense`; `d_j = -mu_j + sum_i a_ij pi_i + dlnN`; step factor `lam = min(1, 2/big, lam2)`, where `big` is the largest relevant `|d_j|` or `5 |dlnN|` and `lam2` limits species that fall below the mole fraction `1e-8`; update `ln n_j` and `ln N`; stop after one more full step (`lam = 1`) with step size within `options.tol`. Error: `NoConvergence` after `options.max_iter`; `Singular` passes through.

Source: NASA RP-1311 part 1, section 2.3 and equations (3.1) to (3.4). The step-factor rule was written first from memory and was then compared with equations (3.1) to (3.3) of the report: it agrees (see PROVENANCE.md).
