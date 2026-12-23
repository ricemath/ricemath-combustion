package combustion

import (
	"cmp"
	"math"
	"slices"
)

// EquilibriumCondensedWorkLen returns workspace values for gas and pure condensed phases.
func EquilibriumCondensedWorkLen(elements, species int) int {
	m := elements + species + 2
	return m*m + m + 4*species
}

// EquilibriumIonsWorkLen returns workspace values including the charge constraint.
func EquilibriumIonsWorkLen(elements, species int) int {
	return EquilibriumCondensedWorkLen(elements, species)
}

// EquilibriumCondensedTp solves at t (K), pRatio, with gas columns first.
// n receives mol; NTotal counts gas only. Checks gas_species, formula, then TP inputs.
// InvalidInput, OutOfRange, NoSolution, Singular and NoConvergence errors propagate.
func EquilibriumCondensedTp[T Float](s System[T], gasSpecies int, t, pRatio T, o Options[T], n, w []T) (Equilibrium[T], error) {
	if gasSpecies < 1 || gasSpecies > s.Species() {
		return Equilibrium[T]{}, &InvalidInputError{"gas_species", "must be in 1..=species"}
	}
	if err := phaseAtoms(s, -1); err != nil {
		return Equilibrium[T]{}, err
	}
	return phaseSolve(s, gasSpecies, nil, t, pRatio, o, n, w)
}

// EquilibriumIonsTp solves ideal gas ions at t (K), pRatio, with integer charges.
// electron indexes the atomless species of charge -1; n and NTotal include electrons.
// Checks charges, electron, formula, then TP inputs; errors as EquilibriumCondensedTp.
func EquilibriumIonsTp[T Float](s System[T], charges []T, electron int, t, pRatio T, o Options[T], n, w []T) (Equilibrium[T], error) {
	if len(charges) != s.Species() || slices.ContainsFunc(charges, func(v T) bool { return !isFinite(v) || math.Floor(float64(v)) != float64(v) }) || !slices.ContainsFunc(charges, func(v T) bool { return v > 0 }) {
		return Equilibrium[T]{}, &InvalidInputError{"charges", "one finite integer per species and at least one cation required"}
	}
	if electron < 0 || electron >= s.Species() || charges[electron] != -1 || orderedSum(s.Elements(), func(i int) T { return s.formula[i*s.Species()+electron] }) != 0 {
		return Equilibrium[T]{}, &InvalidInputError{"electron", "must index an atomless species of charge -1"}
	}
	if err := phaseAtoms(s, electron); err != nil {
		return Equilibrium[T]{}, err
	}
	return phaseSolve(s, s.Species(), charges, t, pRatio, o, n, w)
}

func phaseAtoms[T Float](s System[T], electron int) error {
	for j := range s.Species() {
		if j != electron && orderedSum(s.Elements(), func(i int) T { return s.formula[i*s.Species()+j] }) <= 0 {
			return &InvalidInputError{"formula", choose(electron < 0, "every species must contain an element", "only the electron may be atomless")}
		}
	}
	return nil
}

type phaseProblem[T Float] struct {
	s          System[T]
	gas        int
	charges, g []T
	p          T
}

func (l phaseProblem[T]) constraints() int { return l.s.Elements() + choose(l.charges != nil, 1, 0) }

func (l phaseProblem[T]) atom(i, j int) T {
	if i < l.s.Elements() {
		return l.s.formula[i*l.s.Species()+j]
	}
	return l.charges[j]
}

func (l phaseProblem[T]) target(i int) T {
	if i < l.s.Elements() {
		return l.s.b[i]
	}
	return 0
}
func (l phaseProblem[T]) mu(j int, logs []T, total T) T { return l.g[j] + logs[j] - total + l.p }
func (l phaseProblem[T]) potential(j int, r []T) T {
	return orderedSum(l.constraints(), func(i int) T { return l.atom(i, j) * r[i] })
}

func (l phaseProblem[T]) coefficient(k, j int) T {
	if k < l.constraints() {
		return l.atom(k, j)
	}
	return choose(j < l.gas, T(1), T(0))
}

func (l phaseProblem[T]) assemble(n, logs []T, total T, active, a, r []T) {
	clear(a)
	clear(r)
	e, m := l.constraints(), l.constraints()+1+len(n)-l.gas
	for k := range m {
		if k <= e {
			residual := choose(k < e, l.target(k), exp(total))
			for j, nj := range n {
				ak := l.coefficient(k, j)
				residual -= T(ak * nj)
				if j < l.gas {
					residual = T(T(ak*nj)*l.mu(j, logs, total)) + residual
					for i := 0; i <= e; i++ {
						a[k*m+i] = T(T(ak*nj)*l.coefficient(i, j)) + a[k*m+i]
					}
				} else if active[j] == 1 {
					a[k*m+e+1+j-l.gas] = ak
				}
			}
			if k == e {
				a[k*m+e] -= exp(total)
			}
			r[k] = residual
		} else {
			j := l.gas + k - e - 1
			if active[j] == 1 {
				for i := range e {
					a[k*m+i] = l.atom(i, j)
				}
				r[k] = l.g[j]
			} else {
				a[k*m+k] = 1
			}
		}
	}
}

