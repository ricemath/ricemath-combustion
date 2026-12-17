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
