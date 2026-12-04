function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage an Octave binary package outside the source checkout.
    % The supplied MEX must match the destination Octave and platform.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = canonicalize_file_name_parent(out_dir);
    assert(~strcmp(out_dir, root) && ...
           ~strncmp(out_dir, [root filesep], numel(root) + 1), ...
           'Package output must be outside the source checkout');
    assert(exist(mex_file, 'file') == 3 || exist(mex_file, 'file') == 2, ...
           'MEX file does not exist');
    description = fullfile(root, 'matlab', 'pkg', 'DESCRIPTION');
    metadata = fileread(description);
    version = regexp(metadata, 'Version: ([^\n]+)', 'tokens', 'once');
    name = ['ricemath-combustion-' strtrim(version{1})];
    mkdir(out_dir);
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    package = fullfile(stage, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), ...
             fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_combustion_mex.' mexext()]));
    copyfile(description, fullfile(package, 'DESCRIPTION'));
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'LICENSE-MIT'));
    copyfile(fullfile(root, 'LICENSE-APACHE'), fullfile(package, 'LICENSE-APACHE'));
    command = ['python3 -I ' quote_shell(fullfile(root, 'tools', 'matlab', ...
                                                  'gen_mex.py')) ' --list'];
    [status, names] = system(command);
    assert(status == 0, names);
    write_index(fullfile(package, 'INDEX'), strsplit(strtrim(names), '\n'));
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, stage);
end

function resolved = canonicalize_file_name_parent(folder)
    % Resolve existing parents before creating anything, including symlinks.
    [parent, name, extension] = fileparts(folder);
    if exist(folder, 'dir')
        resolved = canonicalize_file_name(folder);
    else
        assert(~isempty(name), 'Output directory must have a name');
        if isempty(parent)
            parent = pwd();
        end
        resolved_parent = canonicalize_file_name_parent(parent);
        component = [name extension];
        if strcmp(component, '..')
            resolved = fileparts(resolved_parent);
        elseif strcmp(component, '.')
            resolved = resolved_parent;
        else
            resolved = fullfile(resolved_parent, component);
        end
    end
end

function write_index(file, names)
    fid = fopen(file, 'w');
    assert(fid >= 0, 'Cannot write package INDEX');
    cleanup = onCleanup(@() fclose(fid));
    fprintf(fid, 'ricemath-combustion >> Combustion thermochemistry\n');
    fprintf(fid, 'Thermochemistry and rocket performance\n');
    for idx = 1:numel(names)
        fprintf(fid, ' ricemath.combustion.%s\n', names{idx});
    end
end

function text = quote_shell(text)
    % Quote a path for the generator command.
    apostrophe = char(39);
    escape = [apostrophe char(34) apostrophe char(34) apostrophe];
    text = [apostrophe strrep(text, apostrophe, escape) apostrophe];
end
