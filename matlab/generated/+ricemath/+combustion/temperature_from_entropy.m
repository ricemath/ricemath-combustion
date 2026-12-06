function [result, err] = temperature_from_entropy(thermo, n, s_r, p_ratio)
% TEMPERATURE_FROM_ENTROPY Temperature at fixed mixture entropy.
% Slice inputs: real vectors in C row order; single selects f32.
% Thermo: struct array with t_low, t_high, eval(kind, t).
% System: struct with thermo, formula, b; options: tol, max_iter.
% Workspace is automatic; mutable n is returned in result.n.
% Dense solve returns b; element_totals takes an output count b_len.
% Buffers return as columns; other outputs retain C field names.
% Errors: ricemath:combustion:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('temperature_from_entropy', {thermo, n, s_r, p_ratio});
else
    result = ricemath_combustion_call('temperature_from_entropy', {thermo, n, s_r, p_ratio});
end
end
