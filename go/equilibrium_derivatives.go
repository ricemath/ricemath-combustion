package combustion

// EquilibriumDerivativeValues holds composition, heat capacities in units of R,
// volume logarithmic derivatives, Cp/Cv (Gamma), and isentropic exponent GammaS.
type EquilibriumDerivativeValues[T Float] struct {
	Equilibrium                                 Equilibrium[T]
	CpR, CvR, DlnvDlnt, DlnvDlnp, Gamma, GammaS T
}

// EquilibriumDerivativesWorkLen returns the workspace length in float values.
func EquilibriumDerivativesWorkLen(elements, species int) int {
	return 2*(elements+1)*(elements+1) + 2*(elements+1) + 2*species
}

// EquilibriumDerivatives returns gas equilibrium derivatives at t (K), pRatio.
// n receives mol. Checks work first, then those of EquilibriumTp; Singular propagates.
func EquilibriumDerivatives[T Float](s System[T], t, pRatio T, o Options[T], n, w []T) (EquilibriumDerivativeValues[T], error) {
	var zero EquilibriumDerivativeValues[T]
	if len(w) < EquilibriumDerivativesWorkLen(s.Elements(), s.Species()) {
		return zero, &InvalidInputError{"work", "shorter than equilibrium_derivatives_work_len"}
	}
	eq, err := EquilibriumTp(s, t, pRatio, o, n, w)
	if err != nil {
		return zero, err
	}
	e, m := s.Elements(), s.Elements()+1
	a, b, rt, rp := w[:m*m], w[m*m:2*m*m], w[2*m*m:2*m*m+m], w[2*m*m+m:2*m*m+2*m]
	total := orderedSum(len(n), func(j int) T { return n[j] })
	var frozen T
	for j, sp := range s.thermo {
		cp, er := sp.CpR(eq.T)
		if er != nil {
			return zero, er
		}
		frozen = T(n[j]*cp) + frozen
	}
	if err := derivativeMatrix(s, eq.T, n, a, rt, rp); err != nil {
		return zero, err
	}
	copy(b, a)
	if err := SolveDense(m, a, rt); err != nil {
		return zero, err
	}
	if err := SolveDense(m, b, rp); err != nil {
		return zero, err
	}
	reaction, err := derivativeReaction(s, eq.T, n, rt)
	if err != nil {
		return zero, err
	}
	cp, x, y := frozen+reaction, 1+rt[e], rp[e]-1
	cv := cp + T(T(T(total*x)*x)/y)
	gamma := cp / cv
	return EquilibriumDerivativeValues[T]{eq, cp, cv, x, y, gamma, -gamma / y}, nil
}

// EquilibriumSoundSpeed returns sqrt(GammaS*N*R*t/mass) in m/s; molarMass is kg/mol.
// Checks one finite positive mass per species before EquilibriumDerivatives checks.
func EquilibriumSoundSpeed[T Float](s System[T], t, pRatio T, molarMass []T, o Options[T], n, w []T) (T, error) {
	if len(molarMass) != s.Species() {
		return 0, &InvalidInputError{"molar_mass", "must have one value for each species"}
	}
	for _, mass := range molarMass {
		if err := checkPositive("molar_mass", mass); err != nil {
			return 0, err
		}
	}
	d, err := EquilibriumDerivatives(s, t, pRatio, o, n, w)
	if err != nil {
		return 0, err
	}
	mass := orderedSum(len(n), func(j int) T { return n[j] * molarMass[j] })
	return sqrt(T(T(T(d.GammaS*d.Equilibrium.NTotal)*T(GasConstant))*d.Equilibrium.T) / mass), nil
}

func derivativeReaction[T Float](s System[T], t T, n, rt []T) (T, error) {
	e := s.Elements()
	var reaction T
	for j, sp := range s.thermo {
		h, er := sp.HRt(t)
		if er != nil {
			return 0, er
		}
		sum := orderedSum(e, func(i int) T { return s.formula[i*len(n)+j] * rt[i] })
		reaction = T(T(n[j]*h)*(rt[e]+sum+h)) + reaction
	}
	return reaction, nil
}

func derivativeMatrix[T Float](s System[T], t T, n, a, rt, rp []T) error {
	e, m := s.Elements(), s.Elements()+1
	total := orderedSum(len(n), func(j int) T { return n[j] })
	coeff := func(k, j int) T {
		if k == e {
			return 1
		}
		return s.formula[k*len(n)+j]
	}
	for k := range m {
		for i := range m {
			sum := orderedSum(len(n), func(j int) T { return T(coeff(k, j)*coeff(i, j)) * n[j] })
			a[k*m+i] = choose(i == e && k == e, sum-total, sum)
		}
		var sa, sah T
		for j, sp := range s.thermo {
			h, er := sp.HRt(t)
			if er != nil {
				return er
			}
			v := T(coeff(k, j) * n[j])
			sa += v
			sah = T(v*h) + sah
		}
		rt[k], rp[k] = -sah, sa
	}
	return nil
}
