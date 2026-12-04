function test_shapes()
    % TEST_SHAPES Slice wrappers must exist before their shape checks can run.
    % Copyright (c) 2026 Kevin J. Rice
    value = ricemath.combustion.solve_dense(2, [2, 0, 0, 4], [6, 8]);
    assert(value, [3; 2]);
end

%!test
%! test_shapes();

%!test
%! % A trapped callback failure must become a C input error in both precisions.
%! for narrow = [false, true]
%!     t = 300;
%!     if narrow
%!         t = single(t);
%!     end
%!     thermo = struct('t_low', 1, 't_high', 1000, ...
%!                     'eval', @(kind, temp) error('test:callback', 'callback failed'));
%!     try
%!         ricemath.combustion.mixture_cp_r(thermo, 1, t);
%!         error('test:missing', 'Expected an error');
%!     catch err
%!         assert(err.identifier, 'ricemath:combustion:invalid_input');
%!     end
%!     thermo.eval = @(kind, temp) [];
%!     try
%!         ricemath.combustion.mixture_cp_r(thermo, 1, t);
%!         error('test:missing', 'Expected an error');
%!     catch err
%!         assert(err.identifier, 'ricemath:combustion:invalid_input');
%!     end
%! end

%!test
%! % A mismatched dense buffer length retains the public error identifier.
%! try
%!     ricemath.combustion.solve_dense(2, [2, 0, 0, 4], 6);
%!     error('test:missing', 'Expected an error');
%! catch err
%!     assert(err.identifier, 'ricemath:combustion:invalid_input');
%! end
