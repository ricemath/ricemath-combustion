package combustion

import "cmp"

// EquilibriumNewtonWorkLen returns the number of workspace values, not bytes.
func EquilibriumNewtonWorkLen(elements, species int) int {
	return (elements+2)*(elements+2) + elements + 2 + 2*species
}

// EquilibriumNewtonTp solves the combined gas Newton system at t (K) and pRatio.
// n receives mol. Errors name t, p_ratio, options, n or work; numerical errors propagate.
func EquilibriumNewtonTp[T Float](s System[T], t, pRatio T, o Options[T], n, w []T) (Equilibrium[T], error) {
	return newtonSolve(s, 0, 0, t, pRatio, o, n, w)
}

// EquilibriumNewtonHp assigns H/R (mol K) and pressure; tStart is a guess in K.
// Nonfinite h_r is checked first; subsequent errors are those of EquilibriumNewtonTp.
func EquilibriumNewtonHp[T Float](s System[T], hR, pRatio, tStart T, o Options[T], n, w []T) (Equilibrium[T], error) {
	if err := checkFinite("h_r", hR); err != nil {
		return Equilibrium[T]{}, err
	}
	return newtonSolve(s, 1, hR, tStart, pRatio, o, n, w)
}

// EquilibriumNewtonSp assigns S/R (mol, including mixing) and pressure, starting in K.
// Nonfinite s_r is checked first; subsequent errors are those of EquilibriumNewtonTp.
func EquilibriumNewtonSp[T Float](s System[T], sR, pRatio, tStart T, o Options[T], n, w []T) (Equilibrium[T], error) {
	if err := checkFinite("s_r", sR); err != nil {
		return Equilibrium[T]{}, err
	}
	return newtonSolve(s, 2, sR, tStart, pRatio, o, n, w)
}

type newtonPoint[T Float] struct {
	s                   System[T]
	mode                int
	target, t, p, total T
	logs                []T
}

func (l newtonPoint[T]) factor(k, j int, h T) T {
	e := l.s.Elements()
	if k < e {
		return l.s.formula[k*l.s.Species()+j]
	}
	return choose(k == e, T(1), h)
}

func (l newtonPoint[T]) properties(j int) (h, mu T, err error) {
	sp := l.s.thermo[j]
	h, err = sp.HRt(l.t)
	if err != nil {
		return
	}
	g, err := sp.GRt(l.t)
	if err != nil {
		return
	}
	mu = g + l.logs[j] - l.total + l.p
	return
}

func (l newtonPoint[T]) assemble(a, r []T) error {
	clear(a)
	clear(r)
	e, m := l.s.Elements(), l.s.Elements()+2
	var hs, ss, cf T
	for j := range l.logs {
		h, mu, err := l.properties(j)
		if err != nil {
			return err
		}
		nj := exp(l.logs[j])
		hs = T(nj*h) + hs
		ss = T(nj*(h-mu)) + ss
		cp, err := l.s.thermo[j].CpR(l.t)
		if err != nil {
			return err
		}
		cf = T(nj*cp) + cf
		for k := 0; k <= e; k++ {
			c := l.factor(k, j, h)
			for col := range m {
				a[k*m+col] = T(T(c*l.factor(col, j, h))*nj) + a[k*m+col]
			}
			r[k] = r[k] - T(c*nj) + T(T(c*nj)*mu)
		}
	}
	for k := range e {
		r[k] += l.s.b[k]
	}
	r[e] += exp(l.total)
	a[e*m+e] -= exp(l.total)
	if l.mode == 0 {
		a[m*m-1] = 1
		return nil
	}
	r[m-1] = choose(l.mode == 1, l.target/l.t-hs, l.target-ss)
	mus, err := l.stateRow(a)
	if err != nil {
		return err
	}
	a[m*m-1] += cf
	r[m-1] += mus
	return nil
}

func newtonFactor[T Float](logs []T, total T, steps []T, dn, dt T) (T, bool) {
	big, lam2 := max(T(5)*abs(dn), T(5)*abs(dt)), T(1)
	for j, v := range logs {
		frac := v - total
		if frac > ln(T(1e-8)) {
			big = max(big, abs(steps[j]))
		} else if steps[j]-dn > 0 {
			lam2 = min(lam2, abs((-frac-T(9.2103404))/(steps[j]-dn)))
		}
	}
	lam1 := choose(big > 2, 2/big, T(1))
	return min(lam1, lam2), lam2 >= lam1 && big <= 2
}

func newtonSolve[T Float](s System[T], mode int, target, t, p T, o Options[T], n, w []T) (Equilibrium[T], error) {
	var zero Equilibrium[T]
	lo, hi, ok := commonRange(s.thermo)
	if !ok {
		return zero, &NoSolutionError{"the temperature ranges of the species do not overlap"}
	}
	if err := cmp.Or(checkTemperature(choose(mode == 0, "t", "t_start"), t, lo, hi), checkPositive("p_ratio", p), o.Validate(), inputUnless(len(n) == s.Species(), "n", "must have one value for each species"), inputUnless(len(w) >= EquilibriumNewtonWorkLen(s.Elements(), s.Species()), "work", "shorter than equilibrium_newton_work_len")); err != nil {
		return zero, err
	}
	m := s.Elements() + 2
	a, r, logs := w[:m*m], w[m*m:m*m+m], w[m*m+m:m*m+m+len(n)]
	l := newtonPoint[T]{s, mode, target, t, ln(p), tpInit(n, logs), logs}
	finishing := false
	for it := uint32(0); it < o.MaxIter; it++ {
		if err := l.assemble(a, r); err != nil {
			return zero, err
		}
		if err := SolveDense(m, a, r); err != nil {
			return zero, err
		}
		dn, dt := r[m-2], r[m-1]
		for j := range n {
			h, mu, err := l.properties(j)
			if err != nil {
				return zero, err
			}
			sum := orderedSum(m-2, func(i int) T { return l.factor(i, j, h) * r[i] })
			n[j] = -mu + sum + dn + T(h*dt)
		}
		lam, full := newtonFactor(logs, l.total, n, dn, dt)
		writeValues(logs, func(j int) T { return T(lam*n[j]) + logs[j] })
		l.total = T(lam*dn) + l.total
		l.t = max(lo, min(hi, T(l.t*exp(T(lam*dt)))))
		if finishing {
			writeValues(n, func(j int) T { return exp(logs[j]) })
			return NewEquilibrium(l.t, orderedSum(len(n), func(j int) T { return n[j] }), it+1), nil
		}
		finishing = full && max(abs(dt), tpSize(logs, l.total, n, dn)) <= o.Tol
	}
	return zero, &NoConvergenceError{o.MaxIter}
}

func (l newtonPoint[T]) stateRow(a []T) (T, error) {
	m := l.s.Elements() + 2
	var mus T
	for j := range l.logs {
		h, mu, err := l.properties(j)
		if err != nil {
			return 0, err
		}
		nj := exp(l.logs[j])
		c := choose(l.mode == 2, h-mu, h)
		for col := range m {
			a[(m-1)*m+col] = T(T(c*l.factor(col, j, h))*nj) + a[(m-1)*m+col]
		}
		mus = T(T(c*nj)*mu) + mus
	}
	return mus, nil
}
