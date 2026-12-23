function checked = test_falloff()
    % TEST_FALLOFF Replay tests/data/falloff.tsv at the tolerance of tests/falloff.rs.
    % Copyright (c) 2026 Kevin J. Rice
    test_shocks_fac();
    replay_expansion();
    checked = {'reflected_shock', 'rocket_finite_area', ...
               'rocket_finite_area_with_options'};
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
        [unused, err] = handle(args{:}, options, ns, ns, ns);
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

function replay_expansion()
    % REPLAY_EXPANSION Read independent shock and FAC references in place.
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    for narrow = [false, true]
        suffix = '';
        convert = @double;
        if narrow
            suffix = '_f32';
            convert = @single;
        end
        epsilon = double(eps(convert(1)));
        lines = strsplit(fileread(fullfile(root, 'tests', 'data', ...
                                           ['reflected_shock' suffix '.tsv'])), "\n");
        for idx = 1:numel(lines)
            if ~strncmp(lines{idx}, 'reflected_shock', 15)
                continue
            end
            c = strsplit(strtrim(lines{idx}), "\t");
            r = ricemath.combustion.reflected_shock(convert(str2double(c{2})), ...
                                                    convert(str2double(c{3})));
            actual = double([r.mach, r.p_ratio, r.rho_ratio, r.t_ratio]);
            oracle = str2double(strsplit(c{4}, ','));
            scale = str2double(strsplit(c{5}, ','));
            assert(all(abs(actual - oracle) <= 32 * epsilon * scale));
        end
        lines = strsplit(fileread(fullfile(root, 'tests', 'data', ...
                                           ['rocket_finite_area' suffix '.tsv'])), "\n");
        seen = [false, false];
        for idx = 1:numel(lines)
            if ~strncmp(lines{idx}, 'rocket_finite_area', 18)
                continue
            end
            c = strsplit(strtrim(lines{idx}), "\t");
            mode = str2double(c{2}) + 1;
            if seen(mode)
                continue
            end
            seen(mode) = true;
            coefficients = convert([3.5, 0, 0, 0]);
            if strcmp(c{2}, '1')
                coefficients = convert([3.5, 0.0001, 0, 0; 4, 0.0002, 1000, -3]);
            end
            species = repmat(struct('t_low', 100, 't_high', 6000, ...
                                    'eval', @constant_cp), 1, size(coefficients, 1));
            for j = 1:numel(species)
                a = coefficients(j, :);
                species(j).eval = @(kind, t) polynomial_cp(a, kind, t);
            end
            n = convert(zeros(1, numel(species)));
            sys = struct('thermo', species, 'formula', convert(ones(size(n))), ...
                         'b', convert(1));
            args = {sys, convert(0.028 * ones(size(n))), convert(str2double(c{4})), ...
                    convert(str2double(c{5})), convert(str2double(c{6})), ...
                    convert(str2double(c{3}))};
            r = ricemath.combustion.rocket_finite_area(args{:}, n, n, n);
            options = struct('tol', sqrt(epsilon), 'max_iter', 200);
            handle = @ricemath.combustion.rocket_finite_area_with_options;
            explicit = handle(args{:}, options, n, n, n);
            assert(isequal(r, explicit));
            actual = fac_values(r);
            oracle = str2double(strsplit(c{7}, ','));
            assert(all(abs(actual - oracle) <= str2double(c{9}) * max(1, abs(oracle))));
        end
        assert(all(seen));
    end
end

function value = polynomial_cp(a, kind, t)
    % POLYNOMIAL_CP Synthetic linear heat capacity with formation terms.
    h = a(1) + a(2) * t / 2 + a(3) / t;
    entropy = a(1) * log(t) + a(2) * t + a(4);
    values = [a(1) + a(2) * t, h, entropy, h - entropy];
    value = values(kind + 1);
end

function values = fac_values(r)
    % FAC_VALUES Match the expansion table's documented station and nozzle order.
    values = double([r.injector.t, r.injector.p_ratio, r.injector.velocity, ...
                     r.injector.n_total, r.combustor.t, r.combustor.p_ratio, ...
                     r.combustor.velocity, r.combustor.n_total, r.p_inf_ratio, ...
                     r.rocket.t_chamber, r.rocket.t_throat, r.rocket.pt_pc, ...
                     r.rocket.t_exit, r.rocket.velocity_exit, r.rocket.area_ratio, ...
                     r.rocket.cstar, r.rocket.cf, r.rocket.isp_vacuum]);
    for n = {r.n_injector, r.n_combustor, r.n_exit}
        if numel(n{1}) > 1
            values(end + 1) = double(n{1}(2));
        else
            values(end + 1) = 0;
        end
    end
end
