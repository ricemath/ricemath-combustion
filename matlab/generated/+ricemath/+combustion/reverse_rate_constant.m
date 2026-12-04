function [result, err] = reverse_rate_constant(kf, ln_kc)
% REVERSE_RATE_CONSTANT Reverse rate constant from the forward constant and ln Kc.
% Usage: result = ricemath.combustion.reverse_rate_constant(kf, ln_kc)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% kf: caller rate units (double).
% ln_kc: dimensionless (double).
% Output: numeric array.
% Errors: ricemath:combustion:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('reverse_rate_constant', kf, ln_kc);
else
    result = ricemath_combustion_call('reverse_rate_constant', kf, ln_kc);
end
end
