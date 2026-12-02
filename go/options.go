package combustion

// Options controls iteration: the dimensionless full step must be <= Tol.
// Validate reports InvalidInputError for an invalid tolerance or iteration limit.
type Options[T Float] struct {
	Tol     T      // Dimensionless step tolerance, 0 < Tol < 1.
	MaxIter uint32 // Maximum iterations per solve, at least 1.
}

// DefaultOptions returns Tol = sqrt(epsilon) and MaxIter = 200; it cannot fail.
func DefaultOptions[T Float]() Options[T] { return Options[T]{sqrt(epsilon[T]()), 200} }

// Validate checks dimensionless Tol first, then MaxIter, returning InvalidInputError.
func (o Options[T]) Validate() error {
	if !isFinite(o.Tol) || o.Tol <= 0 || o.Tol >= 1 {
		return &InvalidInputError{"tol", "must be finite, greater than 0 and less than 1"}
	}
	if o.MaxIter == 0 {
		return &InvalidInputError{"max_iter", "must be at least 1"}
	}
	return nil
}
