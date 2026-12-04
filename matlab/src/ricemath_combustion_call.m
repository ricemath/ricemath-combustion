function [result, err] = ricemath_combustion_call(name, varargin)
    % RICEMATH_COMBUSTION_CALL Broadcast real inputs and call the MEX gateway.
    % One output throws on a C status; [result, err] returns the status in err.
    % Copyright (c) 2026 Kevin J. Rice
    err = [];
    try
        result = call_gateway(name, varargin);
    catch caught
        if ~strncmp(caught.identifier, 'ricemath:combustion:', 20)
            rethrow(caught);
        end
        result = [];
        err = status_struct(caught.identifier(21:end), caught.message);
        if nargout < 2
            error(caught.identifier, '%s', err.message);
        end
    end
end

function result = call_gateway(name, args)
    if numel(args) == 1 && iscell(args{1})
        inputs = args{1};
        result = ricemath_combustion_mex(name, inputs{:});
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
    result = ricemath_combustion_mex(name, args{:});
end

function err = status_struct(kind, message)
    % Build the caller-visible error: status, kind_name, message and set detail fields.
    kinds = {'invalid_input', 'out_of_range', 'no_solution', 'no_convergence', ...
             'singular', 'null_pointer', 'panic', 'unknown_error'};
    code = find(strcmp(kinds, kind));
    if isempty(code)
        code = 8;
    end
    words = strrep(kind, '_', ' ');
    if ~strncmp(message, words, numel(words))
        message = [words ' ' message];
    end
    err = struct('status', code, 'kind_name', kind, 'message', message);
    split = strfind(message(numel(words) + 2:end), ': ');
    if ~isempty(split)
        text = message(numel(words) + 2:end);
        err.field = text(1:split(1) - 1);
        err.reason = text(split(1) + 2:end);
    end
end
