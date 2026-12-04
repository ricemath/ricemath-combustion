function test_pkg(folder)
    % TEST_PKG Given a MEX, install and load only the temporary package copy.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename("fullpath"))));
    if nargin == 0
        folder = tempname();
        mkdir(folder);
        cleanup = onCleanup(@() rmdir(folder, "s"));
        command = sprintf(['XDG_CONFIG_HOME=%s octave --no-gui --norc --quiet ' ...
                           '--eval %s'], quote_shell(folder), ...
                          quote_shell(sprintf('addpath(''%s''); test_pkg(''%s'')', ...
                                              fileparts(mfilename("fullpath")), folder)));
        [status, output] = system(command);
        assert(status == 0, output);
        return
    end
    addpath(fullfile(root, "matlab", "pkg"));
    addpath(fullfile(root, "matlab", "src"), fullfile(root, "matlab", "generated"), ...
            fullfile(root, "target", "matlab"));
    mex_file = which("ricemath_combustion_mex");
    archive = build_pkg(fullfile(folder, "build"), mex_file);
    assert(exist(archive, "file"), 2);
    check_archive(archive, root, folder);
    try
        build_pkg(fullfile(root, "matlab", "pkg", "forbidden"), mex_file);
        error("test:missing", "Expected checkout output rejection");
    catch caught
        assert(~isempty(strfind(caught.message, "outside the source checkout")));
    end
    assert(~exist(fullfile(root, "matlab", "pkg", "forbidden"), "dir"));
    pkg("prefix", fullfile(folder, "prefix"), fullfile(folder, "arch"));
    pkg("local_list", fullfile(folder, "packages"));
    pkg("install", "-local", archive);
    rmpath(fullfile(root, "matlab", "src"), fullfile(root, "matlab", "generated"), ...
           fileparts(mex_file));
    clear ricemath_combustion_mex ricemath_combustion_call;
    pkg("load", "ricemath-combustion");
    installed = which("ricemath_combustion_mex");
    assert(strncmp(installed, folder, numel(folder)));
    assert(strncmp(which("ricemath.combustion.version"), folder, numel(folder)));
    version = regexp(fileread(fullfile(root, "Cargo.toml")), ...
                     'version = "([^"]+)"', "tokens", "once");
    assert(ricemath.combustion.version(), version{1});
    assert(ricemath.combustion.pressure_ratio_from_mach(1.4, 2) > 0);
    pkg("unload", "ricemath-combustion");
    pkg("uninstall", "-local", "ricemath-combustion");
    assert(isempty(pkg("list", "ricemath-combustion")));
end

function check_archive(archive, root, folder)
    unpacked = fullfile(folder, "unpacked");
    untar(archive, unpacked);
    packages = dir(fullfile(unpacked, "ricemath-combustion-*"));
    assert(numel(packages), 1);
    package = fullfile(unpacked, packages(1).name);
    assert(fileread(fullfile(package, "LICENSE-MIT")), ...
           fileread(fullfile(root, "LICENSE-MIT")));
    assert(fileread(fullfile(package, "LICENSE-APACHE")), ...
           fileread(fullfile(root, "LICENSE-APACHE")));
    assert(fileread(fullfile(package, "COPYING")), ...
           fileread(fullfile(root, "LICENSE-MIT")));
    metadata = fileread(fullfile(package, "DESCRIPTION"));
    copyright = regexp(fileread(fullfile(root, "LICENSE-MIT")), ...
                       "Copyright[^\n]+", "match", "once");
    assert(~isempty(strfind(metadata, ["Author: " copyright])));
    assert(~isempty(strfind(metadata, ["Maintainer: " copyright])));
    index = fileread(fullfile(package, "INDEX"));
    names = ricemath_combustion_mex("functions");
    for idx = 1:numel(names)
        assert(~isempty(strfind(index, [" ricemath.combustion." names{idx}])));
    end
end

function text = quote_shell(text)
    % Quote one shell argument, including paths containing apostrophes.
    apostrophe = char(39);
    escape = [apostrophe char(34) apostrophe char(34) apostrophe];
    text = [apostrophe strrep(text, apostrophe, escape) apostrophe];
end

%!test
%! test_pkg();
