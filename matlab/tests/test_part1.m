function test_part1()
    % TEST_PART1 Compare bits from one native Rust fixture_results run.
    % Copyright (c) 2026 Kevin J. Rice
    fid = fopen(getenv('RICEMATH_COMBUSTION_RESULTS'), 'r');
    cleanup = onCleanup(@() fclose(fid));
    rows = textscan(fid, '%s', 'Delimiter', '\n', 'Whitespace', '');
    names = {'arrhenius_rate', 'characteristic_velocity', 'cj_detonation'};
    seen = false(2, 3);
    for idx = 1:numel(rows{1})
        cols = strsplit(rows{1}{idx}, '\t');
        if numel(cols) ~= 8 || ~strcmp(cols{1}, 'R') || ~strcmp(cols{7}, '0')
            continue
        end
        fn = find(strcmp(names, cols{3}));
        if isempty(fn)
            continue
        end
        precision = 1 + strcmp(cols{2}, 'f32');
        args = decode_bits(cols{5}, precision);
        expected = decode_bits(cols{6}, precision);
        call = str2func(['ricemath.combustion.', names{fn}]);
        inputs = num2cell(args);
        value = call(inputs{:});
        if isstruct(value)
            value = cell2mat(struct2cell(value));
        end
        bits = 'uint64';
        if precision == 2
            bits = 'uint32';
        end
        assert(isequal(typecast(value(:), bits), typecast(expected(:), bits)));
        seen(precision, fn) = true;
    end
    assert(all(seen(:)));
end

function values = decode_bits(text, precision)
    % DECODE_BITS Read Rust hex without rounding through double.
    % Copyright (c) 2026 Kevin J. Rice
    words = strsplit(text, ',');
    raw = cellfun(@(x) bitor(bitshift(uint64(hex2dec(x(1:8))), 32), ...
                             uint64(hex2dec(x(9:16)))), words);
    values = typecast(raw, 'double');
    if precision == 2
        values = single(values);
    end
end

%!test
%! test_part1();
%!test
%! value = ricemath.combustion.pressure_ratio_from_mach(1.4, [1, 2; 3, 4]);
%! assert(size(value), [2, 2]);
%! value = ricemath.combustion.pressure_ratio_from_mach([1.3; 1.4], [1, 2]);
%! assert(size(value), [2, 2]);
%! assert(value(2, 2), ricemath.combustion.pressure_ratio_from_mach(1.4, 2));
%! assert(isa(ricemath.combustion.pressure_ratio_from_mach(single(1.4), 2), 'single'));
%! assert(size(ricemath.combustion.pressure_ratio_from_mach(1.4, zeros(0, 3))), [0, 3]);
%! assert(ricemath.combustion.equilibrium_work_len(2, 3), 18);
%!error <Integer argument> ricemath.combustion.equilibrium_work_len(1.5, 3)
%!error <real numeric> ricemath.combustion.pressure_ratio_from_mach(1.4, 1i)
%!error <Wrong argument> ricemath_combustion_mex('normal_shock', 1.4)
%!test
%! try
%!     ricemath.combustion.pressure_ratio_from_mach(1, 2);
%!     error('test:missing', 'Expected an error');
%! catch err
%!     assert(err.identifier, 'ricemath:combustion:invalid_input');
%!     assert(~isempty(strfind(err.message, 'gamma')));
%! end
%!test
%! text = fileread('Cargo.toml');
%! version = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.combustion.version(), version{1});
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(names), '\n');
%! assert(sort(ricemath_combustion_mex('functions')), sort(names(:)));
%! for idx = 1:numel(names)
%!     file = fullfile('matlab/generated/+ricemath/+combustion', [names{idx}, '.m']);
%!     assert(exist(file, 'file'), 2);
%! end
