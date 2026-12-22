function test_falloff()
    % TEST_FALLOFF Replay tests/data/falloff.tsv at the tolerance of tests/falloff.rs.
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    lines = strsplit(fileread(fullfile(here, '..', '..', 'tests', 'data', 'falloff.tsv')), "\n");
    rows = 0;
    for idx = 1:numel(lines)
        if ~strncmp(lines{idx}, 'falloff_', 8)
            continue
        end
        fields = strsplit(strtrim(lines{idx}), "\t");
        args = num2cell(str2double(fields(2:5)));
        params = [];
        if ~strcmp(fields{6}, '-')
            params = str2double(strsplit(fields{6}, ','));
        end
        switch fields{1}
            case 'falloff_rate_lindemann'
                args = args(1:3);
            case 'falloff_rate_troe'
                t2 = [params, 0];
                args = [args, num2cell(t2(1:4)), {double(numel(params) == 4)}];
            otherwise
                args = [args, num2cell(params)];
        end
        handle = str2func(['ricemath.combustion.' fields{1}]);
        value = handle(args{:});
        for expected = str2double(fields(7:8))
            assert(abs(value - expected) <= 1e-13 * abs(expected), '%s: %.17g', fields{1}, value);
        end
        rows = rows + 1;
    end
    assert(rows == 10, 'expected 10 rows, got %d', rows);
end

%!test
%! test_falloff();

function test_shocks_fac()
    % TEST_SHOCKS_FAC Check the generated expansion records and invalid inputs.
    % Copyright (c) 2026 Kevin J. Rice
    for narrow = [false, true]
        if narrow
            convert = @single;
        else
            convert = @double;
        end
        r = ricemath.combustion.reflected_shock(convert(1.4), convert(1));
        assert(isequal([r.mach, r.p_ratio, r.rho_ratio, r.t_ratio], convert(ones(1, 4))));
        [unused, err] = ricemath.combustion.reflected_shock(convert(1.4), convert(0));
        assert(~isempty(err));
        assert(isempty(unused));
        species = struct('t_low', 100, 't_high', 6000, 'eval', @constant_cp);
        system = struct('thermo', species, 'formula', convert(1), 'b', convert(1));
        ns = convert(0);
        args = {system, convert(0.028), convert(10500), convert(10), ...
                convert(10), convert(2)};
        r = ricemath.combustion.rocket_finite_area(args{:}, ns, ns, ns);
        assert(abs(double(r.injector.t) / 3000 - 1) < 32 * double(eps(convert(1))));
        assert(r.injector.velocity == 0);
        assert(r.combustor.p_ratio < r.injector.p_ratio);
        options = struct('tol', sqrt(double(eps(convert(1)))), 'max_iter', 200);
        handle = @ricemath.combustion.rocket_finite_area_with_options;
        with_options = handle(args{:}, options, ns, ns, ns);
        assert(isequal(r, with_options));
        args{6} = convert(0);
        [unused, err] = ricemath.combustion.rocket_finite_area(args{:}, ns, ns, ns);
        assert(~isempty(err));
        assert(isempty(unused));
    end
end

function value = constant_cp(kind, t)
    % CONSTANT_CP Synthetic constant heat capacity, with no formation terms.
    % Copyright (c) 2026 Kevin J. Rice
    values = [3.5, 3.5, 3.5 * log(t), 3.5 - 3.5 * log(t)];
    value = values(kind + 1);
end

%!test
%! test_shocks_fac();
