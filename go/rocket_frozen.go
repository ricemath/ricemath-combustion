package combustion

// FrozenGamma returns Cp/(Cp-N), dimensionless, for fixed moles n at t in K.
// Errors: MixtureCpR errors for n then t, including species errors for zero moles.
func FrozenGamma[T Float](thermo []Thermo[T], n []T, t T) (T, error) {
	cp, err := MixtureCpR(thermo, n, t)
	if err != nil {
		return 0, err
	}
	var total T
	for _, v := range n {
		total += v
	}
	return cp / (cp - total), nil
}

// FrozenSoundSpeed returns sqrt(gamma*N*R*t/m), in m/s, with t in K and molarMass in kg/mol.
// Errors: FrozenGamma errors first; then InvalidInputError for molar_mass length or nonpositive/nonfinite entries.
func FrozenSoundSpeed[T Float](thermo []Thermo[T], n, molarMass []T, t T) (T, error) {
	gamma, err := FrozenGamma(thermo, n, t)
	if err != nil {
		return 0, err
	}
	mass, err := mixtureMass(n, molarMass)
	if err != nil {
		return 0, err
	}
	var total T
	for _, v := range n {
		total += v
	}
	return sqrt(gamma * total * T(GasConstant) * t / mass), nil
}

func mixtureMass[T Float](n, molarMass []T) (T, error) {
	if len(molarMass) != len(n) {
		return 0, &InvalidInputError{"molar_mass", "must have one value for each species"}
	}
	var mass T
	for j, m := range molarMass {
		if err := checkPositive("molar_mass", m); err != nil {
			return 0, err
		}
		mass = T(n[j]*m) + mass
	}
	return mass, nil
}

func frozenInputs[T Float](thermo []Thermo[T], n, molarMass []T, tC, pcPe T) (T, T, error) {
	total, err := checkMoles("n", len(thermo), n)
	if err != nil {
		return 0, 0, err
	}
	mass, err := mixtureMass(n, molarMass)
	if err != nil {
		return 0, 0, err
	}
	lo, hi, ok := commonRange(thermo)
	if !ok {
		return 0, 0, &OutOfRangeError{"t_c"}
	}
	if err := checkTemperature("t_c", tC, lo, hi); err != nil {
		return 0, 0, err
	}
	if !isFinite(pcPe) || pcPe <= 1 {
		return 0, 0, &InvalidInputError{"pc_pe", "must be finite and greater than 1"}
	}
	return total, mass, nil
}

// RocketFrozen expands at fixed composition: u=sqrt(2*R*(Hc-H)/m); the throat maximizes mass flux.
// Temperatures are in K, molarMass in kg/mol, velocities and vacuum impulse in m/s; pcPe is chamber/exit pressure.
// Errors in order: InvalidInputError for n, molar_mass, t_c, pc_pe (>1 and exit below throat);
// OutOfRangeError for t_c outside the common range; species and entropy-inversion errors propagate.
func RocketFrozen[T Float](thermo []Thermo[T], n, molarMass []T, tC, pcPe T) (Rocket[T], error) {
	var result Rocket[T]
	total, mass, err := frozenInputs(thermo, n, molarMass, tC, pcPe)
	if err != nil {
		return result, err
	}
	gas := T(GasConstant)
	hc, err := MixtureHR(thermo, n, tC)
	if err != nil {
		return result, err
	}
	sc, err := MixtureSR(thermo, n, tC, 1)
	if err != nil {
		return result, err
	}
	state := func(p T) (T, T, error) {
		t, err := TemperatureFromEntropy(thermo, n, sc, p)
		if err != nil {
			return 0, 0, err
		}
		h, err := MixtureHR(thermo, n, t)
		if err != nil {
			return 0, 0, err
		}
		return t, sqrt(2 * gas * (hc - h) / mass), nil
	}
	pt, err := maxFlux(func(p T) (T, error) {
		t, u, err := state(p)
		return T(p/(total*t)) * u, err
	})
	if err != nil {
		return result, err
	}
	pe := 1 / pcPe
	if pe >= pt {
		return result, &InvalidInputError{"pc_pe", "the exit pressure must be below the throat"}
	}
	tt, ut, err := state(pt)
	if err != nil {
		return result, err
	}
	te, ue, err := state(pe)
	if err != nil {
		return result, err
	}
	cstar := total * gas * tt / (pt * mass * ut)
	areaRatio := (pt * ut / tt) / (pe * ue / te)
	cf := ue / cstar
	ispVacuum := ue + T(total*gas*te/(mass*ue))
	return RocketFromArray([9]T{tC, tt, pt, te, ue, areaRatio, cstar, cf, ispVacuum}), nil
}

func maxFlux[T Float](flux func(T) (T, error)) (T, error) {
	lo, hi, g := T(0.25), T(0.95), T(0.3819660112501051)
	x1, x2 := lo+T(g*(hi-lo)), hi-T(g*(hi-lo))
	f1, err := flux(x1)
	if err != nil {
		return 0, err
	}
	f2, err := flux(x2)
	if err != nil {
		return 0, err
	}
	for hi-lo > T(sqrt(epsilon[T]())*hi) {
		if f1 >= f2 {
			hi, x2, f2 = x2, x1, f1
			x1 = lo + T(g*(hi-lo))
			f1, err = flux(x1)
		} else {
			lo, x1, f1 = x1, x2, f2
			x2 = hi - T(g*(hi-lo))
			f2, err = flux(x2)
		}
		if err != nil {
			return 0, err
		}
	}
	return (lo + hi) / 2, nil
}
