function checked = test_uncertain()
    % TEST_UNCERTAIN Replay tests/data/uncertain_reference.tsv with measured inputs.
    % Copyright (c) 2026 Kevin J. Rice
    checked = {'arrhenius_rate', 'reverse_rate_constant', 'cj_detonation', 'normal_shock'};
    here = fileparts(mfilename('fullpath'));
    lines = strsplit(strtrim(fileread(fullfile(here, '..', '..', 'tests', 'data', ...
                                               'uncertain_reference.tsv'))), "\n");
    assert(numel(lines) >= 40);
    for idx = 1:numel(lines)
        replay_row(strsplit(lines{idx}, "\t"));
    end
    check_errors();
end

function replay_row(f)
    outputs = struct('cj_detonation', {{'mach', 'p_ratio', 'rho_ratio', 't_ratio'}}, ...
                     'reflected_shock', {{'mach', 'p_ratio', 'rho_ratio', 't_ratio'}}, ...
                     'normal_shock', {{'mach', 'p_ratio', 'rho_ratio', 't_ratio', 'p0_ratio'}});
    name = f{1};
    x = str2double(strsplit(f{4}, ','));
    want = str2double(strsplit(f{7}, ','));
    args = arrayfun(@(v) struct('value', v, 'std_dev', 0), x, 'UniformOutput', false);
    plain = num2cell(x);
    if ~strcmp(f{3}, '-')
        args{end + 1} = double(strcmp(f{3}, 'supersonic'));
        plain{end + 1} = double(strcmp(f{3}, 'supersonic'));
    end
    fn = str2func(['ricemath.combustion.' name]);
    r = fn(args{:});
    p = fn(plain{:});
    if isfield(outputs, name)
        key = outputs.(name){str2double(f{5}) + 1};
        r = r.(key);
        p = p.(key);
    end
    assert(abs(r.value - str2double(f{6})) <= 1e-9 * abs(str2double(f{6})));
    assert(typecast(r.value, 'uint64') == typecast(p, 'uint64'));
    assert(r.std_dev == 0);
    scale = 1e-3 * max(abs(want));
    assert(all(abs(r.gradient - want) <= 1e-9 * max(abs(want), scale)));
end

function check_errors()
    bad = struct('value', 2, 'std_dev', -1);
    try
        ricemath.combustion.reverse_rate_constant(bad, 1);
        error('no error');
    catch e
        assert(~isempty(strfind(e.message, 'std_dev')));
    end
    near = struct('value', 2, 'std_dev', 1.5);
    r = ricemath.combustion.reverse_rate_constant(near, 1);
    assert(numel(r.warnings) == 1 && isfinite(r.value));
    r = ricemath.combustion.arrhenius_rate(1e10, 0.5, 8000, struct('value', 1000, 'std_dev', 10));
    assert(abs(r.std_dev - abs(r.gradient(4)) * 10) <= 1e-9 * r.std_dev);
end

%!test
%! test_uncertain();
