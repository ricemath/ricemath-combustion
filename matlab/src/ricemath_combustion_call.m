function [result, err] = ricemath_combustion_call(name, varargin)
    % RICEMATH_COMBUSTION_CALL Broadcast real inputs and call the MEX gateway.
    % One output throws on a C status; [result, err] returns the status in err.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = call_gateway(name, varargin);
    if ~isempty(err)
        err.message = error_message(err);
        if nargout < 2
            error(['ricemath:combustion:' err.kind_name], '%s', err.message);
        end
    end
end

function [result, err] = call_gateway(name, args)
    if numel(args) == 1 && iscell(args{1})
        inputs = args{1};
        [result, err] = ricemath_combustion_mex(name, inputs{:});
        return
    end
    shape = 0;
    narrow = any(cellfun(@(x) isa(x, 'single'), args));
    for idx = 1:numel(args)
        value = args{idx};
        if isstruct(value)
            [result, err] = uncertain_call(name, args);
            return
        end
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
            error('ricemath:combustion:invalid_input', ...
                  'invalid input: inputs must be full real numeric arrays');
        end
        shape = bsxfun(@plus, shape, zeros(size(value)));
    end
    for idx = 1:numel(args)
        value = bsxfun(@plus, double(args{idx}), shape);
        if narrow
            value = single(value);
        end
        args{idx} = value;
    end
    [result, err] = ricemath_combustion_mex(name, args{:});
end

function message = error_message(err)
    % Match the Rust Display words; C diagnostics remain separate struct fields.
    field = '';
    reason = '';
    if isfield(err, 'field')
        field = err.field;
    end
    if isfield(err, 'reason')
        reason = err.reason;
    end
    switch err.kind_name
        case 'invalid_input'
            message = ['invalid input ' field ': ' reason];
        case 'out_of_range'
            message = [field ' is outside the temperature range of the species data'];
        case 'no_solution'
            message = ['no solution: ' reason];
        case 'no_convergence'
            message = sprintf('no convergence after %.17g iterations', err.index);
        case 'singular'
            message = 'the linear system is singular';
        otherwise
            message = [strrep(err.kind_name, '_', ' ') ': ' reason];
    end
end

function [result, err] = uncertain_call(name, args)
    % A scalar struct with the fields value and std_dev stands for a measured number.
    % A plain number is exact. The inputs count as independent.
    [outputs, flag] = uncertain_outputs(name);
    values = zeros(1, 0);
    sds = zeros(1, 0);
    for idx = 1:numel(args)
        arg = args{idx};
        if flag && idx == numel(args)
            flag = double(arg ~= 0);
            continue
        end
        if isstruct(arg)
            if ~isscalar(arg) || ~all(isfield(arg, {'value', 'std_dev'}))
                error('ricemath:combustion:invalid_input', ...
                      'invalid input: a measured number is a scalar struct with value and std_dev');
            end
            values(end + 1) = double(arg.value); %#ok<AGROW>
            sds(end + 1) = double(arg.std_dev); %#ok<AGROW>
        elseif isnumeric(arg) && isscalar(arg) && isreal(arg)
            values(end + 1) = double(arg); %#ok<AGROW>
            sds(end + 1) = 0; %#ok<AGROW>
        else
            error('ricemath:combustion:invalid_input', ...
                  'invalid input: an array of structs is not supported');
        end
    end
    if islogical(flag) || isempty(flag)
        flag = 0;
    end
    [rows, err] = ricemath_combustion_mex('uncertain', name, values, sds, flag);
    if ~isempty(err)
        err.message = error_message(err);
        result = [];
        if nargout < 2
            error(['ricemath:combustion:' err.kind_name], '%s', err.message);
        end
        return
    end
    result = uncertain_result(name, outputs, rows);
end

function [outputs, flag] = uncertain_outputs(name)
    flag = strcmp(name, 'mach_from_area_ratio');
    switch name
        case 'cj_detonation'
            outputs = {'mach', 'p_ratio', 'rho_ratio', 't_ratio'};
        case 'reflected_shock'
            outputs = {'mach', 'p_ratio', 'rho_ratio', 't_ratio'};
        case 'normal_shock'
            outputs = {'mach', 'p_ratio', 'rho_ratio', 't_ratio', 'p0_ratio'};
        otherwise
            outputs = {''};
    end
end

function result = uncertain_result(name, outputs, rows)
    result = struct();
    warnings = {};
    unavailable = struct();
    for k = 1:numel(outputs)
        entry = struct('value', rows(k, 1), 'std_dev', rows(k, 2), 'gradient', rows(k, 4:end));
        kind = mod(rows(k, 3), 256);
        if kind == 2
            label = [name outputs{k}];
            reason = 'unavailable: no correct standard deviation for this output';
            unavailable.(strrep(label, ' ', '_')) = reason;
            entry = struct('value', NaN, 'std_dev', NaN, 'gradient', NaN(size(entry.gradient)));
        elseif kind == 1
            warnings{end + 1} = 'near_limit'; %#ok<AGROW>
            warning('ricemath:combustion:near_limit', ...
                    '%s: near_limit: an input is within 2 standard deviations of its limit', name);
        end
        if isempty(outputs{k})
            result = entry;
        else
            result.(outputs{k}) = entry;
        end
    end
    result.warnings = unique(warnings);
    result.unavailable = unavailable;
end
