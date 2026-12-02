package combustion

import "cmp"

// RocketShifting expands an HP equilibrium chamber along its equilibrium isentrope, with u=sqrt(2*R*(Hc-H)/m) and a throat maximizing mass flux.
// hR is H/R in mol K, molarMass in kg/mol, pcRatio chamber/reference pressure, pcPe chamber/exit pressure. Result temperatures are in K and velocities in m/s; n ends at the exit composition.
// InvalidInputError checks molar_mass length/positive finite values, finite h_r, positive finite pc_ratio, finite pc_pe>1, options, n length, work length in order, and exit below throat. Equilibrium and mixture errors propagate, including NoSolutionError for unreachable states.
func RocketShifting[T Float](system System[T], molarMass []T, hR, pcRatio, pcPe T, options Options[T], n, work []T) (Rocket[T], error) {
	var zero Rocket[T]
	if err := shiftingCheck(system, molarMass, hR, pcRatio, pcPe, options, n, work); err != nil {
		return zero, err
	}
	chamber, err := EquilibriumHp(system, hR, pcRatio, options, n, work)
	if err != nil {
		return zero, err
	}
	hc, err := MixtureHR(system.thermo, n, chamber.T)
	if err != nil {
		return zero, err
	}
	sc, err := MixtureSR(system.thermo, n, chamber.T, pcRatio)
	if err != nil {
		return zero, err
	}
	mass := orderedSum(len(n), func(j int) T { return T(n[j] * molarMass[j]) })
	gas := T(GasConstant)
	state := func(p T) (T, T, T, error) {
		r, e := EquilibriumSp(system, sc, pcRatio*p, options, n, work)
		if e != nil {
			return 0, 0, 0, e
		}
		h, e := MixtureHR(system.thermo, n, r.T)
		return r.T, sqrt(2 * gas * (hc - h) / mass), r.NTotal, e
	}
	pt, err := maxFlux(func(p T) (T, error) { t, u, total, e := state(p); return T(p/(total*t)) * u, e })
	if err != nil {
		return zero, err
	}
	pe := 1 / pcPe
	if pe >= pt {
		return zero, &InvalidInputError{"pc_pe", "the exit pressure must be below the throat"}
	}
	tt, ut, nt, err := state(pt)
	if err != nil {
		return zero, err
	}
	te, ue, ne, err := state(pe)
	if err != nil {
		return zero, err
	}
	cstar := nt * gas * tt / (pt * mass * ut)
	areaRatio := (pt * ut / (nt * tt)) / (pe * ue / (ne * te))
	cf := ue / cstar
	ispVacuum := ue + T(ne*gas*te/(mass*ue))
	return RocketFromArray([9]T{chamber.T, tt, pt, te, ue, areaRatio, cstar, cf, ispVacuum}), nil
}

func shiftingCheck[T Float](system System[T], molarMass []T, hR, pcRatio, pcPe T, options Options[T], n, work []T) error {
	return cmp.Or(inputUnless(len(molarMass) == system.Species(), "molar_mass", "must have one value for each species"),
		reactionValues("molar_mass", molarMass, checkPositive[T]), checkFinite("h_r", hR), checkPositive("pc_ratio", pcRatio),
		inputUnless(isFinite(pcPe) && pcPe > 1, "pc_pe", "must be finite and greater than 1"), options.Validate(),
		inputUnless(len(n) == system.Species(), "n", "must have one value for each species"),
		inputUnless(len(work) >= EquilibriumWorkLen(system.Elements(), system.Species()), "work", "shorter than equilibrium_work_len"))
}
