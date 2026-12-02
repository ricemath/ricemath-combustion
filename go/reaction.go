package combustion

import "cmp"

// ElementTotals writes b_i = sum_j formula_ij*n_j in moles of atoms, by element rows. Errors: InvalidInputError for empty b, invalid n or dimensions, then nonfinite formula.
func ElementTotals[T Float](formula, n, b []T) error {
	if err := cmp.Or(inputUnless(len(b) > 0, "b", "must not be empty"), elementMoles(formula, n, b), reactionValues("formula", formula, false)); err != nil {
		return err
	}
	writeValues(b, func(i int) T { return orderedSum(len(n), func(j int) T { return T(formula[i*len(n)+j] * n[j]) }) })
	return nil
}

func elementMoles[T Float](formula, n, b []T) error {
	if len(b) == 0 || len(formula)%len(b) != 0 || len(formula)/len(b) != len(n) {
		return &InvalidInputError{"n", "invalid moles or formula dimensions"}
	}
	return reactionValues("n", n, true)
}

func reactionValues[T Float](name string, values []T, nonnegative bool) error {
	for _, v := range values {
		if err := inputUnless(isFinite(v) && (!nonnegative || v >= 0), name, "invalid value"); err != nil {
			return err
		}
	}
	return nil
}

// StoichiometricRatio returns -sum(valence*fuel)/sum(valence*oxidizer), oxidizer units per fuel unit. Errors: InvalidInputError for fuel/oxidizer lengths, then nonfinite valence/fuel/oxidizer; NoSolutionError unless the fuel sum is positive and oxidizer sum negative.
func StoichiometricRatio[T Float](valence, fuel, oxidizer []T) (T, error) {
	if err := cmp.Or(inputUnless(len(fuel) == len(valence), "fuel", "must have one value per element"), inputUnless(len(oxidizer) == len(valence), "oxidizer", "must have one value per element"), reactionValues("valence", valence, false), reactionValues("fuel", fuel, false), reactionValues("oxidizer", oxidizer, false)); err != nil {
		return 0, err
	}
	vf := orderedSum(len(valence), func(i int) T { return T(valence[i] * fuel[i]) })
	vo := orderedSum(len(valence), func(i int) T { return T(valence[i] * oxidizer[i]) })
	if vf <= 0 || vo >= 0 {
		return 0, &NoSolutionError{"fuel sum must be positive and oxidizer sum negative"}
	}
	return -vf / vo, nil
}

// EquivalenceRatio returns stoichiometric oxidizer/fuel divided by ratio, dimensionless. Errors: StoichiometricRatio errors first, then InvalidInputError for nonpositive or nonfinite ratio.
func EquivalenceRatio[T Float](valence, fuel, oxidizer []T, ratio T) (T, error) {
	stoich, err := StoichiometricRatio(valence, fuel, oxidizer)
	if err = cmp.Or(err, checkPositive("ratio", ratio)); err != nil {
		return 0, err
	}
	return stoich / ratio, nil
}

func checkNu[T Float](species int, nu []T) error {
	return cmp.Or(inputUnless(len(nu) == species, "nu", "must have one value per species"), reactionValues("nu", nu, false))
}

func reactionSum[T Float](thermo []Thermo[T], nu []T, t T, kind int) (T, error) {
	if err := checkNu(len(thermo), nu); err != nil {
		return 0, err
	}
	var sum T
	for j, s := range thermo {
		value, err := [4]func(T) (T, error){s.HRt, s.GRt, s.SR, s.CpR}[kind](t)
		if err != nil {
			return 0, err
		}
		sum = T(nu[j]*value) + sum
	}
	return choose(kind == 0, t, choose(kind == 1, T(-1), T(1))) * sum, nil
}

// ReactionHR returns t*sum(nu_j*h_j/(R*t)), in K for molar coefficients. Errors: InvalidInputError for nu length/finiteness, then species errors at t in order, even for zero nu.
func ReactionHR[T Float](thermo []Thermo[T], nu []T, t T) (T, error) {
	return reactionSum(thermo, nu, t, 0)
}

