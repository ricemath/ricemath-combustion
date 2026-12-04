function result = characteristic_velocity(gamma, r_specific, t_c)
% CHARACTERISTIC_VELOCITY Characteristic velocity of a perfect gas.
% Usage: result = ricemath.combustion.characteristic_velocity(gamma, r_specific, t_c)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% gamma: dimensionless (double).
% r_specific: J/(kg K) (double).
% t_c: K (double).
% Output: numeric array.
% Errors: ricemath:combustion:<C kind name>; C detail text.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_combustion_call('characteristic_velocity', gamma, r_specific, t_c);
end
