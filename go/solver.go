package combustion

const rootMaxIter uint32 = 200

func sign[T Float](v T) int {
	if v > 0 {
		return 1
	}
	if v < 0 {
		return -1
	}
	return 0
}

// root uses the Illinois form of regula falsi, preserving endpoint evaluation order.
func root[T Float](f func(T) (T, error), a, b T) (T, error) {
	fa, err := f(a)
	if err != nil {
		return 0, err
	}
	fb, err := f(b)
	if err != nil {
		return 0, err
	}
	if sign(fa) == 0 {
		return a, nil
	}
	if sign(fb) == 0 {
		return b, nil
	}
	if sign(fa) == sign(fb) || !isFinite(fa) || !isFinite(fb) {
		return 0, &NoSolutionError{"the target is outside the range of the search"}
	}
	last := 0
	fourEps := T(4) * epsilon[T]()
	for range rootMaxIter {
		lo, hi := a, b
		if a > b {
			lo, hi = b, a
		}
		c := (T(a*fb) - T(b*fa)) / (fb - fa)
		inside := c > lo && c < hi
		if !inside {
			c = a + T((b-a)*T(.5))
		}
		fc, e := f(c)
		if e != nil {
			return 0, e
		}
		if sign(fc) == 0 {
			return c, nil
		}
		if sign(fc) == sign(fb) {
			b, fb = c, fc
			if last == 2 {
				fa = T(fa * T(.5))
			}
			last = 2
		} else {
			a, fa = c, fc
			if last == 1 {
				fb = T(fb * T(.5))
			}
			last = 1
		}
		size := choose(abs(a) > abs(b), abs(a), abs(b))
		if abs(b-a) <= fourEps*size {
			return choose(abs(fa) < abs(fb), a, b), nil
		}
	}
	return 0, &NoConvergenceError{rootMaxIter}
}
