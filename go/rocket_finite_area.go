package combustion

import "cmp"

// FiniteAreaInput holds the inputs of a finite-area combustor rocket: HR is H/R in mol K, PinjRatio the injector/reference pressure, PinjPe the injector/exit pressure (above 1) and AcAt the combustor/throat area ratio (at least 1).
type FiniteAreaInput[T Float] struct {
	HR, PinjRatio, PinjPe, AcAt T
}

// CombustorState holds a station of the combustor: T in K, PRatio pressure/reference pressure, Velocity in m/s and NTotal total gas moles.
type CombustorState[T Float] struct {
	T, PRatio, Velocity, NTotal T
}

// FiniteAreaRocket holds the injector and combustor stations, PInfRatio (the infinite-area chamber pressure ratio) and the nozzle result.
type FiniteAreaRocket[T Float] struct {
	Injector, Combustor CombustorState[T]
	PInfRatio           T
	Rocket              Rocket[T]
}

// RocketFiniteArea is RocketFiniteAreaWithOptions with DefaultOptions.
func RocketFiniteArea[T Float](system System[T], molarMass []T, in FiniteAreaInput[T], nInjector, nCombustor, nExit, work []T) (FiniteAreaRocket[T], error) {
	return RocketFiniteAreaWithOptions(system, molarMass, in, DefaultOptions[T](), nInjector, nCombustor, nExit, work)
}

// RocketFiniteAreaWithOptions solves an equilibrium finite-area combustor by iterating the infinite-area chamber pressure until the momentum balance holds to 64 epsilon, then expands to the exit pressure. Molar masses are in kg/mol; velocities are in m/s.
// InvalidInputError checks molar_mass length and positive values, h_r, pinj_ratio, pinj_pe (>1), ac_at (>=1), options, then n_injector, n_combustor, n_exit lengths and work length. Equilibrium errors propagate; NoSolutionError for nonpositive derived states or mass mismatch; NoConvergenceError after MaxIter passes.
func RocketFiniteAreaWithOptions[T Float](system System[T], molarMass []T, in FiniteAreaInput[T], options Options[T], nInjector, nCombustor, nExit, work []T) (FiniteAreaRocket[T], error) {
	var zero FiniteAreaRocket[T]
	if err := finiteAreaCheck(system, molarMass, in, options, nInjector, nCombustor, nExit, work); err != nil {
		return zero, err
	}
	inj, err := EquilibriumHp(system, in.HR, in.PinjRatio, options, nInjector, work)
	if err != nil {
		return zero, err
	}
	injector := CombustorState[T]{inj.T, in.PinjRatio, 0, inj.NTotal}
	mass := orderedSum(len(nInjector), func(j int) T { return T(nInjector[j] * molarMass[j]) })
	if err := derivedPositive(mass); err != nil {
		return zero, err
	}
	pinf := in.PinjRatio
	for range options.MaxIter {
		flow, throat, combustor, predicted, passErr := finitePass(system, in, options, pinf, mass, nCombustor, nExit, work)
		if passErr != nil {
			return zero, passErr
		}
		diff := predicted/in.PinjRatio - 1
		if diff < 0 {
			diff = -diff
		}
		if diff <= T(64*epsilon[T]()) {
			exit, exitErr := finiteExit(flow, in, throat, pinf, nCombustor, nExit, molarMass, mass, work)
			if exitErr != nil {
				return zero, exitErr
			}
			rocket, nozzleErr := flow.nozzle(throat, exit)
			return FiniteAreaRocket[T]{injector, combustor, pinf, rocket}, nozzleErr
		}
		pinf = T(pinf * T(in.PinjRatio/predicted))
		if err := derivedPositive(pinf); err != nil {
			return zero, err
		}
	}
	return zero, &NoConvergenceError{options.MaxIter}
}

// finiteExit finds the exit state and checks it is below the throat and that the masses match.
// finitePass solves one pass of the pinf iteration: the throat, the combustor end and the predicted injector pressure ratio.
func finitePass[T Float](system System[T], in FiniteAreaInput[T], options Options[T], pinf, mass T, nCombustor, nExit, work []T) (outFlow finiteFlow[T], outThroat, outCombustor CombustorState[T], outPredicted T, err error) {
	var zero3 finiteFlow[T]
	var none CombustorState[T]
	inf, err := EquilibriumHp(system, in.HR, pinf, options, nExit, work)
	if err != nil {
		return zero3, none, none, 0, err
	}
	h0, err := MixtureHR(system.thermo, nExit, inf.T)
	if err != nil {
		return zero3, none, none, 0, err
	}
	entropy, err := MixtureSR(system.thermo, nExit, inf.T, pinf)
	if err != nil {
		return zero3, none, none, 0, err
	}
	flow := finiteFlow[T]{system, options, pinf, mass, inf.T, h0, entropy}
	pt, err := maxFlux(func(q T) (T, error) {
		s, e := flow.state(q, nExit, work)
		return finiteFlux(s), e
	})
	if err != nil {
		return zero3, none, none, 0, err
	}
	throat, err := flow.state(pt, nExit, work)
	if err != nil {
		return zero3, none, none, 0, err
	}
	target := finiteFlux(throat) / in.AcAt
	err = derivedPositive(target)
	if err != nil {
		return zero3, none, none, 0, err
	}
	qc := pt
	if in.AcAt != 1 {
		qc, err = root(func(q T) (T, error) {
			s, e := flow.state(q, nExit, work)
			return finiteFlux(s) - target, e
		}, pt, 1)
		if err != nil {
			return zero3, none, none, 0, err
		}
	}
	copy(nCombustor, nExit)
	combustor, err := flow.state(qc, nCombustor, work)
	if err != nil {
		return zero3, none, none, 0, err
	}
	combustor.Velocity = T(T(target*combustor.NTotal)*combustor.T) / combustor.PRatio
	predicted := combustor.PRatio + T(pinf*combustor.Velocity)/T(in.AcAt*flow.characteristic(throat))
	err = derivedPositive(predicted)
	if err != nil {
		return zero3, none, none, 0, err
	}
	return flow, throat, combustor, predicted, nil
}

