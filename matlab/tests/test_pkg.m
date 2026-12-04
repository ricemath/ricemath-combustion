function test_pkg()
    % TEST_PKG Given a MEX, install and load only the temporary package copy.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename("fullpath"))));
    saved_path = path();
    [prefix, archprefix] = pkg("prefix");
    list = pkg("local_list");
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore_package(saved_path, prefix, archprefix, list, folder));
    addpath(fullfile(root, "matlab", "pkg"));
    mex_file = which("ricemath_combustion_mex");
    archive = build_pkg(fullfile(folder, "build"), mex_file);
    assert(exist(archive, "file"), 2);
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
    assert(ricemath.combustion.version(), "0.1.0");
    assert(ricemath.combustion.pressure_ratio_from_mach(1.4, 2) > 0);
    pkg("unload", "ricemath-combustion");
    pkg("uninstall", "-local", "ricemath-combustion");
    assert(isempty(pkg("list", "ricemath-combustion")));
end

function restore_package(saved_path, prefix, archprefix, list, folder)
    % Restore interpreter settings even when installation or assertions fail.
    pkg("prefix", prefix, archprefix);
    pkg("local_list", list);
    path(saved_path);
    clear ricemath_combustion_mex ricemath_combustion_call;
    if exist(folder, "dir")
        rmdir(folder, "s");
    end
end

%!test
%! test_pkg();
