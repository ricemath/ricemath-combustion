function [result, err] = cj_detonation(gamma, q_rt)
% CJ_DETONATION Chapman-Jouguet detonation state.
% Usage: result = ricemath.combustion.cj_detonation(gamma, q_rt)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% gamma: dimensionless (double).
% q_rt: dimensionless (double).
% Output: mach, p_ratio, rho_ratio, t_ratio.
% Errors: ricemath:combustion:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('cj_detonation', gamma, q_rt);
else
    result = ricemath_combustion_call('cj_detonation', gamma, q_rt);
end
end
