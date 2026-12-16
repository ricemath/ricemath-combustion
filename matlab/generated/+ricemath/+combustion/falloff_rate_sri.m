function [result, err] = falloff_rate_sri(k0, kinf, m, t, a, b, c, d, e)
% FALLOFF_RATE_SRI SRI falloff rate constant.
% Usage: result = ricemath.combustion.falloff_rate_sri(k0, kinf, m, t, a, b, c, d, e)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% k0: dimensionless (double).
% kinf: dimensionless (double).
% m: dimensionless (double).
% t: K (double).
% a: caller rate units / K^b (double).
% b: dimensionless (double).
% c: dimensionless (double).
% d: dimensionless (double).
% e: dimensionless (double).
% Output: numeric array.
% Errors: ricemath:combustion:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('falloff_rate_sri', k0, kinf, m, t, a, b, c, d, e);
else
    result = ricemath_combustion_call('falloff_rate_sri', k0, kinf, m, t, a, b, c, d, e);
end
end
