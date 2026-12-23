function [result, err] = reflected_shock(gamma, mach)
% REFLECTED_SHOCK Closed-end reflected shock; ratios are region 3 over region 2.
% Usage: result = ricemath.combustion.reflected_shock(gamma, mach)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% gamma: dimensionless (double).
% mach: dimensionless (double).
% Output: mach, p_ratio, rho_ratio, t_ratio.
% Errors: ricemath:combustion:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('reflected_shock', gamma, mach);
else
    result = ricemath_combustion_call('reflected_shock', gamma, mach);
end
end
