package combustion

// Nasa9 holds caller-supplied cp/R = a1/t^2+a2/t+a3+...+a7*t^4
// in one to three K intervals. Construction returns InvalidInputError;
// dimensionless property evaluation may also return OutOfRangeError.
type Nasa9[T Float] struct {
	count  int
	bounds [4]T
	a      [3][9]T
}

// NewNasa9 constructs the nine-term form with K bounds and rows a1..a7,b1,b2.
// InvalidInputError checks interval count, bound count, finite bounds, first
// bound > 0, rising bounds (all named t), then finite coefficients (named a).
func NewNasa9[T Float](bounds []T, coefficients [][9]T) (Nasa9[T], error) {
	var s Nasa9[T]
	count := len(coefficients)
	if count < 1 || count > 3 {
		return s, &InvalidInputError{"t", "must have 1 to 3 intervals"}
	}
	if len(bounds) != count+1 {
		return s, &InvalidInputError{"t", "must have one more bound than intervals"}
	}
	for _, v := range bounds {
		if !isFinite(v) {
			return s, &InvalidInputError{"t", "each bound must be finite"}
		}
	}
	if bounds[0] <= 0 {
		return s, &InvalidInputError{"t", "first bound must be greater than 0"}
	}
	for i, v := range bounds[1:] {
		if bounds[i] >= v {
			return s, &InvalidInputError{"t", "bounds must rise strictly"}
		}
	}
	for _, a := range coefficients {
		for _, v := range a {
			if !isFinite(v) {
				return s, &InvalidInputError{"a", "each coefficient must be finite"}
			}
		}
	}
	s.count = count
	copy(s.bounds[:], bounds)
	copy(s.a[:], coefficients)
	return s, nil
}

// TRange returns inclusive temperature bounds in K; it returns no error.
func (s Nasa9[T]) TRange() (T, T) { return s.bounds[0], s.bounds[s.count] }

func (s Nasa9[T]) coefficients(t T) ([9]T, error) {
	lo, hi := s.TRange()
	if e := checkTemperature("t", t, lo, hi); e != nil {
		return [9]T{}, e
	}
	for i := 0; i < s.count; i++ {
		if t <= s.bounds[i+1] {
			return s.a[i], nil
		}
	}
	return [9]T{}, &OutOfRangeError{"t"}
}

// CpR returns cp/R = a1/t^2+a2/t+a3+t*(a4+t*(a5+t*(a6+t*a7))), dimensionless.
// Errors: InvalidInputError then OutOfRangeError, both naming t.
func (s Nasa9[T]) CpR(t T) (T, error) {
	a, e := s.coefficients(t)
	return a[0]/(t*t) + a[1]/t + a[2] + T(t*(a[3]+T(t*(a[4]+T(t*(a[5]+T(t*a[6]))))))), e
}

// HRt returns h/(R*t) = integral(cp/R dt)/t, dimensionless.
// Errors: InvalidInputError then OutOfRangeError, both naming t.
func (s Nasa9[T]) HRt(t T) (T, error) {
	a, e := s.coefficients(t)
	p := a[5]/4 + T(t*a[6])/5
	p = a[4]/3 + T(t*p)
	p = a[3]/2 + T(t*p)
	return -a[0]/(t*t) + T(a[1]*ln(t))/t + a[2] + T(t*p) + a[7]/t, e
}

// SR returns s/R = integral(cp/(R*t) dt), dimensionless.
// Errors: InvalidInputError then OutOfRangeError, both naming t.
func (s Nasa9[T]) SR(t T) (T, error) {
	a, e := s.coefficients(t)
	p := a[5]/3 + T(t*a[6])/4
	p = a[4]/2 + T(t*p)
	p = a[3] + T(t*p)
	return -a[0]/(2*(t*t)) - a[1]/t + T(a[2]*ln(t)) + T(t*p) + a[8], e
}

// GRt returns g/(R*t) = HRt-SR in its combined nine-term form, dimensionless.
// Errors: InvalidInputError then OutOfRangeError, both naming t.
func (s Nasa9[T]) GRt(t T) (T, error) {
	a, e := s.coefficients(t)
	p := a[5]/12 + T(t*a[6])/20
	p = a[4]/6 + T(t*p)
	p = a[3]/2 + T(t*p)
	return -a[0]/(2*(t*t)) + T(a[1]*(1+ln(t)))/t + T(a[2]*(1-ln(t))) - T(t*p) + a[7]/t - a[8], e
}
