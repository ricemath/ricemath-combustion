# Methods: system

## System::new

Builds a borrowed description of the species set: `thermo` (one `Thermo` for each species), `formula` (elements x species, row-major, atoms of each element in each species) and `b` (moles of each element in the mixture). No data is copied. Checks in order: `thermo` not empty; each `b` finite and >= 0, `b` not empty and its sum finite and > 0 (error name `"b"`); `formula.len() == elements * species` and each value finite and >= 0 (`"formula"`). Errors: `InvalidInput` with those names. The crate holds no species data; the caller gives all three slices.

## System accessors

`System::thermo`, `System::formula`, `System::b` return the stored slices; `System::elements` returns `b.len()`; `System::species` returns `thermo.len()`. No calculation and no error.
