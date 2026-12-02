package combustion

// ElementTotals writes b_i = sum_j formula_ij*n_j in moles of atoms, by element rows.
// Errors: InvalidInputError for empty b, invalid n or dimensions, then nonfinite formula.
func ElementTotals[T Float](formula, n, b []T) error {
	if len(b) == 0 {
		return &InvalidInputError{"b", "must not be empty"}
	}
	if len(formula)%len(b) != 0 || len(formula)/len(b) != len(n) {
		return &InvalidInputError{"n", "invalid moles or formula dimensions"}
	}
	for _, v := range n {
		if !isFinite(v) || v < 0 {
			return &InvalidInputError{"n", "invalid moles or formula dimensions"}
		}
	}
	if err := reactionFinite("formula", formula); err != nil {
		return err
	}
	clear(b)
	for i := range b {
		for j, v := range n {
			b[i] = T(formula[i*len(n)+j]*v) + b[i]
		}
	}
	return nil
}

func reactionFinite[T Float](name string, values []T) error {
	for _, v := range values {
		if !isFinite(v) {
			return &InvalidInputError{name, "each value must be finite"}
		}
	}
	return nil
}

// StoichiometricRatio returns -sum(valence*fuel)/sum(valence*oxidizer), oxidizer units per fuel unit.
// Errors: InvalidInputError for fuel/oxidizer lengths, then nonfinite valence/fuel/oxidizer;
// NoSolutionError unless the fuel sum is positive and oxidizer sum negative.
func StoichiometricRatio[T Float](valence, fuel, oxidizer []T) (T, error) {
	if len(fuel) != len(valence) {
		return 0, &InvalidInputError{"fuel", "must have one value per element"}
	}
	if len(oxidizer) != len(valence) {
		return 0, &InvalidInputError{"oxidizer", "must have one value per element"}
	}
	for _, c := range []struct {
		name   string
		values []T
	}{{"valence", valence}, {"fuel", fuel}, {"oxidizer", oxidizer}} {
		if err := reactionFinite(c.name, c.values); err != nil {
			return 0, err
		}
	}
	var vf, vo T
	for i, v := range valence {
		vf = T(v*fuel[i]) + vf
		vo = T(v*oxidizer[i]) + vo
	}
	if vf <= 0 || vo >= 0 {
		return 0, &NoSolutionError{"fuel sum must be positive and oxidizer sum negative"}
	}
	return -vf / vo, nil
}

// EquivalenceRatio returns stoichiometric oxidizer/fuel divided by ratio, dimensionless.
// Errors: StoichiometricRatio errors first, then InvalidInputError for nonpositive or nonfinite ratio.
func EquivalenceRatio[T Float](valence, fuel, oxidizer []T, ratio T) (T, error) {
	stoich, err := StoichiometricRatio(valence, fuel, oxidizer)
	if err != nil {
		return 0, err
	}
	if err := checkPositive("ratio", ratio); err != nil {
		return 0, err
	}
	return stoich / ratio, nil
}

func checkNu[T Float](species int, nu []T) error {
	if len(nu) != species {
		return &InvalidInputError{"nu", "must have one value per species"}
	}
	return reactionFinite("nu", nu)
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
	return sum, nil
}

// ReactionHR returns t*sum(nu_j*h_j/(R*t)), in K for molar coefficients.
// Errors: InvalidInputError for nu length/finiteness, then species errors at t in order, even for zero nu.
func ReactionHR[T Float](thermo []Thermo[T], nu []T, t T) (T, error) {
	sum, err := reactionSum(thermo, nu, t, 0)
	if err != nil {
		return 0, err
	}
	return t * sum, nil
}

// ReactionLnKp returns -sum(nu_j*g_j/(R*t)), dimensionless with pressures relative to reference pressure.
// Errors: InvalidInputError for nu length/finiteness, then species errors at t in order, even for zero nu.
func ReactionLnKp[T Float](thermo []Thermo[T], nu []T, t T) (T, error) {
	sum, err := reactionSum(thermo, nu, t, 1)
	if err != nil {
		return 0, err
	}
	return -sum, nil
}

