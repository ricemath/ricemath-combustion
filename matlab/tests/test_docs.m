function test_docs()
    % TEST_DOCS Given the guide, running its script reproduces every output line.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename("fullpath"))));
    document = fileread(fullfile(root, "docs", "matlab.md"));
    script = fileread(fullfile(root, "matlab", "examples", "example.m"));
    block = regexp(document, "```matlab\n(.*?)```", "tokens", "once");
    assert(~isempty(block), "Missing example MATLAB block");
    assert(strcmp(block{1}, script), "Document example differs from example.m");
    marker = "<!-- expected output of matlab/examples/example.m -->";
    block = regexp(document, [marker "\n```text\n(.*?)```"], "tokens", "once");
    assert(~isempty(block), "Missing expected example output");
    actual = evalc(script);
    assert_lines(actual, block{1});
    % Given an edited output line, the comparison names that line.
    changed = strrep(block{1}, "pressure ratio =", "edited ratio =");
    try
        assert_lines(actual, changed);
        error("test:missing", "Expected output mismatch");
    catch caught
        assert(~isempty(strfind(caught.message, "Example output line 1")));
    end
    % Given each function example, running it reproduces the output block after it.
    pattern = "```matlab\n([^`]*?)```\n\n<!-- output -->\n```text\n(.*?)```";
    pairs = regexp(document, pattern, "tokens");
    assert(numel(pairs) >= 2, "Each function section needs an example");
    for idx = 1:numel(pairs)
        assert_lines(evalc(pairs{idx}{1}), pairs{idx}{2});
    end
    [status, names] = system("python3 -I tools/matlab/gen_mex.py --list");
    assert(status == 0);
    names = strsplit(strtrim(names), "\n");
    for idx = 1:numel(names)
        assert(~isempty(strfind(document, ["`ricemath.combustion." names{idx} "("])));
    end
end

function assert_lines(actual, expected)
    actual = strsplit(actual, "\n", "collapsedelimiters", false);
    expected = strsplit(expected, "\n", "collapsedelimiters", false);
    for idx = 1:max(numel(actual), numel(expected))
        assert(idx <= numel(actual) && idx <= numel(expected), ...
               sprintf("Example output line %d: missing or extra line", idx));
        assert(strcmp(actual{idx}, expected{idx}), ...
               sprintf("Example output line %d: expected <%s>, got <%s>", ...
                       idx, expected{idx}, actual{idx}));
    end
end

%!test
%! test_docs();
