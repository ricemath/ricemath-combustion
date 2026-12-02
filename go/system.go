package combustion

// System holds species, row-major atom counts formula[i*Species()+j], and element
// totals b in mol of atoms. NewSystem reports InvalidInputError before storage.
// Slices are borrowed; callers must preserve their validated contents.
type System[T Float] struct {
	thermo     []Thermo[T]
	formula, b []T
}

// NewSystem checks thermo (nonempty), b (finite nonnegative entries and positive
// finite sum), then formula (Elements()*Species() finite nonnegative atom counts).
// It returns InvalidInputError naming the first invalid argument; b is in mol.
func NewSystem[T Float](thermo []Thermo[T], formula, b []T) (System[T], error) {
	if len(thermo) == 0 {
		return System[T]{}, &InvalidInputError{"thermo", "must hold at least one species"}
	}
	var total T
	for _, v := range b {
		if !isFinite(v) || v < 0 {
			return System[T]{}, &InvalidInputError{"b", "each value must be finite and at least 0"}
		}
		total += v
	}
	if len(b) == 0 || total <= 0 || !isFinite(total) {
		return System[T]{}, &InvalidInputError{"b", "must not be empty; the sum must be greater than 0"}
	}
	if len(formula)/len(thermo) != len(b) || len(formula)%len(thermo) != 0 {
		return System[T]{}, formulaError()
	}
	for _, v := range formula {
		if !isFinite(v) || v < 0 {
			return System[T]{}, formulaError()
		}
	}
	return System[T]{thermo, formula, b}, nil
}

func formulaError() error {
	return &InvalidInputError{"formula", "must hold elements * species finite values of at least 0"}
}

// Thermo returns borrowed species data in formula-column order; no errors.
func (s System[T]) Thermo() []Thermo[T] { return s.thermo }

// Formula returns borrowed dimensionless atom counts, row by element; no errors.
func (s System[T]) Formula() []T { return s.formula }

// B returns borrowed element totals in mol of atoms; no errors.
func (s System[T]) B() []T { return s.b }

// Elements returns len(B()), the dimensionless element count; no errors.
func (s System[T]) Elements() int { return len(s.b) }

// Species returns len(Thermo()), the dimensionless species count; no errors.
func (s System[T]) Species() int { return len(s.thermo) }
