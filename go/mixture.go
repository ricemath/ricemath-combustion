package combustion

// MixtureCpR returns Cp/R = sum(n_j*cp_j/R), in mol.
// Errors: InvalidInputError for n then t; species OutOfRangeError for t.
func MixtureCpR[T Float](thermo []Thermo[T], n []T, t T) (T, error) {
	return mixtureValue(thermo, n, t, T(1), 0)
}

// MixtureHR returns H/R = t*sum(n_j*h_j/(R*t)), in mol K.
// Errors: InvalidInputError for n then t; species OutOfRangeError for t.
func MixtureHR[T Float](thermo []Thermo[T], n []T, t T) (T, error) {
	return mixtureValue(thermo, n, t, T(1), 1)
}

// MixtureSR returns S/R = sum(n_j*(s_j/R-ln(n_j/N)-ln(pRatio))), in mol.
// Errors: InvalidInputError for n, t, then p_ratio; species OutOfRangeError for t.
// Zero moles contribute zero but their species temperatures are still checked.
func MixtureSR[T Float](thermo []Thermo[T], n []T, t, pRatio T) (T, error) {
	return mixtureValue(thermo, n, t, pRatio, 2)
}

func mixtureValue[T Float](thermo []Thermo[T], n []T, t, p T, kind int) (T, error) {
	total, err := checkMoles("n", len(thermo), n)
	if err != nil {
		return 0, err
	}
	if err = checkPositive("t", t); err != nil {
		return 0, err
	}
	var lnP T
	if kind == 2 {
		if err = checkPositive("p_ratio", p); err != nil {
			return 0, err
		}
		lnP = ln(p)
	}
	var acc T
	for j, s := range thermo {
		f := s.CpR
		switch kind {
		case 1:
			f = s.HRt
		case 2:
			f = s.SR
		}
		v, e := f(t)
		if e != nil {
			return 0, e
		}
		if kind == 2 {
			if n[j] == 0 {
				continue
			}
			v = v - ln(n[j]/total) - lnP
		}
		acc = T(n[j]*v) + acc
	}
	return choose(kind == 1, t, T(1)) * acc, nil
}

func searchRange[T Float](thermo []Thermo[T]) (T, T, error) {
	lo, hi, ok := commonRange(thermo)
	if !ok {
		return 0, 0, &NoSolutionError{"the temperature ranges of the species do not overlap"}
	}
	return lo, hi, nil
}

// TemperatureFromEnthalpy finds t in K with H/R = hR (mol K) at fixed n.
// Errors: InvalidInputError for n then h_r; NoSolutionError for disjoint ranges
// or an unbracketed target; NoConvergenceError after 200 root iterations.
func TemperatureFromEnthalpy[T Float](thermo []Thermo[T], n []T, hR T) (T, error) {
	return mixtureInverse(thermo, n, hR, T(1), false)
}

// TemperatureFromEntropy finds t in K with S/R = sR (mol) at fixed n and pRatio.
// Errors: InvalidInputError for n, s_r, then p_ratio; NoSolutionError for disjoint
// ranges or an unbracketed target; NoConvergenceError after 200 root iterations.
func TemperatureFromEntropy[T Float](thermo []Thermo[T], n []T, sR, pRatio T) (T, error) {
	return mixtureInverse(thermo, n, sR, pRatio, true)
}

func mixtureInverse[T Float](thermo []Thermo[T], n []T, value, p T, entropy bool) (T, error) {
	if _, err := checkMoles("n", len(thermo), n); err != nil {
		return 0, err
	}
	if err := checkFinite(choose(entropy, "s_r", "h_r"), value); err != nil {
		return 0, err
	}
	if entropy {
		if err := checkPositive("p_ratio", p); err != nil {
			return 0, err
		}
	}
	lo, hi, err := searchRange(thermo)
	if err != nil {
		return 0, err
	}
	return root(func(t T) (T, error) {
		v, e := mixtureValue(thermo, n, t, p, choose(entropy, 2, 1))
		return v - value, e
	}, lo, hi)
}
