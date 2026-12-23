function [result, err] = equilibrium_ions_work_len(elements, species)
% EQUILIBRIUM_IONS_WORK_LEN Returns ion equilibrium workspace length in float values.
% Usage: result = ricemath.combustion.equilibrium_ions_work_len(elements, species)
% Inputs: real arrays; singleton dimensions broadcast; single selects f32.
% elements: dimensionless (size_t).
% species: dimensionless (size_t).
% Output: numeric array.
% Errors: ricemath:combustion:<C kind name>; [result, err] returns err instead.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('equilibrium_ions_work_len', elements, species);
else
    result = ricemath_combustion_call('equilibrium_ions_work_len', elements, species);
end
end
