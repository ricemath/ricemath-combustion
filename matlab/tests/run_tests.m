function failures = run_tests()
    % RUN_TESTS Run every binding test and count failures.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for idx = 1:numel(files)
        [passed, total] = test(fullfile(files(idx).folder, files(idx).name), 'quiet');
        failures = failures + total - passed;
    end
end
