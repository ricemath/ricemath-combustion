function result = cj_detonation(gamma, q_rt)
% CJ_DETONATION Chapman-Jouguet detonation state.
% Usage: result = ricemath.combustion.cj_detonation(gamma, q_rt)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% gamma: dimensionless (double).
% q_rt: dimensionless (double).
% Output: mach, p_ratio, rho_ratio, t_ratio.
% Errors: ricemath:combustion:<C kind name>; C detail text.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_combustion_call('cj_detonation', gamma, q_rt);
end
