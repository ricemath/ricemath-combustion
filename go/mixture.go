package combustion

// MixtureCpR returns Cp/R = sum(n_j*cp_j/R), in mol for moles n.
// Errors: InvalidInputError for n then t; species OutOfRangeError for t.
func MixtureCpR[T Float](thermo []Thermo[T], n []T, t T) (T, error) {
	return mixtureSum(thermo, n, t, false)
}

// MixtureHR returns H/R = t*sum(n_j*h_j/(R*t)), in mol K.
// Errors: InvalidInputError for n then t; species OutOfRangeError for t.
func MixtureHR[T Float](thermo []Thermo[T], n []T, t T) (T, error) {
	return mixtureSum(thermo, n, t, true)
}

func mixtureSum[T Float](thermo []Thermo[T], n []T, t T, enthalpy bool) (T, error) {
	if _, err := checkMoles("n", len(thermo), n); err != nil {
		return 0, err
	}
	if err := checkPositive("t", t); err != nil {
		return 0, err
	}
	var acc T
	for j, s := range thermo {
		f := s.CpR
		if enthalpy {
			f = s.HRt
		}
		v, err := f(t)
		if err != nil {
			return 0, err
		}
		acc = T(n[j]*v) + acc
	}
	if enthalpy {
		return t * acc, nil
	}
	return acc, nil
}

// MixtureSR returns S/R = sum(n_j*(s_j/R-ln(n_j/N)-ln(pRatio))), in mol.
// Zero moles contribute zero. Errors: InvalidInputError for n, t, then p_ratio;
// species OutOfRangeError for t, including species with zero moles.
func MixtureSR[T Float](thermo []Thermo[T], n []T, t, pRatio T) (T, error) {
	total, err := checkMoles("n", len(thermo), n)
	if err != nil {
		return 0, err
	}
	if err = checkPositive("t", t); err != nil {
		return 0, err
	}
	if err = checkPositive("p_ratio", pRatio); err != nil {
		return 0, err
	}
	return entropySum(thermo, n, total, t, ln(pRatio))
}

func entropySum[T Float](thermo []Thermo[T], n []T, total, t, lnP T) (T, error) {
	var acc T
	for j, s := range thermo {
		v, err := s.SR(t)
		if err != nil {
			return 0, err
		}
		if n[j] > 0 {
			acc = T(n[j]*(v-ln(n[j]/total)-lnP)) + acc
		}
	}
	return acc, nil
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
	if _, err := checkMoles("n", len(thermo), n); err != nil {
		return 0, err
	}
	if err := checkFinite("h_r", hR); err != nil {
		return 0, err
	}
	lo, hi, err := searchRange(thermo)
	if err != nil {
		return 0, err
	}
	return root(func(t T) (T, error) { v, e := MixtureHR(thermo, n, t); return v - hR, e }, lo, hi)
}

// TemperatureFromEntropy finds t in K with S/R = sR (mol) at fixed n and pRatio.
// Errors: InvalidInputError for n, s_r, then p_ratio; NoSolutionError for disjoint
// ranges or an unbracketed target; NoConvergenceError after 200 root iterations.
func TemperatureFromEntropy[T Float](thermo []Thermo[T], n []T, sR, pRatio T) (T, error) {
	total, err := checkMoles("n", len(thermo), n)
	if err != nil {
		return 0, err
	}
	if err = checkFinite("s_r", sR); err != nil {
		return 0, err
	}
	if err = checkPositive("p_ratio", pRatio); err != nil {
		return 0, err
	}
	lnP := ln(pRatio)
	lo, hi, err := searchRange(thermo)
	if err != nil {
		return 0, err
	}
	return root(func(t T) (T, error) { v, e := entropySum(thermo, n, total, t, lnP); return v - sR, e }, lo, hi)
}
