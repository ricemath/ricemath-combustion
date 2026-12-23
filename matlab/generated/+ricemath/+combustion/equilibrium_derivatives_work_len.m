function [result, err] = equilibrium_derivatives_work_len(elements, species)
% EQUILIBRIUM_DERIVATIVES_WORK_LEN Returns equilibrium derivatives workspace length in float values.
% Usage: result = ricemath.combustion.equilibrium_derivatives_work_len(elements, species)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% elements: dimensionless (size_t).
% species: dimensionless (size_t).
% Output: numeric array.
% Errors: ricemath:combustion:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('equilibrium_derivatives_work_len', elements, species);
else
    result = ricemath_combustion_call('equilibrium_derivatives_work_len', elements, species);
end
end
