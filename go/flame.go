package combustion

// MixtureUR returns U/R = H/R-(sum n_j)*t, in mol K.
// Errors match MixtureHR: InvalidInputError for n then t, OutOfRangeError for t.
func MixtureUR[T Float](thermo []Thermo[T], n []T, t T) (T, error) {
	h, e := MixtureHR(thermo, n, t)
	if e != nil {
		return 0, e
	}
	var total T
	for _, v := range n {
		total += v
	}
	return h - T(total*t), nil
}

// FlameTemperatureHp solves H_products(t)=H_reactants(tReactants), returning K.
// Errors check reactants, common range, t_reactants, products in order;
// InvalidInputError, OutOfRangeError, NoSolutionError or NoConvergenceError.
func FlameTemperatureHp[T Float](thermo []Thermo[T], reactants []T, tReactants T, products []T) (T, error) {
	return flameSolve(thermo, reactants, tReactants, products, T(0), false)
}

// FlameTemperatureUv solves U_products(t)=U_reactants(tReactants), returning K.
// Errors check reactants, common range, t_reactants, products in order;
// InvalidInputError, OutOfRangeError, NoSolutionError or NoConvergenceError.
func FlameTemperatureUv[T Float](thermo []Thermo[T], reactants []T, tReactants T, products []T) (T, error) {
	return flameSolve(thermo, reactants, tReactants, products, T(0), true)
}

// FlameTemperatureHpLoss solves H_products/R=H_reactants/R-heatLossR, returning K.
// Heat loss is in mol K; negative loss adds heat. Errors check reactants,
// common range, t_reactants, products, heat_loss_r in order: InvalidInputError,
// OutOfRangeError, NoSolutionError or NoConvergenceError.
func FlameTemperatureHpLoss[T Float](thermo []Thermo[T], reactants []T, tReactants T, products []T, heatLossR T) (T, error) {
	return flameSolve(thermo, reactants, tReactants, products, heatLossR, false)
}

func flameSolve[T Float](s []Thermo[T], r []T, tr T, p []T, loss T, uv bool) (T, error) {
	if _, e := checkMoles("reactants", len(s), r); e != nil {
		return 0, e
	}
	lo, hi, e := searchRange(s)
	if e != nil {
		return 0, e
	}
	if e = checkTemperature("t_reactants", tr, lo, hi); e != nil {
		return 0, e
	}
	if _, e = checkMoles("products", len(s), p); e != nil {
		return 0, e
	}
	if e = checkFinite("heat_loss_r", loss); e != nil {
		return 0, e
	}
	f := MixtureHR[T]
	if uv {
		f = MixtureUR[T]
	}
	target, e := f(s, r, tr)
	if e != nil {
		return 0, e
	}
	target -= loss
	return root(func(t T) (T, error) { v, err := f(s, p, t); return v - target, err }, lo, hi)
}

// PreheatTemperatureHp solves H_reactants(t)=H_products(tFlame), returning K.
// Errors check reactants, products, common range, t_flame in order:
// InvalidInputError, OutOfRangeError, NoSolutionError or NoConvergenceError.
func PreheatTemperatureHp[T Float](thermo []Thermo[T], reactants, products []T, tFlame T) (T, error) {
	if _, e := checkMoles("reactants", len(thermo), reactants); e != nil {
		return 0, e
	}
	if _, e := checkMoles("products", len(thermo), products); e != nil {
		return 0, e
	}
	lo, hi, e := searchRange(thermo)
	if e != nil {
		return 0, e
	}
	if e = checkTemperature("t_flame", tFlame, lo, hi); e != nil {
		return 0, e
	}
	target, e := MixtureHR(thermo, products, tFlame)
	if e != nil {
		return 0, e
	}
	return root(func(t T) (T, error) { v, err := MixtureHR(thermo, reactants, t); return v - target, err }, lo, hi)
}

// ExplosionPressureRatio returns p2/p1=N_products*tProducts/(N_reactants*tReactants).
// Temperatures are in K; the result is dimensionless. InvalidInputError checks
// reactants, t_reactants, products, t_products in order.
func ExplosionPressureRatio[T Float](reactants []T, tReactants T, products []T, tProducts T) (T, error) {
	nr, e := checkMoles("reactants", len(reactants), reactants)
	if e != nil {
		return 0, e
	}
	if e = checkPositive("t_reactants", tReactants); e != nil {
		return 0, e
	}
	np, e := checkMoles("products", len(reactants), products)
	if e != nil {
		return 0, e
	}
	if e = checkPositive("t_products", tProducts); e != nil {
		return 0, e
	}
	return np * tProducts / (nr * tReactants), nil
}

// CjDetonation returns dimensionless [Mach,p2/p1,rho2/rho1,T2/T1].
// h=(gamma^2-1)*qRt/(2*gamma), Mach=sqrt(1+h)+sqrt(h); qRt=q/(R_specific*T1).
// InvalidInputError checks gamma>1 then q_rt>=0, both finite;
// NoSolutionError reports a nonfinite result.
func CjDetonation[T Float](gamma, qRt T) ([4]T, error) {
	if !isFinite(gamma) || gamma <= 1 {
		return [4]T{}, &InvalidInputError{"gamma", "must be finite and > 1"}
	}
	if !isFinite(qRt) || qRt < 0 {
		return [4]T{}, &InvalidInputError{"q_rt", "must be finite and >= 0"}
	}
	h := (T(gamma*gamma) - 1) * qRt / (2 * gamma)
	mach := sqrt(1+h) + sqrt(h)
	m2 := mach * mach
	d := 1 + T(gamma*m2)
	p := d / (gamma + 1)
	rho := (gamma + 1) * m2 / d
	out := [4]T{mach, p, rho, p * d / ((gamma + 1) * m2)}
	for _, v := range out {
		if !isFinite(v) {
			return [4]T{}, &NoSolutionError{"the detonation state is not finite"}
		}
	}
	return out, nil
}
