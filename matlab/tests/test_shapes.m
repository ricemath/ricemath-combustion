function test_shapes()
    % TEST_SHAPES Slice wrappers must exist before their shape checks can run.
    % Copyright (c) 2026 Kevin J. Rice
    value = ricemath.combustion.solve_dense(2, [2, 0, 0, 4], [6, 8]);
    assert(value, [3; 2]);
end

%!test
%! test_shapes();
