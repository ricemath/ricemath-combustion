% Checked MATLAB/Octave example with illustrative caller inputs.
% Copyright (c) 2026 Kevin J. Rice
ratio = ricemath.combustion.pressure_ratio_from_mach(1.4, 2);
fprintf('pressure ratio = %.12g\n', ratio);
rate = ricemath.combustion.arrhenius_rate(1e7, 0.5, 5000, 1200);
fprintf('rate constant = %.12g\n', rate);
solution = ricemath.combustion.solve_dense(2, [2, 0, 0, 4], [6, 8]);
fprintf('dense solution = %.12g %.12g\n', solution);
th = struct('t_low', 200, 't_high', 6000, 'eval', @(kind, t) 3.5);
cp_r = ricemath.combustion.mixture_cp_r(th, 2, 1000);
fprintf('mixture Cp/R = %.12g\n', cp_r);
shock = ricemath.combustion.normal_shock(single(1.4), single(2));
fprintf('shock Mach (single) = %.12g\n', shock.mach);
[value, err] = ricemath.combustion.pressure_ratio_from_mach(1, 2);
fprintf('error = %s, field = %s, empty result = %.12g\n', ...
        err.kind_name, err.field, isempty(value));
