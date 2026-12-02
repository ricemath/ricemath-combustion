package combustion

import "cmp"

// Nasa7 holds caller-supplied cp/R polynomial coefficients in two K intervals.
// Construction returns InvalidInputError; dimensionless property evaluation
// may also return OutOfRangeError. Shared bounds select the lower interval.
type Nasa7[T Float] struct {
	tLow, tMid, tHigh T
	low, high         [7]T
}

// NewNasa7 constructs cp/R = a1+a2*t+...+a5*t^4, with bounds in K.
// InvalidInputError checks t_low, t_mid, t_high, low, high in order.
func NewNasa7[T Float](tLow, tMid, tHigh T, low, high [7]T) (Nasa7[T], error) {
	e := cmp.Or(inputUnless(isFinite(tLow) && tLow > 0, "t_low", "must be finite and greater than 0"),
		inputUnless(isFinite(tMid) && tMid > tLow, "t_mid", "must be finite and greater than t_low"),
		inputUnless(isFinite(tHigh) && tHigh > tMid, "t_high", "must be finite and greater than t_mid"),
		finiteCoefficients("low", low[:]), finiteCoefficients("high", high[:]))
	if e != nil {
		return Nasa7[T]{}, e
	}
	return Nasa7[T]{tLow, tMid, tHigh, low, high}, nil
}

func finiteCoefficients[T Float](name string, a []T) error {
	for _, v := range a {
		if !isFinite(v) {
			return &InvalidInputError{name, "each coefficient must be finite"}
		}
	}
	return nil
}

// TRange returns the inclusive temperature bounds in K; it returns no error.
func (s Nasa7[T]) TRange() (T, T) { return s.tLow, s.tHigh }

func (s Nasa7[T]) coefficients(t T) ([7]T, error) {
	return choose(t <= s.tMid, s.low, s.high), checkTemperature("t", t, s.tLow, s.tHigh)
}

// CpR returns cp/R = a1+t*(a2+t*(a3+t*(a4+t*a5))), dimensionless.
// Errors: InvalidInputError then OutOfRangeError, both naming t.
func (s Nasa7[T]) CpR(t T) (T, error) {
	a, e := s.coefficients(t)
	return a[0] + T(t*(a[1]+T(t*(a[2]+T(t*(a[3]+T(t*a[4]))))))), e
}

// HRt returns h/(R*t) = integral(cp/R dt)/t, dimensionless.
// Errors: InvalidInputError then OutOfRangeError, both naming t.
func (s Nasa7[T]) HRt(t T) (T, error) {
	a, e := s.coefficients(t)
	p := a[3]/4 + T(t*(a[4]/5))
	p = a[2]/3 + T(t*p)
	p = a[1]/2 + T(t*p)
	p = a[0] + T(t*p)
	return p + a[5]/t, e
}

// SR returns s/R = integral(cp/(R*t) dt), dimensionless.
// Errors: InvalidInputError then OutOfRangeError, both naming t.
func (s Nasa7[T]) SR(t T) (T, error) {
	a, e := s.coefficients(t)
	p := a[3]/3 + T(t*(a[4]/4))
	p = a[2]/2 + T(t*p)
	p = a[1] + T(t*p)
	return T(a[0]*ln(t)) + T(t*p) + a[6], e
}

// GRt returns g/(R*t) = h/(R*t)-s/R using a combined polynomial, dimensionless.
// Errors: InvalidInputError then OutOfRangeError, both naming t.
func (s Nasa7[T]) GRt(t T) (T, error) {
	a, e := s.coefficients(t)
	p := a[3]/12 + T(t*(a[4]/20))
	p = a[2]/6 + T(t*p)
	p = a[1]/2 + T(t*p)
	return T(a[0]*(1-ln(t))) - T(t*p) + a[5]/t - a[6], e
}
