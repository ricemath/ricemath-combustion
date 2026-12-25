# Methods: equilibrium_newton

## equilibrium_newton_work_len

Number of float values for `work`: `(e + 2)^2 + (e + 2) + 2 s`: the matrix with the extra temperature row and column, its right side, and `ln n_j` and `g_j`. Integer arithmetic; no error.

## equilibrium_newton_tp

Calculates the equilibrium at `t` and `p_ratio` with the temperature in the same Newton system. The unknowns are the element potentials `pi_i`, `d ln N` and `d ln t`; the matrix has `e + 2` rows. For this function the temperature row is `d ln t = 0`, so the answer is the same as `equilibrium_tp`. Step control is that of `equilibrium_tp` with `5 |d ln t|` added to the bound of the largest step. Errors in order: `t` and common range, `p_ratio`, options, `n`, `work`; then `Singular`, `NoConvergence`.

Source: NASA RP-1311 part 1, section 2.4 (linearised conditions with `d ln t`); read directly.

## equilibrium_newton_hp

As `equilibrium_newton_tp` but the state row is the assigned enthalpy `h_r` (`H/R`) at `p_ratio`; the start temperature is a given value and `d ln t` is solved. The temperature column of each row is its coefficient times `h_j`; the state row adds the frozen heat capacity on its diagonal. A temperature step is at most 0.4 per iteration. Errors: `"t_start"`, `"h_r"` finite, `"p_ratio"`, options, `n`, `work`; `Singular`, `NoConvergence`.

Source: NASA RP-1311 part 1, section 2.4; read directly.

## equilibrium_newton_sp

As `equilibrium_newton_hp` with an assigned entropy `s_r` (`S/R`, with the mixing term) in the state row. Errors as for `equilibrium_newton_hp` with `"s_r"`.

Source: NASA RP-1311 part 1, section 2.4; read directly.
