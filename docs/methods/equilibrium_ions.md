# Methods: equilibrium_ions

## equilibrium_ions_work_len

Same value as `equilibrium_condensed_work_len(elements, species)`: `(e + s + 2)^2 + (e + s + 2) + 4 s`. The ion solve uses the same solver. No error.

## equilibrium_ions_tp

Calculates the equilibrium of an ideal gas with ions and an explicit electron at `t` (K) and `p_ratio`, with exact charge conservation: the element balances get one more row `sum_j q_j n_j = 0` (signed charges, cation positive).

Steps: check `charges` (one finite integer per species, at least one cation), check that `electron` indexes the only atomless species with charge -1, check that all other species have atoms; then call the shared solver with all species as gas and the charge row. The solver is the one described for `equilibrium_condensed_tp` with `e + 1` constraints and no condensed phases. Errors: `InvalidInput`, `OutOfRange`, `NoSolution`, `Singular`, `NoConvergence`. Coulomb corrections and dense plasmas are not included.

Source: NASA RP-1311 part 1, section 3.7, equation (3.12) (the charge constraint); read directly. The report uses the opposite sign convention for charge.
