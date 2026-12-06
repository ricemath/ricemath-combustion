function [result, err] = exhaust_velocity(gamma, r_specific, t_c, pe_pc)
% EXHAUST_VELOCITY Exhaust velocity of a perfect gas.
% Usage: result = ricemath.combustion.exhaust_velocity(gamma, r_specific, t_c, pe_pc)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% gamma: dimensionless (double).
% r_specific: J/(kg K) (double).
% t_c: K (double).
% pe_pc: dimensionless (double).
% Output: numeric array.
% Errors: ricemath:combustion:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('exhaust_velocity', gamma, r_specific, t_c, pe_pc);
else
    result = ricemath_combustion_call('exhaust_velocity', gamma, r_specific, t_c, pe_pc);
end
end