func finiteExit[T Float](flow finiteFlow[T], in FiniteAreaInput[T], throat CombustorState[T], pinf T, nCombustor, nExit, molarMass []T, mass T, work []T) (CombustorState[T], error) {
	exit, err := flow.state(T(1/in.PinjPe*in.PinjRatio)/pinf, nExit, work)
	if err != nil {
		return exit, err
	}
	if exit.PRatio >= throat.PRatio {
		return exit, &InvalidInputError{"pinj_pe", "the exit pressure must be below the throat"}
	}
	return exit, cmp.Or(finiteMass(nCombustor, molarMass, mass), finiteMass(nExit, molarMass, mass))
}

func finiteAreaCheck[T Float](system System[T], molarMass []T, in FiniteAreaInput[T], options Options[T], ni, nc, ne, work []T) error {
	return cmp.Or(inputUnless(len(molarMass) == system.Species(), "molar_mass", "must have one value for each species"),
		reactionValues("molar_mass", molarMass, checkPositive[T]), checkFinite("h_r", in.HR), checkPositive("pinj_ratio", in.PinjRatio),
		inputUnless(isFinite(in.PinjPe) && in.PinjPe > 1, "pinj_pe", "must be finite and greater than one"),
		inputUnless(isFinite(in.AcAt) && in.AcAt >= 1, "ac_at", "must be finite and at least one"), options.Validate(),
		inputUnless(len(ni) == system.Species(), "n_injector", "must have one value for each species"),
		inputUnless(len(nc) == system.Species(), "n_combustor", "must have one value for each species"),
		inputUnless(len(ne) == system.Species(), "n_exit", "must have one value for each species"),
		inputUnless(len(work) >= EquilibriumWorkLen(system.Elements(), system.Species()), "work", "shorter than equilibrium_work_len"))
}

type finiteFlow[T Float] struct {
	system                    System[T]
	options                   Options[T]
	pinf, mass, tinf, h0, ent T
}

func finiteFlux[T Float](s CombustorState[T]) T { return s.PRatio * s.Velocity / T(s.NTotal*s.T) }

func derivedPositive[T Float](v T) error {
	return choose(isFinite(v) && v > 0, error(nil), error(&NoSolutionError{"nonfinite or nonpositive derived flow state"}))
}

func finiteMass[T Float](n, molarMass []T, expected T) error {
	actual := orderedSum(len(n), func(j int) T { return T(n[j] * molarMass[j]) })
	d := actual/expected - 1
	if d < 0 {
		d = -d
	}
	return choose(d > T(256*epsilon[T]()), error(&NoSolutionError{"molar masses do not conserve reaction mass"}), error(nil))
}

func (f finiteFlow[T]) state(q T, n, work []T) (CombustorState[T], error) {
	var zero CombustorState[T]
	if err := derivedPositive(q); err != nil {
		return zero, err
	}
	if q > 1 {
		return zero, &InvalidInputError{"pinj_pe", "the exit pressure must be below the throat"}
	}
	if q == 1 {
		r, err := EquilibriumTp(f.system, f.tinf, f.pinf, f.options, n, work)
		return CombustorState[T]{f.tinf, f.pinf, 0, r.NTotal}, err
	}
	r, err := EquilibriumSp(f.system, f.ent, T(f.pinf*q), f.options, n, work)
	if err != nil {
		return zero, err
	}
	h, err := MixtureHR(f.system.thermo, n, r.T)
	if err != nil {
		return zero, err
	}
	dh := f.h0 - h
	abs := func(v T) T { return choose(v < 0, -v, v) }
	if !isFinite(dh) || dh < -T(256*epsilon[T]())*(abs(f.h0)+abs(h)) {
		return zero, &NoSolutionError{"negative or nonfinite kinetic energy"}
	}
	velocity := T(0)
	if dh >= 0 {
		velocity = sqrt(T(2*T(GasConstant)) * dh / f.mass)
	}
	if !isFinite(velocity) {
		return zero, &NoSolutionError{"nonfinite flow velocity"}
	}
	return CombustorState[T]{r.T, T(f.pinf * q), velocity, r.NTotal}, nil
}

func (f finiteFlow[T]) characteristic(t CombustorState[T]) T {
	return T(T(T(f.pinf*t.NTotal)*T(GasConstant))*t.T) / T(T(t.PRatio*f.mass)*t.Velocity)
}

func (f finiteFlow[T]) nozzle(t, e CombustorState[T]) (Rocket[T], error) {
	cstar := f.characteristic(t)
	values := [9]T{
		f.tinf, t.T, t.PRatio / f.pinf, e.T, e.Velocity, finiteFlux(t) / finiteFlux(e), cstar, e.Velocity / cstar,
		e.Velocity + T(T(e.NTotal*T(GasConstant))*e.T)/T(f.mass*e.Velocity),
	}
	for _, v := range values {
		if err := derivedPositive(v); err != nil {
			return Rocket[T]{}, err
		}
	}
	return RocketFromArray(values), nil
}
