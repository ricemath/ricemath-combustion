function [result, err] = normal_shock(gamma, mach)
% NORMAL_SHOCK Normal-shock state across a shock.
% Usage: result = ricemath.combustion.normal_shock(gamma, mach)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% gamma: dimensionless (double).
% mach: dimensionless (double).
% Output: mach, p_ratio, rho_ratio, t_ratio, p0_ratio.
% Errors: ricemath:combustion:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('normal_shock', gamma, mach);
else
    result = ricemath_combustion_call('normal_shock', gamma, mach);
end
end
