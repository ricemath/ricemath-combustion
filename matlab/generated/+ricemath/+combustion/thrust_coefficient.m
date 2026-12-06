function [result, err] = thrust_coefficient(gamma, pe_pc, pa_pc, area_ratio)
% THRUST_COEFFICIENT Thrust coefficient of a perfect gas.
% Usage: result = ricemath.combustion.thrust_coefficient(gamma, pe_pc, pa_pc, area_ratio)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% gamma: dimensionless (double).
% pe_pc: dimensionless (double).
% pa_pc: dimensionless (double).
% area_ratio: dimensionless (double).
% Output: numeric array.
% Errors: ricemath:combustion:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('thrust_coefficient', gamma, pe_pc, pa_pc, area_ratio);
else
    result = ricemath_combustion_call('thrust_coefficient', gamma, pe_pc, pa_pc, area_ratio);
end
end
