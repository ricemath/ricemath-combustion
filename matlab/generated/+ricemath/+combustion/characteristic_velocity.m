function [result, err] = characteristic_velocity(gamma, r_specific, t_c)
% CHARACTERISTIC_VELOCITY Characteristic velocity of a perfect gas.
% Usage: result = ricemath.combustion.characteristic_velocity(gamma, r_specific, t_c)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% gamma: dimensionless (double).
% r_specific: J/(kg K) (double).
% t_c: K (double).
% Output: numeric array.
% Errors: ricemath:combustion:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('characteristic_velocity', gamma, r_specific, t_c);
else
    result = ricemath_combustion_call('characteristic_velocity', gamma, r_specific, t_c);
end
end
