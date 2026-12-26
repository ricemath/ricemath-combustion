# Methods: equilibrium_condensed

## equilibrium_condensed_work_len

Number of float values for `work`: `(e + s + 2)^2 + (e + s + 2) + 4 s`, with `e` elements and `s` species. It is the size of the largest matrix of the phase-selection system (`m = e + s + 2` rows), its right side, and four vectors of length `s` (`g`, `ln n`, steps, active flags). Plain integer arithmetic; the result must fit `usize`. No error.

## equilibrium_condensed_tp

Calculates the equilibrium of an ideal gas and pure condensed phases at temperature `t` (K) and pressure ratio `p_ratio`. It minimises the Gibbs energy `G/(R t) = sum_gas n_j (g_j + ln(n_j/N) + ln p) + sum_cond n_j g_j` under the element balances `A n = b`. Condensed activities are 1 and their volumes are zero.

Steps (as in the code): check the gas count and that every species has an atom; solve with a start of no condensed phases and a gas start (warm if the input `n` is positive, else `sum(b)/2` per gas species). Each iteration builds the matrix of the element rows, the gas-total row and one row for each condensed phase (active phases carry their atom counts and `g_j`, inactive ones a unit diagonal), solves it with `solve_dense`, forms the steps of `ln n_j` for gases and of `n_j` for condensed phases, and scales them by `lam = min(1, 2/size)`. A condensed amount that becomes negative is set to 0 and the phase is removed (the iteration continues). When the step size is within `options.tol` and the element balance is within `tol`, the phase test adds the inactive phase with the most negative reduced potential `g_j - sum_i a_ij pi_i` (below `-tol`) and iterates again; if none, the result is returned. Range: `t` in the common range of the species. Errors: `InvalidInput`, `OutOfRange`, `NoSolution` (disjoint ranges), `Singular`, `NoConvergence` after `options.max_iter`.

Source: NASA RP-1311 part 1, section 2.3 (reduced Gibbs equations) and section 3.4, equation (3.7) (the phase inclusion test); read directly.
