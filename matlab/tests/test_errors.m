function test_errors()
    % TEST_ERRORS Public wrappers return caller-owned C diagnostics.
    % Copyright (c) 2026 Kevin J. Rice
    [value, err] = ricemath.combustion.pressure_ratio_from_mach(1, 2);
    assert(isempty(value));
    assert(isstruct(err));
    assert(bitand(err.status, 255), 1);
    assert(err.kind_name, 'invalid_input');
    assert(err.field, 'gamma');
    assert(err.message, 'invalid input gamma: must be finite and above the lower bound');
end

%!test
%! test_errors();

%!test
%! [value, err] = ricemath.combustion.pressure_ratio_from_mach(1.4, 2);
%! assert(isempty(err));
%! assert(value, ricemath.combustion.pressure_ratio_from_mach(1.4, 2));

%!test
%! try
%!     ricemath.combustion.pressure_ratio_from_mach(1, 2);
%!     error('test:missing', 'Expected an error');
%! catch err
%!     assert(err.identifier, 'ricemath:combustion:invalid_input');
%!     assert(err.message, 'invalid input gamma: must be finite and above the lower bound');
%! end

%!test
%! [value, err] = ricemath.combustion.pressure_ratio_from_mach(1, 2);
%! assert(isempty(value));
%! assert(err.kind_name, 'invalid_input');
%! assert(err.reason, 'must be finite and above the lower bound');
