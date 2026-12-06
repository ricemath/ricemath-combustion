package combustion

// GasConstant is the molar gas constant R in J/(mol K).
const GasConstant float64 = 8.31446261815324

// Thermo supplies dimensionless ideal-gas properties at reference pressure.
// Methods check t in K: InvalidInputError for nonfinite or nonpositive t first,
// then OutOfRangeError outside TRange; both errors name "t".
type Thermo[T Float] interface {
	TRange() (T, T)     // Inclusive temperature bounds in K; no errors.
	CpR(t T) (T, error) // cp/R; errors as described above.
	HRt(t T) (T, error) // h/(R t); errors as described above.
	SR(t T) (T, error)  // s/R; errors as described above.
	GRt(t T) (T, error) // g/(R t) = HRt - SR; errors as described above.
}

func commonRange[T Float](thermo []Thermo[T]) (lo, hi T, ok bool) {
	if len(thermo) == 0 {
		return 0, 0, false
	}
	lo, hi = thermo[0].TRange()
	for _, s := range thermo[1:] {
		a, b := s.TRange()
		if a > lo {
			lo = a
		}
		if b < hi {
			hi = b
		}
	}
	return lo, hi, lo < hi
}

func checkTemperature[T Float](name string, t, lo, hi T) error {
	if err := checkPositive(name, t); err != nil {
		return err
	}
	if t < lo || t > hi {
		return &OutOfRangeError{Name: name}
	}
	return nil
}
