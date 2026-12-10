package combustion

// Version is the library version.
const Version = "0.1.1"

// Float is a supported floating-point type, including named Go types.
type Float interface{ ~float32 | ~float64 }
