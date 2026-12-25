function failures = run_tests()
    % RUN_TESTS Run every binding test and count failures.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for idx = 1:numel(files)
        file = fullfile(files(idx).folder, files(idx).name);
        [passed, total] = test(file, 'quiet');
        if passed < total
            fprintf('FAILED: %s passed %d of %d tests\n', file, passed, total);
            % Re-run verbose so the log carries each failing test's message.
            test(file, 'verbose');
        end
        failures = failures + total - passed;
    end
end