// ReactionLnKp returns -sum(nu_j*g_j/(R*t)), dimensionless with pressures relative to reference pressure. Errors: InvalidInputError for nu length/finiteness, then species errors at t in order, even for zero nu.
func ReactionLnKp[T Float](thermo []Thermo[T], nu []T, t T) (T, error) {
	return reactionSum(thermo, nu, t, 1)
}

// ReactionSR returns sum(nu_j*s_j/R), dimensionless for molar reaction coefficients. Errors: InvalidInputError for nu length/finiteness, then species errors at t in order, even for zero nu.
func ReactionSR[T Float](thermo []Thermo[T], nu []T, t T) (T, error) {
	return reactionSum(thermo, nu, t, 2)
}

// ReactionCpR returns sum(nu_j*cp_j/R), dimensionless for molar reaction coefficients. Errors: InvalidInputError for nu length/finiteness, then species errors at t in order, even for zero nu.
func ReactionCpR[T Float](thermo []Thermo[T], nu []T, t T) (T, error) {
	return reactionSum(thermo, nu, t, 3)
}

// ReactionLnKc returns ln(Kp)-sum(nu)*ln(R*t/pRef), the logarithm of Kc in (mol/m³)^sum(nu). t is in K and pRef in Pa. Errors: InvalidInputError for nu, then p_ref; then species errors at t.
func ReactionLnKc[T Float](thermo []Thermo[T], nu []T, t, pRef T) (T, error) {
	if err := cmp.Or(checkNu(len(thermo), nu), checkPositive("p_ref", pRef)); err != nil {
		return 0, err
	}
	kp, err := ReactionLnKp(thermo, nu, t)
	if err != nil {
		return 0, err
	}
	dn := orderedSum(len(nu), func(i int) T { return nu[i] })
	return kp - T(dn*ln(T(T(GasConstant)*t)/pRef)), nil
}

// ArrheniusRate returns exp(ln(a)+b*ln(t)-eaR/t), in the rate units of a*K^b.
// t and eaR are in K. Errors: InvalidInputError for a (positive), b, ea_r, t (positive), then nonfinite result.
func ArrheniusRate[T Float](a, b, eaR, t T) (T, error) {
	if err := cmp.Or(checkPositive("a", a), checkFinite("b", b), checkFinite("ea_r", eaR), checkPositive("t", t)); err != nil {
		return 0, err
	}
	return reactionResult(exp(ln(a) + T(b*ln(t)) - eaR/t))
}

// ReverseRateConstant returns kf*exp(-lnKc), in reverse rate-constant units for Kc in concentration units. Errors: InvalidInputError for nonnegative finite kf, finite ln_kc, then nonfinite result.
func ReverseRateConstant[T Float](kf, lnKc T) (T, error) {
	if err := cmp.Or(reactionNonnegative("kf", kf), checkFinite("ln_kc", lnKc)); err != nil {
		return 0, err
	}
	return reactionResult(kf * exp(-lnKc))
}

func reactionNonnegative[T Float](name string, v T) error {
	return inputUnless(isFinite(v) && v >= 0, name, "must be finite and nonnegative")
}

func reactionResult[T Float](value T) (T, error) { return value, checkFinite("result", value) }

// RateOfProgress returns kf*product(conc^-nu for nu<0)-kr*product(conc^nu for nu>0). With concentration in mol/m³ and compatible rate constants, the result is mol/(m³ s). Errors: InvalidInputError for kf, kr, conc length/values, nu finiteness, then nonfinite result.
func RateOfProgress[T Float](kf, kr T, conc, nu []T) (T, error) {
	if err := cmp.Or(reactionNonnegative("kf", kf), reactionNonnegative("kr", kr), inputUnless(len(conc) == len(nu), "conc", "must match nu length")); err != nil {
		return 0, err
	}
	if err := cmp.Or(reactionValues("conc", conc, true), checkNu(len(nu), nu)); err != nil {
		return 0, err
	}
	forward, reverse := kf, kr
	for i, c := range conc {
		if nu[i] < 0 {
			forward *= powf(c, -nu[i])
		}
		if nu[i] > 0 {
			reverse *= powf(c, nu[i])
		}
	}
	return reactionResult(forward - reverse)
}
