# Methods: reflected_shock

## reflected_shock

Returns `[Mr, p3/p2, rho3/rho2, T3/T2]` for a normal shock reflected from a closed end, perfect gas, `gamma` unchanged in all regions. Region 1 is the undisturbed gas, 2 the incident-shocked gas, 3 the reflected-shocked gas at rest at the wall.

Derivation. Starting equations: conservation of mass, momentum and energy across a normal shock of a perfect gas. For a shock at Mach `M` into gas at rest: `p2/p1 = (2 gamma M^2 - (gamma - 1))/(gamma + 1)` and `rho2/rho1 = (gamma + 1) M^2/((gamma - 1) M^2 + 2)`. The gas speed behind it is `u2 = M a1 (1 - rho1/rho2)` and `a2/a1 = sqrt(T2/T1)`, so `v = u2/a2 = 2 (M^2 - 1)/sqrt((2 gamma M^2 - gamma + 1)((gamma - 1) M^2 + 2))`. The reflected front moves into region 2 gas with upstream Mach number `Mr = v + s`, where `s a2` is the front speed. Region 3 at rest and mass conservation give `v = Mr (1 - rho2/rho3)`. Eliminating the density jump (the normal-shock density ratio at `Mr`) gives `Mr - 1/Mr = (gamma + 1) v/2 = A`, whose root above 1 is `Mr = (A + sqrt(A^2 + 4))/2`. The same normal-shock jumps at `Mr` give `p3/p2` and `rho3/rho2`; `T3/T2 = (p3/p2)/(rho3/rho2)`.

Steps in the code: check `gamma` (finite, > 1), then `mach` (finite, >= 1); form `q = 1/M`, `b = 1/gamma`, `h = (gamma - 1)/gamma`, `A = (1 + b)((M - 1)/M)(1 + q)/sqrt((2 - h q^2)(h + 2 b q^2))` (the normalised form that avoids squaring a large `M` or `gamma`); solve for `Mr`; compute the three ratios. Mach 1 returns four ones. No fit constants are used.
