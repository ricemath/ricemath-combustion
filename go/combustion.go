// Package combustion provides ideal-gas combustion thermochemistry. It ports
// the Rust crate ricemath-combustion in this repository, with caller-supplied
// species coefficients. Temperatures are in K; enthalpies and entropies are
// divided by the gas constant R (K and dimensionless per mole). Pressures are
// ratios to the species reference pressure; velocities are in m/s with molar
// masses in kg/mol.
package combustion

// Version is the library version.
const Version = "0.1.1"

// Float is a supported floating-point type, including named Go types.
type Float interface{ ~float32 | ~float64 }
