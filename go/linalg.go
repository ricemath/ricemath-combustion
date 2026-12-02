package combustion

// SolveDense solves A x = b in place by first-largest partial pivoting.
// A is row-major, b becomes x; all values are dimensionless. InvalidInputError
// checks a (n >= 1, n*n finite entries), then b (n finite entries).
// SingularError reports an exactly zero or NaN pivot; no condition estimate is made.
func SolveDense[T Float](n int, a, b []T) error {
	if n < 1 || len(a)/n != n || len(a)%n != 0 || !denseFinite(a) {
		return &InvalidInputError{"a", "must hold n * n finite values, n at least 1"}
	}
	if len(b) != n || !denseFinite(b) {
		return &InvalidInputError{"b", "must hold n finite values"}
	}
	for k := range n {
		p, best := -1, T(0)
		for i := k; i < n; i++ {
			if v := abs(a[i*n+k]); v > best {
				p, best = i, v
			}
		}
		if p < 0 {
			return &SingularError{}
		}
		if p != k {
			for j := range n {
				a[k*n+j], a[p*n+j] = a[p*n+j], a[k*n+j]
			}
			b[k], b[p] = b[p], b[k]
		}
		denseEliminate(n, a, b, k)
	}
	for k := n - 1; k >= 0; k-- {
		s := b[k]
		for j := k + 1; j < n; j++ {
			s -= T(a[k*n+j] * b[j])
		}
		b[k] = s / a[k*n+k]
	}
	return nil
}

func denseFinite[T Float](a []T) bool {
	for _, v := range a {
		if !isFinite(v) {
			return false
		}
	}
	return true
}

func denseEliminate[T Float](n int, a, b []T, k int) {
	for i := k + 1; i < n; i++ {
		f := a[i*n+k] / a[k*n+k]
		for j := k; j < n; j++ {
			a[i*n+j] -= T(f * a[k*n+j])
		}
		b[i] -= T(f * b[k])
	}
}
