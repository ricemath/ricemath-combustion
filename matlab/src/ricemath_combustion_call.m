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
