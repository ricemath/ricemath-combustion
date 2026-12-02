package combustion

// EquilibriumWorkLen returns (elements+1)*(elements+2)+2*species float values,
// not bytes, for the Newton matrix, right side, log moles and Gibbs energies.
// Counts are dimensionless and nonnegative; no errors are returned.
func EquilibriumWorkLen(elements, species int) int { return (elements+1)*(elements+2) + 2*species }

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
func (l tpLinear[T]) mu(j int) T { return l.g[j] + l.logs[j] - l.total + l.p }

// orderedSum accumulates in index order, preserving rounding in T.
func orderedSum[T Float](count int, term func(int) T) (sum T) {
	for j := range count {
		sum += term(j)
	}
	return
}

func (l tpLinear[T]) assemble(a, r []T) {
	m := l.e + 1
	for k := range m {
		for i := range m {
			a[k*m+i] = orderedSum(len(l.logs), func(j int) T { return T(l.atom(j, k)*l.atom(j, i)) * exp(l.logs[j]) })
		}
		base := exp(l.total)
		if k < l.e {
			base = l.b[k]
		} else {
			a[k*m+k] -= base
		}
		an := orderedSum(len(l.logs), func(j int) T { return l.atom(j, k) * exp(l.logs[j]) })
		amu := orderedSum(len(l.logs), func(j int) T { return T(l.atom(j, k)*exp(l.logs[j])) * l.mu(j) })
		r[k] = base - an + amu
	}
}

func (l tpLinear[T]) steps(r, n []T) {
	for j := range n {
		n[j] = -l.mu(j) + orderedSum(l.e, func(i int) T { return l.atom(j, i) * r[i] }) + r[l.e]
	}
}

func tpInit[T Float](n, logs []T) T {
	warm := denseFinite(n)
	for _, v := range n {
		warm = warm && v > 0
	}
	total := T(0.1)
	if warm {
		total = orderedSum(len(n), func(j int) T { return n[j] })
	}
	count := orderedSum(len(n), func(int) T { return 1 })
	for j, v := range n {
		logs[j] = ln(total / count)
		if warm {
			logs[j] = ln(v)
		}
	}
	return ln(total)
}

func tpFactor[T Float](logs []T, total T, steps []T, dln T) (T, bool) {
	big, lam2, trace := T(5)*abs(dln), T(1), ln(T(1e-8))
	for j, v := range logs {
		frac, dj := v-total, steps[j]
		if frac > trace {
			if mag := abs(dj); mag > big {
				big = mag
			}
		} else if dj-dln > 0 {
			if next := abs((-frac - T(9.2103404)) / (dj - dln)); next < lam2 {
				lam2 = next
			}
		}
	}
	lam1, limited := T(1), big > 2
	if limited {
		lam1 = 2 / big
	}
	if lam2 < lam1 {
		return lam2, false
	}
	return lam1, !limited
}

func tpSize[T Float](logs []T, total T, steps []T, dln T) T {
	size, trace := abs(dln), ln(T(1e-8))
	for j, v := range logs {
		frac, term := v-total, abs(steps[j])
		if frac > trace {
			term = abs(steps[j])
		} else {
			term = T(exp(frac) * term)
		}
		if term > size {
			size = term
		}
	}
	return size
}

// EquilibriumTp minimizes G/(R t) = sum n_j*(g_j/(R t)+ln(n_j/N)+ln pRatio)
// under A n=b. Temperature t is in K; pRatio is dimensionless, n in mol.
// Checks in order: NoSolutionError for disjoint species ranges; temperature
// InvalidInputError/OutOfRangeError; positive p_ratio; options; n length; work length.
// SingularError propagates from SolveDense; NoConvergenceError includes the final
// extra iteration required after a full step within options.Tol. Workspace is borrowed.
func EquilibriumTp[T Float](system System[T], t, pRatio T, options Options[T], n, work []T) (Equilibrium[T], error) {
	var zero Equilibrium[T]
	if err := tpCheck(system, t, pRatio, options, n, work); err != nil {
		return zero, err
	}
	lnp := ln(pRatio)
	m, s := system.Elements()+1, len(n)
	a, r, logs, g := work[:m*m], work[m*m:m*m+m], work[m*m+m:m*m+m+s], work[m*m+m+s:m*m+m+2*s]
	for j, sp := range system.thermo {
		v, err := sp.GRt(t)
		if err != nil {
			return zero, err
		}
		g[j] = v
	}
	l := tpLinear[T]{system.formula, system.b, g, logs, tpInit(n, logs), lnp, system.Elements()}
	finishing := false
	for it := uint32(0); it < options.MaxIter; it++ {
		l.assemble(a, r)
		if err := SolveDense(m, a, r); err != nil {
			return zero, err
		}
		dln := r[m-1]
		l.steps(r, n)
		lam, full := tpFactor(logs, l.total, n, dln)
		for j, dj := range n {
			logs[j] = T(lam*dj) + logs[j]
		}
		l.total = T(lam*dln) + l.total
		if finishing {
			var total T
			for j, v := range logs {
				n[j] = exp(v)
				total += n[j]
			}
			return NewEquilibrium(t, total, it+1), nil
		}
		finishing = full && tpSize(logs, l.total, n, dln) <= options.Tol
	}
	return zero, &NoConvergenceError{options.MaxIter}
}

func tpCheck[T Float](system System[T], t, pRatio T, options Options[T], n, work []T) error {
	lo, hi, ok := commonRange(system.thermo)
	if !ok {
		return &NoSolutionError{"the temperature ranges of the species do not overlap"}
	}
	if err := checkTemperature("t", t, lo, hi); err != nil {
		return err
	}
	if err := checkPositive("p_ratio", pRatio); err != nil {
		return err
	}
	if err := options.Validate(); err != nil {
		return err
	}
	if len(n) != system.Species() {
		return &InvalidInputError{"n", "must have one value for each species"}
	}
	if len(work) < EquilibriumWorkLen(system.Elements(), system.Species()) {
		return &InvalidInputError{"work", "shorter than equilibrium_work_len"}
	}
	return nil
}
