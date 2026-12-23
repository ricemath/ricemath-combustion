function checked = test_equilibrium()
    % TEST_EQUILIBRIUM Given independent tables, all new calls meet Rust bounds.
    % Copyright (c) 2026 Kevin J. Rice
    checked = {};
    tables = {'equilibrium_newton', 'equilibrium_derivatives'};
    species = table_rows('tests/fixtures/species.tsv');
    options = struct('tol', sqrt(eps), 'max_iter', 200);
    for table = tables
        rows = table_rows(['tests/data/' table{1} '.tsv']);
        for idx = 1:numel(rows)
            row = rows{idx};
            given = parse_inputs(row{4});
            [sys, masses, names] = make_system(given, species);
            args = {sys};
            name = row{1};
            if strcmp(name, 'equilibrium_derivatives')
                args = [args, {str2double(given.t), str2double(given.p_ratio)}];
                if strcmp(row{5}, 'sound_speed')
                    name = 'equilibrium_sound_speed';
                    args = [args, {masses}];
                end
            else
                if isfield(given, 't')
                    args = [args, {str2double(given.t)}];
                elseif isfield(given, 'h_r')
                    args = [args, {str2double(given.h_r)}];
                else
                    args = [args, {str2double(given.s_r)}];
                end
                args = [args, {str2double(given.p_ratio)}];
                if isfield(given, 't_start')
                    args = [args, {str2double(given.t_start)}];
                end
            end
            call = str2func(['ricemath.combustion.' name]);
            args = [args, {options, zeros(numel(names), 1)}];
            result = call(args{:});
            field = row{5};
            if strncmp(field, 'n:', 2)
                actual = result.n(strcmp(names, field(3:end)));
            elseif strcmp(field, 'sound_speed')
                actual = result.value;
            else
                actual = result.(field);
            end
            assert(abs(actual - str2double(row{7})) <= str2double(row{10}) * str2double(row{11}));
            args{3} = 0;
            [~, err] = call(args{:});
            assert(~isempty(err));
            checked{end + 1} = name;
        end
    end
    checked = unique([checked, phase_rows()]);
    lengths = {'newton', 'derivatives', 'condensed', 'ions'};
    for idx = 1:numel(lengths)
        name = ['equilibrium_' lengths{idx} '_work_len'];
        call = str2func(['ricemath.combustion.' name]);
        assert(call(2, 3) > 0);
        assert(call(single(2), 3) > 0);
        caught = false;
        try
            call(-1, 3);
        catch err
            caught = ~isempty(strfind(err.message, 'Integer'));
        end
        assert(caught);
        checked{end + 1} = name;
    end
end

function checked = phase_rows()
    checked = {};
    for ions = [false, true]
        name = 'equilibrium_condensed_tp';
        if ions
            name = 'equilibrium_ions_tp';
        end
        rows = table_rows(['tests/data/' name(1:end - 3) '.tsv']);
        call = str2func(['ricemath.combustion.' name]);
        for idx = 1:numel(rows)
            values = cellfun(@str2double, rows{idx}(2:end));
            for narrow = [false, true]
                convert = @double;
                if narrow
                    convert = @single;
                end
                g = [0, 0, values(2)];
                formula = [1, 0, 1, 0, 1, 0];
                totals = values(3:4);
                expected = [values(5), values(4), values(6)];
                bound = values(7 + narrow) * sum(totals) * ones(1, 3);
                if ions
                    g = [0, values(2:3)];
                    formula = [1, 1, 0];
                    totals = values(4);
                    expected = [values(5), values(6), values(6)];
                    bound = values(7 + narrow) * [totals, values(6), values(6)];
                end
                thermo = arrayfun(@constant, g);
                sys = struct('thermo', thermo, 'formula', convert(formula), 'b', convert(totals));
                opt = struct('tol', sqrt(eps(convert(1))), 'max_iter', 200);
                args = {sys, 2, convert(1000), convert(values(1)), opt, convert(zeros(3, 1))};
                if ions
                    args = [{sys, convert([0, 1, -1])}, args(2:end)];
                end
                result = call(args{:});
                assert(all(abs(double(result.n(:)') - expected) <= bound));
                args{2 + ions} = 0;
                [~, err] = call(args{:});
                assert(~isempty(err));
            end
        end
        checked{end + 1} = name;
    end
end

function value = constant(g)
    value = struct('t_low', 200, 't_high', 6000, 'eval', ...
                   @(kind, t) (kind == 3) * g - (kind == 2) * g + 0 * t);
end

function rows = table_rows(path)
    lines = strsplit(fileread(path), "\n");
    rows = {};
    for idx = 1:numel(lines)
        if ~isempty(lines{idx}) && lines{idx}(1) ~= '#'
            rows{end + 1} = strsplit(lines{idx}, "\t", 'CollapseDelimiters', false);
        end
    end
    rows = rows(2:end);
    assert(~isempty(rows));
end

function given = parse_inputs(text)
    given = struct();
    pairs = strsplit(text, ';');
    for idx = 1:numel(pairs)
        pair = strsplit(pairs{idx}, '=');
        given.(pair{1}) = pair{2};
    end
end

function values = numbers(text)
    values = sscanf(strrep(text, ',', ' '), '%f')';
end

function [sys, masses, names] = make_system(given, species)
    names = strsplit(given.species, ',');
    elements = strsplit(given.elements, ',');
    formula = zeros(numel(elements), numel(names));
    masses = zeros(1, numel(names));
    thermo = repmat(constant(0), 1, numel(names));
    for idx = 1:numel(names)
        hit = find(cellfun(@(row) strcmp(row{1}, names{idx}), species), 1);
        row = species{hit};
        bounds = numbers(row{5});
        halves = strsplit(row{6}, '|');
        low = numbers(halves{1});
        high = numbers(halves{2});
        thermo(idx) = struct('t_low', bounds(1), 't_high', bounds(3), 'eval', ...
                             @(q, t) nasa7(low, high, bounds(2), q, t));
        masses(idx) = str2double(row{4});
        atoms = strsplit(row{3}, ',');
        for atom = atoms
            pair = strsplit(atom{1}, ':');
            formula(strcmp(elements, pair{1}), idx) = str2double(pair{2});
        end
    end
    sys = struct('thermo', thermo, 'formula', reshape(formula', 1, []), 'b', numbers(given.b));
end

function value = nasa7(low, high, middle, kind, t)
    a = low;
    if t > middle
        a = high;
    end
    cp = a(1) + t * (a(2) + t * (a(3) + t * (a(4) + t * a(5))));
    h = a(1) + t * (a(2) / 2 + t * (a(3) / 3 + t * (a(4) / 4 + t * a(5) / 5))) + a(6) / t;
    s = a(1) * log(t) + t * (a(2) + t * (a(3) / 2 + t * (a(4) / 3 + t * a(5) / 4))) + a(7);
    values = [cp, h, s, h - s];
    value = values(kind + 1);
end

%!test
%! assert(numel(test_equilibrium()), 11);
