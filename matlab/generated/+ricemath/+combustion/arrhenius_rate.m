function result = arrhenius_rate(a, b, ea_r, t)
% ARRHENIUS_RATE Modified Arrhenius forward rate constant.
% Usage: result = ricemath.combustion.arrhenius_rate(a, b, ea_r, t)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% a: dimensionless (double).
% b: dimensionless (double).
% ea_r: dimensionless (double).
% t: dimensionless (double).
% Output: numeric array.
% Errors: ricemath:combustion:<C kind name>; C detail text.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_combustion_call('arrhenius_rate', a, b, ea_r, t);
end
