function [result, err] = rocket_finite_area_with_options(system, molar_mass, h_r, pinj_ratio, pinj_pe, ac_at, options, n_injector, n_combustor, n_exit)
% ROCKET_FINITE_AREA_WITH_OPTIONS Equilibrium finite-area combustor and nozzle; caller options.
% Slice inputs: real vectors in C row order; single selects f32.
% Thermo: struct array with t_low, t_high, eval(kind, t).
% System: struct with thermo, formula, b; options: tol, max_iter.
% Workspace is automatic; mutable n is returned in result.n.
% Dense solve returns b; element_totals takes an output count b_len.
% Buffers return as columns; other outputs retain C field names.
% Errors: ricemath:combustion:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [result, err] = ricemath_combustion_call('rocket_finite_area_with_options', {system, molar_mass, h_r, pinj_ratio, pinj_pe, ac_at, options, n_injector, n_combustor, n_exit});
else
    result = ricemath_combustion_call('rocket_finite_area_with_options', {system, molar_mass, h_r, pinj_ratio, pinj_pe, ac_at, options, n_injector, n_combustor, n_exit});
end
end
