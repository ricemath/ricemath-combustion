function [result, err] = falloff_rate_troe(k0, kinf, m, t, a, t3, t1, t2, has_t2)
% FALLOFF_RATE_TROE Troe falloff rate constant; `has_t2` is 0 or 1 and `t2` is read only when 1.
% Usage: result = ricemath.combustion.falloff_rate_troe(k0, kinf, m, t, a, t3, t1, t2, has_t2)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% k0: dimensionless (double).
% kinf: dimensionless (double).
% m: dimensionless (double).
% t: K (double).
% a: caller rate units / K^b (double).
% t3: dimensionless (double).
% t1: dimensionless (double).
% t2: dimensionless (double).
% has_t2: dimensionless (int32_t).
% Output: numeric array.
% Errors: ricemath:combustion:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('falloff_rate_troe', k0, kinf, m, t, a, t3, t1, t2, has_t2);
else
    result = ricemath_combustion_call('falloff_rate_troe', k0, kinf, m, t, a, t3, t1, t2, has_t2);
end
end