// ReactionSR returns sum(nu_j*s_j/R), dimensionless for molar reaction coefficients.
// Errors: InvalidInputError for nu length/finiteness, then species errors at t in order, even for zero nu.
func ReactionSR[T Float](thermo []Thermo[T], nu []T, t T) (T, error) {
	return reactionSum(thermo, nu, t, 2)
}

// ReactionCpR returns sum(nu_j*cp_j/R), dimensionless for molar reaction coefficients.
// Errors: InvalidInputError for nu length/finiteness, then species errors at t in order, even for zero nu.
func ReactionCpR[T Float](thermo []Thermo[T], nu []T, t T) (T, error) {
	return reactionSum(thermo, nu, t, 3)
}

// ReactionLnKc returns ln(Kp)-sum(nu)*ln(R*t/pRef), the logarithm of Kc in (mol/m³)^sum(nu).
// t is in K and pRef in Pa. Errors: InvalidInputError for nu, then p_ref; then species errors at t.
func ReactionLnKc[T Float](thermo []Thermo[T], nu []T, t, pRef T) (T, error) {
	if err := checkNu(len(thermo), nu); err != nil {
		return 0, err
	}
	if err := checkPositive("p_ref", pRef); err != nil {
		return 0, err
	}
	kp, err := ReactionLnKp(thermo, nu, t)
	if err != nil {
		return 0, err
	}
	var dn T
	for _, v := range nu {
		dn += v
	}
	return kp - T(dn*ln(T(T(GasConstant)*t)/pRef)), nil
}

// ArrheniusRate returns exp(ln(a)+b*ln(t)-eaR/t), in the rate units of a*K^b.
// t and eaR are in K. Errors: InvalidInputError for a (positive), b, ea_r, t (positive), then nonfinite result.
func ArrheniusRate[T Float](a, b, eaR, t T) (T, error) {
	if err := checkPositive("a", a); err != nil {
		return 0, err
	}
	if err := checkFinite("b", b); err != nil {
		return 0, err
	}
	if err := checkFinite("ea_r", eaR); err != nil {
		return 0, err
	}
	if err := checkPositive("t", t); err != nil {
		return 0, err
	}
	return reactionResult(exp(ln(a) + T(b*ln(t)) - eaR/t))
}

// ReverseRateConstant returns kf*exp(-lnKc), in reverse rate-constant units for Kc in concentration units.
// Errors: InvalidInputError for nonnegative finite kf, finite ln_kc, then nonfinite result.
func ReverseRateConstant[T Float](kf, lnKc T) (T, error) {
	if err := reactionNonnegative("kf", kf); err != nil {
		return 0, err
	}
	if err := checkFinite("ln_kc", lnKc); err != nil {
		return 0, err
	}
	return reactionResult(kf * exp(-lnKc))
}

func reactionNonnegative[T Float](name string, v T) error {
	if !isFinite(v) || v < 0 {
		return &InvalidInputError{name, "must be finite and nonnegative"}
	}
	return nil
}

func reactionResult[T Float](value T) (T, error) {
	if !isFinite(value) {
		return 0, &InvalidInputError{"result", "must be finite"}
	}
	return value, nil
}

// RateOfProgress returns kf*product(conc^-nu for nu<0)-kr*product(conc^nu for nu>0).
// With concentration in mol/m³ and compatible rate constants, the result is mol/(m³ s).
// Errors: InvalidInputError for kf, kr, conc length/values, nu finiteness, then nonfinite result.
func RateOfProgress[T Float](kf, kr T, conc, nu []T) (T, error) {
	if err := reactionNonnegative("kf", kf); err != nil {
		return 0, err
	}
	if err := reactionNonnegative("kr", kr); err != nil {
		return 0, err
	}
	if len(conc) != len(nu) {
		return 0, &InvalidInputError{"conc", "must match nu length"}
	}
	for _, c := range conc {
		if err := reactionNonnegative("conc", c); err != nil {
			return 0, err
		}
	}
	if err := checkNu(len(nu), nu); err != nil {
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
