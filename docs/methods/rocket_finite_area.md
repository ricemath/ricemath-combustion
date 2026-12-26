# Methods: rocket_finite_area

## rocket_finite_area

Equilibrium rocket with a constant-area combustor, with default `Options`. Same method and errors as `rocket_finite_area_with_options`.

## rocket_finite_area_with_options

Calculates the injector, combustor-end and exit states and the performance for a combustor of area `Ac` and throat area `At` (`ac_at >= 1`), with the caller's equilibrium options. Model: zero injector velocity, adiabatic complete combustion, equilibrium throughout, ideal gas, isentropic nozzle flow. The continuity and energy equations and the momentum balance `p_inj = p_c + rho_c u_c^2` give the combustor-end state; the subsonic chamber state satisfies `flux_c = flux_t/(Ac/At)`; the throat is the maximum of the mass flux; an outer iteration updates the fictitious stagnation pressure until the momentum residual is below `64 eps`. `options.max_iter` limits the outer iteration too. Checks in order: `molar_mass`, `h_r`, `pinj_ratio`, `pinj_pe > 1` (an exit at or above the throat is `InvalidInput "pinj_pe"`), `ac_at >= 1`, options, the three output lengths, `work`. Errors: `InvalidInput`, `NoSolution` (nonfinite or inconsistent mass), `NoConvergence`, and those of the equilibrium solves. Gas phase only.

Source: NASA RP-1311 Part I, sections 6.1, 6.2.1 to 6.2.8 and 6.4; equations (6.1) to (6.5), (6.9), (6.11) to (6.14), (6.28), (6.32); read directly (the supplied PDF in docs/sources/).
