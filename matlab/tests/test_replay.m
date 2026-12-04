function test_replay()
    % TEST_REPLAY Replay every native fixture result line through the public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_COMBUSTION_RESULTS');
    if isempty(path)
        error('test_replay:unset', 'RICEMATH_COMBUSTION_RESULTS is not set');
    end
    lines = strsplit(fileread(path), "\n");
    diffs = {};
    seen = {};
    skipped = {};
    rows = 0;
    replayed = 0;
    ended = -1;
    for idx = 1:numel(lines)
        fields = strsplit(lines{idx}, "\t", 'CollapseDelimiters', false);
        if isempty(lines{idx})
            continue
        elseif strncmp(lines{idx}, 'END ', 4)
            ended = str2double(lines{idx}(5:end));
            continue
        elseif numel(fields) ~= 8 || ~strcmp(fields{1}, 'R')
            diffs{end + 1} = sprintf('line %d: bad line', idx); %#ok<AGROW>
            continue
        end
        rows = rows + 1;
        seen{end + 1} = fields{3}; %#ok<AGROW>
        handle = str2func(['ricemath.combustion.' fields{3}]);
        args = slots(fields{5});
        if numel(args) ~= nargin(handle)
            skipped{end + 1} = fields{3}; %#ok<AGROW>
            continue
        end
        replayed = replayed + 1;
        message = compare_row(handle, fields, args);
        if ~isempty(message)
            diffs{end + 1} = sprintf('line %d (%s): %s', idx, fields{3}, message); %#ok<AGROW>
        end
    end
    if ended ~= rows
        diffs{end + 1} = sprintf('count %d differs from END %d', rows, ended);
    end
    bound = setdiff(ricemath_combustion_mex('functions'), {'version'});
    for idx = 1:numel(bound)
        if ~any(strcmp(seen, bound{idx}))
            diffs{end + 1} = sprintf('function %s has no line', bound{idx}); %#ok<AGROW>
        end
    end
    skipped = unique(skipped);
    check_skipped(skipped);
    printf('replayed %d of %d lines, %d differences, %d functions skipped\n', ...
           replayed, rows, numel(diffs), numel(skipped));
    printf('%s\n', diffs{1:min(10, numel(diffs))});
    assert(isempty(diffs), 'replay differences: %d', numel(diffs));
end

function message = compare_row(handle, fields, args)
    % Return the first difference of one line, or an empty string.
    narrow = strcmp(fields{2}, 'f32');
    if narrow
        args = cellfun(@single, args, 'UniformOutput', false);
    end
    [value, err] = handle(args{:});
    status = '0';
    detail = '-';
    if ~isempty(err)
        status = sprintf('%d', bitand(err.status, 255));
        if isfield(err, 'field') && ~isempty(err.field)
            detail = err.field;
        end
    end
    got = {};
    if isstruct(value)
        got = struct2cell(value);
    elseif ~isempty(value)
        got = num2cell(value(:));
    end
    bits = cellfun(@(x) bits_of(double(x)), got, 'UniformOutput', false);
    want = {};
    if ~strcmp(fields{6}, '-')
        want = strsplit(fields{6}, ',');
    end
    message = '';
    if ~strcmp(status, fields{7})
        message = sprintf('status %s, native %s', status, fields{7});
    elseif ~strcmp(detail, fields{8})
        message = sprintf('detail %s, native %s', detail, fields{8});
    elseif ~isequal(bits(:)', want)
        message = sprintf('bits %s, native %s', strjoin(bits, ','), fields{6});
    end
end

function check_skipped(skipped)
    % Skipped functions must be exactly the wrappers with slice or buffer inputs.
    folder = fileparts(which('ricemath.combustion.version'));
    expected = {};
    files = dir(fullfile(folder, '*.m'));
    for idx = 1:numel(files)
        if any(strfind(fileread(fullfile(folder, files(idx).name)), 'Slice inputs'))
            expected{end + 1} = files(idx).name(1:end - 2); %#ok<AGROW>
        end
    end
    assert(isequal(sort(skipped), sort(expected)), 'skipped function list changed');
end

function values = slots(text)
    values = {};
    if ~strcmp(text, '-')
        parts = strsplit(text, ',');
        values = cellfun(@value_of, parts, 'UniformOutput', false);
    end
end

function value = value_of(hex)
    bytes = uint8(hex2dec(reshape(hex, 2, [])'))';
    [~, ~, endian] = computer();
    if endian == 'L'
        bytes = fliplr(bytes);
    end
    value = typecast(bytes, 'double');
end

function hex = bits_of(value)
    bytes = typecast(value, 'uint8');
    [~, ~, endian] = computer();
    if endian == 'L'
        bytes = fliplr(bytes);
    end
    hex = lower(reshape(dec2hex(bytes, 2)', 1, []));
end

%!test
%! test_replay();

%!test
%! saved = getenv('RICEMATH_COMBUSTION_RESULTS');
%! putenv('RICEMATH_COMBUSTION_RESULTS', '');
%! try
%!     test_replay();
%!     error('test:missing', 'Expected an error');
%! catch err
%!     putenv('RICEMATH_COMBUSTION_RESULTS', saved);
%!     assert(~isempty(strfind(err.message, 'RICEMATH_COMBUSTION_RESULTS')));
%! end
