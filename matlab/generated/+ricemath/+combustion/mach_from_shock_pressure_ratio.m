function [result, err] = mach_from_shock_pressure_ratio(gamma, p2_p1)
% MACH_FROM_SHOCK_PRESSURE_RATIO Upstream Mach number from the shock pressure ratio.
% Usage: result = ricemath.combustion.mach_from_shock_pressure_ratio(gamma, p2_p1)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% gamma: dimensionless (double).
% p2_p1: dimensionless (double).
% Output: numeric array.
% Errors: ricemath:combustion:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('mach_from_shock_pressure_ratio', gamma, p2_p1);
else
    result = ricemath_combustion_call('mach_from_shock_pressure_ratio', gamma, p2_p1);
end
end
