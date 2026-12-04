function [result, err] = arrhenius_rate(a, b, ea_r, t)
% ARRHENIUS_RATE Modified Arrhenius forward rate constant.
% Usage: result = ricemath.combustion.arrhenius_rate(a, b, ea_r, t)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% a: caller rate units / K^b (double).
% b: dimensionless (double).
% ea_r: K (double).
% t: K (double).
% Output: numeric array.
% Errors: ricemath:combustion:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('arrhenius_rate', a, b, ea_r, t);
else
    result = ricemath_combustion_call('arrhenius_rate', a, b, ea_r, t);
end
end
