# Methods: nasa9

## Nasa9::new

Stores 1 to 3 temperature intervals of the 9-coefficient form. `bounds` has one more value than `coefficients`; unused intervals hold zeros. Checks in order (error name `"t"` unless stated): 1 to 3 intervals; `bounds.len() == count + 1`; each bound finite; first bound > 0; bounds rise strictly; each coefficient finite (`"a"`). The coefficients are given by the caller; the crate holds no species data.
