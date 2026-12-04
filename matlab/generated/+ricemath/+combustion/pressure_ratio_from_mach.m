function [result, err] = pressure_ratio_from_mach(gamma, mach)
% PRESSURE_RATIO_FROM_MACH Pressure ratio at a Mach number.
% Usage: result = ricemath.combustion.pressure_ratio_from_mach(gamma, mach)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% gamma: dimensionless (double).
% mach: dimensionless (double).
% Output: numeric array.
% Errors: ricemath:combustion:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('pressure_ratio_from_mach', gamma, mach);
else
    result = ricemath_combustion_call('pressure_ratio_from_mach', gamma, mach);
end
end
