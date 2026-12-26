# Methods: options

## Options::validate

Checks the iteration options: `tol` finite with `0 < tol < 1`, else `InvalidInput "tol"`; `max_iter >= 1`, else `InvalidInput "max_iter"`. `tol` is checked first. The default is `tol = sqrt(machine epsilon)` of the float type and `max_iter = 200`. No equation.
