# Methods: uncertain

## Measured::new

`Measured<T>` holds a value and a standard deviation in the units of the value. `Measured::new(value, std_dev)` returns the pair when `std_dev` is finite and >= 0; otherwise `UncertainError::BadStdDev` (with an empty input name; the function that takes the number fills the name). The value is not checked here; the function that uses it checks its own range.

## Measured accessors

`Measured::exact(value)` is the value with standard deviation zero. `Measured::value` and `Measured::std_dev` return the stored fields. No calculation and no error.

## The `_u` and `_propagate` forms

Each `<name>_u` and `<name>_propagate` function in the crate calls the plain function for the nominal result, and gets the derivatives with dual numbers (`Dual<N>`: a value with `N` partial derivatives, with the operations `+ - * /`). They are same-as entries of the plain function in the register; their completeness is that of the plain function.
