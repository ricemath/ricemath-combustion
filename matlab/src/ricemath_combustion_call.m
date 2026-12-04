function result = ricemath_combustion_call(name, varargin)
    % RICEMATH_COMBUSTION_CALL Broadcast real inputs and call the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    shape = 0;
    narrow = any(cellfun(@(x) isa(x, 'single'), varargin));
    for idx = 1:numel(varargin)
        value = varargin{idx};
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
            error('ricemath:combustion:invalid_input', 'Inputs must be full real numeric arrays');
        end
        shape = bsxfun(@plus, shape, zeros(size(value)));
    end
    for idx = 1:numel(varargin)
        value = bsxfun(@plus, double(varargin{idx}), shape);
        if narrow
            value = single(value);
        end
        varargin{idx} = value;
    end
    result = ricemath_combustion_mex(name, varargin{:});
end
