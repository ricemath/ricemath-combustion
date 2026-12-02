package combustion

import "errors"

func numericalFailure(err error) bool {
	return errors.Is(err, ErrNoConvergence) || errors.Is(err, ErrSingular)
}

// temperatureRoot walks from the midpoint and refines numerically failing edges.
func temperatureRoot[T Float](f func(T) (T, error), lo, hi T) (T, error) {
	good := T((lo + hi) * T(.5))
	fg, err := f(good)
	if err != nil {
		return 0, err
	}
	end := choose(fg > 0, lo, hi)
	relative := T(1e-3)
	for {
		if fg == 0 {
			return good, nil
		}
		trial := end
		if abs(end-good) > relative*abs(good) {
			trial = good + T((end-good)*T(.5))
		}
		ft, e := f(trial)
		refining := numericalFailure(e)
		if e == nil {
			if ft == 0 || (ft > 0) != (fg > 0) {
				return root(f, trial, good)
			}
			good, fg = trial, ft
		} else if !refining {
			return 0, e
		}
		if refining {
			bad := trial
			for range 30 {
				if abs(bad-good) < relative*abs(good) {
					break
				}
				trial = good + T((bad-good)*T(.5))
				ft, e = f(trial)
				switch {
				case e == nil:
					if ft == 0 || (ft > 0) != (fg > 0) {
						return root(f, trial, good)
					}
					good, fg = trial, ft
				case numericalFailure(e):
					bad = trial
				default:
					return 0, e
				}
			}
		}
		if refining || good == end {
			return 0, &NoSolutionError{"the target is outside the solvable temperature range"}
		}
	}
}

func saturatingAdd(a, b uint32) uint32 {
	if b > ^uint32(0)-a {
		return ^uint32(0)
	}
	return a + b
}

func recoverMoles[T Float](elements int, n, work []T) {
	offset := (elements + 1) * (elements + 2)
	for j := range n {
		n[j] = exp(work[offset+j])
	}
}

func equilibrate[T Float](system System[T], t, p T, primary, relaxed Options[T], previous *T, n, work []T) (Equilibrium[T], error) {
	result, err := EquilibriumTp(system, t, p, primary, n, work)
	if numericalFailure(err) {
		clear(n)
		result, err = EquilibriumTp(system, t, p, primary, n, work)
	}
	if previous != nil {
		if errors.Is(err, ErrNoConvergence) {
			recoverMoles(system.Elements(), n, work)
			restored, e := EquilibriumTp(system, *previous, p, relaxed, n, work)
			if e != nil {
				return Equilibrium[T]{}, e
			}
			result, err = EquilibriumTp(system, t, p, relaxed, n, work)
			if err == nil {
				result.Iterations = saturatingAdd(result.Iterations, restored.Iterations)
			}
		}
		if numericalFailure(err) {
			recoverMoles(system.Elements(), n, work)
			if _, e := EquilibriumTp(system, *previous, p, relaxed, n, work); e != nil {
				return Equilibrium[T]{}, e
			}
		}
	}
	return result, err
}

func hsCheck[T Float](system System[T], name string, value, p T, options Options[T], n, work []T) error {
	if err := checkFinite(name, value); err != nil {
		return err
	}
	if err := checkPositive("p_ratio", p); err != nil {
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

func solveHS[T Float](system System[T], entropy bool, value, p T, options Options[T], n, work []T) (Equilibrium[T], error) {
	var zero Equilibrium[T]
	if err := hsCheck(system, choose(entropy, "s_r", "h_r"), value, p, options, n, work); err != nil {
		return zero, err
	}
	lo, hi, err := searchRange(system.thermo)
	if err != nil {
		return zero, err
	}
	limit := saturatingAdd(options.MaxIter, options.MaxIter)
	internal := Options[T]{max(options.Tol, T(64)*epsilon[T]()), limit}
	relaxed := Options[T]{max(options.Tol, T(64)*sqrt(epsilon[T]())), limit}
	var iterations uint32
	var previous *T
	temp, err := temperatureRoot(func(t T) (T, error) {
		r, e := equilibrate(system, t, p, internal, relaxed, previous, n, work)
		if e != nil {
			return 0, e
		}
		iterations = saturatingAdd(iterations, r.Iterations)
		previous = &t
		var v T
		if entropy {
			v, e = MixtureSR(system.thermo, n, t, p)
		} else {
			v, e = MixtureHR(system.thermo, n, t)
		}
		return v - value, e
	}, lo, hi)
	if err != nil {
		return zero, err
	}
	last, err := equilibrate(system, temp, p, options, relaxed, previous, n, work)
	if err != nil {
		return zero, err
	}
	return NewEquilibrium(temp, last.NTotal, saturatingAdd(iterations, last.Iterations)), nil
}

// EquilibriumHp finds t in K and n in mol where H(n_eq(t),t)/R = hR (mol K).
// pRatio is dimensionless. Checks: h_r, p_ratio, options, n length, work length
// (InvalidInputError), then common range (NoSolutionError). Unsolvable targets
// return NoSolutionError; TP errors propagate. n and work are caller storage.
func EquilibriumHp[T Float](system System[T], hR, pRatio T, options Options[T], n, work []T) (Equilibrium[T], error) {
	return solveHS(system, false, hR, pRatio, options, n, work)
}

// EquilibriumSp finds t in K and n in mol where S(n_eq(t),t,pRatio)/R = sR (mol).
// pRatio is dimensionless. Checks: s_r, p_ratio, options, n length, work length
// (InvalidInputError), then common range (NoSolutionError). Unsolvable targets
// return NoSolutionError; TP errors propagate. n and work are caller storage.
func EquilibriumSp[T Float](system System[T], sR, pRatio T, options Options[T], n, work []T) (Equilibrium[T], error) {
	return solveHS(system, true, sR, pRatio, options, n, work)
}
