function [result, err] = falloff_rate_lindemann(k0, kinf, m)
% FALLOFF_RATE_LINDEMANN Lindemann falloff rate constant.
% Usage: result = ricemath.combustion.falloff_rate_lindemann(k0, kinf, m)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% k0: dimensionless (double).
% kinf: dimensionless (double).
% m: dimensionless (double).
% Output: numeric array.
% Errors: ricemath:combustion:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('falloff_rate_lindemann', k0, kinf, m);
else
    result = ricemath_combustion_call('falloff_rate_lindemann', k0, kinf, m);
end
end
