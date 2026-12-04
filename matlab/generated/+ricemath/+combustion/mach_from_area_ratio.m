function [result, err] = mach_from_area_ratio(gamma, area_ratio, supersonic)
% MACH_FROM_AREA_RATIO Mach number at an area ratio; supersonic is 0 or 1.
% Usage: result = ricemath.combustion.mach_from_area_ratio(gamma, area_ratio, supersonic)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% gamma: dimensionless (double).
% area_ratio: dimensionless (double).
% supersonic: dimensionless (int32_t).
% Output: numeric array.
% Errors: ricemath:combustion:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('mach_from_area_ratio', gamma, area_ratio, supersonic);
else
    result = ricemath_combustion_call('mach_from_area_ratio', gamma, area_ratio, supersonic);
end
end
