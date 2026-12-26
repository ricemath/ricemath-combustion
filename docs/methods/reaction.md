# Methods: reaction

Species lists are those of `thermo`; `nu` has one finite signed coefficient per species (reactants negative). Every species function is called at `t` in order, also for `nu_j = 0`, so a bad `t` is always reported (`InvalidInput "t"`, `OutOfRange "t"`); `InvalidInput "nu"` for a wrong length or a nonfinite entry comes first.

## element_totals

`b_i = sum_j formula[i*s + j] n_j`, `s = n.len()`, the sum over `j` in order. Definition: the atoms of each element in the mixture. Checks in order: `b` not empty; `n` finite and >= 0 and `n.len() * b.len() = formula.len()`; `formula` finite.

## stoichiometric_ratio

`vf = sum valence_i fuel_i`, `vo = sum valence_i oxidizer_i`, result `-vf/vo` (oxidizer units per fuel unit). Checks: lengths of `fuel` and `oxidizer` against `valence`; finiteness of `valence`, `fuel`, `oxidizer`; `NoSolution` when `vf <= 0` or `vo >= 0`. Source: NASA RP-1311 part 1, chapter 9, equations (9.14) to (9.18) (chemical ratio r = 1 at the stoichiometric point). The report has V+ and V- for each element; the code has one signed valence.

## equivalence_ratio

The same checks, then `ratio` finite and > 0; result `stoichiometric_ratio / ratio`. Source: NASA RP-1311 part 1, equation (9.19), `phi = (f/a)/(f/a)_stoich`.

## reaction_h_r

`t sum_j nu_j h_rt_j(t)` in K. Definition: the enthalpy change of a reaction is the signed sum of the species enthalpies.

## reaction_s_r

`sum_j nu_j s_r_j(t)`. Definition: the signed sum of the species entropies divided by `R`.

## reaction_cp_r

`sum_j nu_j cp_r_j(t)`. Definition: the signed sum of the species heat capacities divided by `R`.

## reaction_ln_kp

`ln Kp = -sum_j nu_j g_rt_j(t)`, dimensionless, pressures relative to the reference pressure. Definition: the equilibrium constant `Kp = exp(-Delta G / (R t))`, where `Delta G` is the signed sum of the species Gibbs energies.

## reaction_ln_kc

`ln Kc = ln Kp - dn ln(R t / p_ref)`, `dn = sum_j nu_j`, `p_ref` in Pa (finite, > 0, checked after `nu`). Derivation: `Kp = prod (p_j/p_ref)^nu_j`; for an ideal gas `p_j = c_j R t`, so `Kp = prod (c_j)^nu_j (R t/p_ref)^dn = Kc (R t/p_ref)^dn`. Take the logarithm. `Kc` has the units `(mol/m^3)^dn`.

## arrhenius_rate

`k = a t^b exp(-ea_r/t)`, computed as `exp(ln a + b ln t - ea_r/t)`. Definition of the modified Arrhenius form: `a > 0`, `b` the temperature exponent, `ea_r = Ea/R` in K, `t` in K. Checks in order: `a`, `b`, `ea_r`, `t`; a nonfinite result is `InvalidInput`.

## reverse_rate_constant

`kr = kf / Kc = kf exp(-ln_kc)`. Definition: detailed balance, the equilibrium constant is the ratio of the forward and reverse rate constants. `kf` finite and >= 0, then `ln_kc` finite; a nonfinite result is `InvalidInput`.

## rate_of_progress

Forward minus reverse mass-action rate: `kf prod_{nu_j<0} c_j^(-nu_j) - kr prod_{nu_j>0} c_j^(nu_j)`. Definition: the law of mass action. Checks in order: `kf`, `kr`, the length and values of `conc` (>= 0), the length and finiteness of `nu`; a nonfinite result is `InvalidInput`.
