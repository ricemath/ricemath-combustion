package combustion

import "math"

// Abs is exact and sqrt is correctly rounded, also after conversion to float32,
// matching the corresponding libm results. The other math wrappers use algorithms
// different from Rust libm; float32 inputs are evaluated in float64 then rounded.
// They agree within fixture tolerances, without a bit-for-bit libm guarantee.
func is32[T Float]() bool { return T(1+0x1p-30) == 1 }

func epsilon[T Float]() T {
	if is32[T]() {
		return T(0x1p-23)
	}
	return T(0x1p-52)
}
func fromF64[T Float](v float64) T { return T(v) }
func isFinite[T Float](x T) bool   { return !math.IsInf(float64(x), 0) && !isNan(x) }
func isNan[T Float](x T) bool      { return math.IsNaN(float64(x)) }
func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func cbrt[T Float](x T) T          { return T(math.Cbrt(float64(x))) }
func powf[T Float](x, p T) T       { return T(math.Pow(float64(x), float64(p))) }
func exp[T Float](x T) T           { return T(math.Exp(float64(x))) }

//nolint:revive // Preserve the Rust helper name required by this port.
func exp_m1[T Float](x T) T { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T     { return T(math.Log(float64(x))) }

//nolint:revive // Preserve the Rust helper name required by this port.
func ln_1p[T Float](x T) T { return T(math.Log1p(float64(x))) }

func checkPositive[T Float](name string, v T) error {
	if !isFinite(v) || v <= 0 {
		return &InvalidInputError{name, "must be finite and greater than 0"}
	}
	return nil
}

func checkFinite[T Float](name string, v T) error {
	if !isFinite(v) {
		return &InvalidInputError{name, "must be finite"}
	}
	return nil
}

func checkMoles[T Float](name string, species int, n []T) (T, error) {
	if len(n) != species {
		return 0, &InvalidInputError{name, "must have one value for each species"}
	}
	var total T
	for _, v := range n {
		if !isFinite(v) || v < 0 {
			return 0, &InvalidInputError{name, "each value must be finite and at least 0"}
		}
		total += v
	}
	if total <= 0 || !isFinite(total) {
		return 0, &InvalidInputError{name, "the sum must be finite and greater than 0"}
	}
	return total, nil
}