func (l phaseProblem[T]) balanced(n []T, tol T) bool {
	for i := range l.constraints() {
		var sum, scale T
		for j, nj := range n {
			term := T(l.atom(i, j) * nj)
			sum += term
			scale += abs(term)
		}
		if abs(sum-l.target(i)) > tol*(scale+abs(l.target(i))) {
			return false
		}
	}
	return true
}

func (l phaseProblem[T]) update(active, r []T, tol T) bool {
	worst, add := -tol, -1
	for j := l.gas; j < len(active); j++ {
		if active[j] == 0 {
			reduced := l.g[j] - l.potential(j, r)
			if reduced < worst {
				worst, add = reduced, j
			}
		}
	}
	if add >= 0 {
		active[add] = 1
		return true
	}
	return false
}

func phaseSolve[T Float](s System[T], gas int, charges []T, t, p T, o Options[T], n, w []T) (Equilibrium[T], error) {
	var zero Equilibrium[T]
	lo, hi, ok := commonRange(s.thermo)
	if !ok {
		return zero, &NoSolutionError{"species ranges do not overlap"}
	}
	if err := cmp.Or(checkTemperature("t", t, lo, hi), checkPositive("p_ratio", p), o.Validate(), inputUnless(len(n) == s.Species(), "n", "must have one value per species"), inputUnless(len(w) >= EquilibriumCondensedWorkLen(s.Elements(), s.Species()), "work", "shorter than equilibrium_condensed_work_len")); err != nil {
		return zero, err
	}
	m := s.Elements() + choose(charges != nil, 1, 0) + 1 + len(n) - gas
	a, r := w[:m*m], w[m*m:m*m+m]
	rest := w[m*m+m:]
	g, logs, steps, active := rest[:len(n)], rest[len(n):2*len(n)], rest[2*len(n):3*len(n)], rest[3*len(n):4*len(n)]
	for j, sp := range s.thermo {
		v, err := sp.GRt(t)
		if err != nil {
			return zero, err
		}
		if !isFinite(v) {
			return zero, &InvalidInputError{"thermo", "chemical potentials must be finite"}
		}
		g[j] = v
	}
	l := phaseProblem[T]{s, gas, charges, g, ln(p)}
	warm := true
	for j, v := range n {
		warm = warm && isFinite(v) && choose(j < gas, v > 0, v >= 0)
	}
	start := orderedSum(len(s.b), func(i int) T { return s.b[i] }) / 2
	var total T
	clear(active)
	for j := range n {
		if j < gas {
			if !warm {
				n[j] = start
			}
			logs[j] = ln(n[j])
			total += n[j]
		} else {
			n[j] = 0
		}
	}
	return l.iterate(t, o, n, a, r, logs, steps, active, ln(total))
}

func (l phaseProblem[T]) iterate(t T, o Options[T], n, a, r, logs, steps, active []T, total T) (Equilibrium[T], error) {
	e, m := l.constraints(), l.constraints()+1+len(n)-l.gas
	for it := uint32(0); it < o.MaxIter; it++ {
		l.assemble(n, logs, total, active, a, r)
		if err := SolveDense(m, a, r); err != nil {
			return Equilibrium[T]{}, err
		}
		dn := r[e]
		size := abs(dn)
		for j := range steps {
			if j < l.gas {
				steps[j] = -l.mu(j, logs, total) + l.potential(j, r) + dn
				size = max(size, abs(steps[j]))
			} else {
				steps[j] = r[e+1+j-l.gas]
			}
		}
		if !isFinite(size) {
			break
		}
		lam := choose(size > 2, 2/size, T(1))
		total = T(lam*dn) + total
		solid, removed := l.advance(n, logs, steps, active, total, lam)
		if slices.ContainsFunc(n, func(v T) bool { return !isFinite(v) }) {
			break
		}
		if removed {
			continue
		}
		if size <= o.Tol && solid <= o.Tol && l.balanced(n, o.Tol) {
			if l.update(active, r, o.Tol) {
				continue
			}
			return NewEquilibrium(t, orderedSum(l.gas, func(j int) T { return n[j] }), it+1), nil
		}
	}
	return Equilibrium[T]{}, &NoConvergenceError{o.MaxIter}
}

func (l phaseProblem[T]) advance(n, logs, steps, active []T, total, lam T) (solid T, removed bool) {
	for j, step := range steps {
		if j < l.gas {
			logs[j] = T(lam*step) + logs[j]
			n[j] = exp(logs[j])
		} else {
			n[j] = T(lam*step) + n[j]
			if n[j] < 0 {
				n[j], active[j], removed = 0, 0, true
			}
			solid = max(solid, abs(step)/exp(total))
		}
	}
	return
}
