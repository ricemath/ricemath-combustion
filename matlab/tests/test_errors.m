function test_errors()
    % TEST_ERRORS Both output forms preserve C status and diagnostic fields.
    % Copyright (c) 2026 Kevin J. Rice
    th = struct('t_low', 200, 't_high', 6000, 'eval', @(kind, t) 3.5);
    sys = struct('thermo', th, 'formula', 1, 'b', 1);
    opt = struct('tol', eps, 'max_iter', 1);
    cases = {@() ricemath.combustion.pressure_ratio_from_mach(1, 2), ...
             @() ricemath.combustion.mixture_cp_r(th, 1, 100), ...
             @() ricemath.combustion.temperature_from_enthalpy(th, 1, 1e9), ...
             @() ricemath.combustion.equilibrium_tp(sys, 1000, 1, opt, 0), ...
             @() ricemath.combustion.solve_dense(1, 0, 1)};
    kinds = {'invalid_input', 'out_of_range', 'no_solution', 'no_convergence', 'singular'};
    for idx = 1:numel(cases)
        [value, err] = cases{idx}();
        assert(isempty(value));
        assert(err.kind_name, kinds{idx});
        assert(bitand(err.status, 255), idx);
        try
            cases{idx}();
            error('test:missing', 'Expected an error');
        catch caught
            assert(caught.identifier, ['ricemath:combustion:' kinds{idx}]);
            assert(caught.message, err.message);
        end
    end
    [~, err] = cases{1}();
    assert(err.status, 257);
    assert(err.field, 'gamma');
    assert(err.reason, 'must be finite and above the lower bound');
    assert(~isfield(err, 'expected_value'));
    assert(~isfield(err, 'found_value'));
    assert(~isfield(err, 'index'));
    assert(err.message, 'invalid input gamma: must be finite and above the lower bound');
    [~, err] = cases{2}();
    assert(err.message, 't is outside the temperature range of the species data');
    [~, err] = cases{4}();
    assert(err.index, uint64(1));
    assert(err.message, 'no convergence after 1 iterations');
    [~, err] = ricemath.combustion.solve_dense(2, [1, 2], [1, 2]);
    assert(err.field, 'a');
    assert(~isfield(err, 'expected'));
    assert(~isfield(err, 'found'));
    [value, err] = ricemath.combustion.pressure_ratio_from_mach(single([1.4, 1]), 2);
    assert(isempty(value));
    assert(err.status, 257);
    assert(err.field, 'gamma');
    [value, err] = ricemath.combustion.pressure_ratio_from_mach(1.4, 2);
    assert(isempty(err));
    assert(value, ricemath.combustion.pressure_ratio_from_mach(1.4, 2));
end

%!test
%! test_errors();
