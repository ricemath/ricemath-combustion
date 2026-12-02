package combustion

import (
	"cmp"
	"slices"
)

// EquilibriumWorkLen returns (elements+1)*(elements+2)+2*species values, not bytes.
// Counts are dimensionless and nonnegative; no errors are returned.
func EquilibriumWorkLen(elements, species int) int { return (elements+1)*(elements+2) + 2*species }

// orderedSum accumulates in index order with rounding in T.
func orderedSum[T Float](n int, f func(int) T) (s T) {
	for j := range n {
		s += f(j)
	}
	return
}

func writeValues[T Float](v []T, f func(int) T) {
	for j := range v {
		v[j] = f(j)
	}
}

func choose[V any](yes bool, a, b V) V {
	if yes {
		return a
	}
	return b
}

func inputUnless(ok bool, name, reason string) error {
	if !ok {
		return &InvalidInputError{name, reason}
	}
	return nil
}

type tpLinear[T Float] struct {
	formula, b, g, logs []T
	total, p            T
	e                   int
}

func (l tpLinear[T]) atom(j, k int) T {
	if k == l.e {
		return 1
	}
	return l.formula[k*len(l.logs)+j]
}
func (l tpLinear[T]) mu(j int) T          { return l.g[j] + l.logs[j] - l.total + l.p }
func (l tpLinear[T]) sum(f func(int) T) T { return orderedSum(len(l.logs), f) }
func (l tpLinear[T]) assemble(a, r []T) {
	m := l.e + 1
	for k := range m {
		for i := range m {
			a[k*m+i] = l.sum(func(j int) T { return T(l.atom(j, k)*l.atom(j, i)) * exp(l.logs[j]) })
		}
		base := exp(l.total)
		if k < l.e {
			base = l.b[k]
		} else {
			a[k*m+k] -= base
		}
		an := l.sum(func(j int) T { return l.atom(j, k) * exp(l.logs[j]) })
		amu := l.sum(func(j int) T { return T(l.atom(j, k)*exp(l.logs[j])) * l.mu(j) })
		r[k] = base - an + amu
	}
}

func (l tpLinear[T]) steps(r, n []T) {
	writeValues(n, func(j int) T {
		return -l.mu(j) + orderedSum(l.e, func(i int) T { return l.atom(j, i) * r[i] }) + r[l.e]
	})
}

func tpInit[T Float](n, logs []T) T {
	warm := !slices.ContainsFunc(n, func(v T) bool { return !isFinite(v) || v <= 0 })
	total := choose(warm, orderedSum(len(n), func(j int) T { return n[j] }), T(.1))
	count := orderedSum(len(n), func(int) T { return 1 })
	writeValues(logs, func(j int) T { return ln(choose(warm, n[j], total/count)) })
	return ln(total)
}

func tpFactor[T Float](logs []T, total T, steps []T, dln T) (T, bool) {
	big, lam2, trace := T(5)*abs(dln), T(1), ln(T(1e-8))
	for j, v := range logs {
		frac, dj := v-total, steps[j]
		if frac > trace {
			big = choose(abs(dj) > big, abs(dj), big)
		} else if dj-dln > 0 {
			next := abs((-frac - T(9.2103404)) / (dj - dln))
			lam2 = choose(next < lam2, next, lam2)
		}
	}
	lam1 := choose(big > 2, 2/big, T(1))
	limited := big > 2
	return choose(lam2 < lam1, lam2, lam1), lam2 >= lam1 && !limited
}

func tpSize[T Float](logs []T, total T, steps []T, dln T) T {
	size := abs(dln)
	for j, v := range logs {
		term := abs(steps[j])
		if !(v-total > ln(T(1e-8))) {
			term = T(exp(v-total) * term)
		}
		size = choose(term > size, term, size)
	}
	return size
}

// EquilibriumTp minimizes sum n_j*(g_j/(R t)+ln(n_j/N)+ln pRatio) under A n=b.
// t is in K, pRatio dimensionless, n in mol. Checks: common temperature range
// (NoSolutionError), t (InvalidInputError/OutOfRangeError), p_ratio, options,
// n and work (InvalidInputError). SingularError and NoConvergenceError propagate;
// the finishing iteration counts toward MaxIter. Workspace is borrowed.
func EquilibriumTp[T Float](system System[T], t, pRatio T, options Options[T], n, work []T) (Equilibrium[T], error) {
	var zero Equilibrium[T]
	if err := tpCheck(system, t, pRatio, options, n, work); err != nil {
		return zero, err
	}
	m, s := system.Elements()+1, len(n)
	a, r, logs, g := work[:m*m], work[m*m:m*m+m], work[m*m+m:m*m+m+s], work[m*m+m+s:m*m+m+2*s]
	for j, sp := range system.thermo {
		v, err := sp.GRt(t)
		if err != nil {
			return zero, err
		}
		g[j] = v
	}
	l := tpLinear[T]{system.formula, system.b, g, logs, tpInit(n, logs), ln(pRatio), system.Elements()}
	finishing := false
	for it := uint32(0); it < options.MaxIter; it++ {
		l.assemble(a, r)
		if err := SolveDense(m, a, r); err != nil {
			return zero, err
		}
		dln := r[m-1]
		l.steps(r, n)
		lam, full := tpFactor(logs, l.total, n, dln)
		writeValues(logs, func(j int) T { return T(lam*n[j]) + logs[j] })
		l.total = T(lam*dln) + l.total
		if finishing {
			writeValues(n, func(j int) T { return exp(logs[j]) })
			return NewEquilibrium(t, l.sum(func(j int) T { return n[j] }), it+1), nil
		}
		finishing = full && tpSize(logs, l.total, n, dln) <= options.Tol
	}
	return zero, &NoConvergenceError{options.MaxIter}
}

func tpCheck[T Float](s System[T], t, p T, o Options[T], n, w []T) error {
	lo, hi, ok := commonRange(s.thermo)
	if !ok {
		return &NoSolutionError{"the temperature ranges of the species do not overlap"}
	}
	return cmp.Or(checkTemperature("t", t, lo, hi), checkPositive("p_ratio", p), o.Validate(),
		inputUnless(len(n) == s.Species(), "n", "must have one value for each species"),
		inputUnless(len(w) >= EquilibriumWorkLen(s.Elements(), s.Species()), "work", "shorter than equilibrium_work_len"))
}
