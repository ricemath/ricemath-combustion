package combustion

// Equilibrium holds temperature T in K, NTotal = sum(n) in mol, and the total
// solver iterations. Result construction does not validate values or return errors.
type Equilibrium[T Float] struct {
	T          T      // Temperature in K.
	NTotal     T      // Total gas moles.
	Iterations uint32 // Sum of iterations over all solves.
}

// NewEquilibrium stores t (K), nTotal (mol), and iterations unchanged; no errors.
func NewEquilibrium[T Float](t, nTotal T, iterations uint32) Equilibrium[T] {
	return Equilibrium[T]{t, nTotal, iterations}
}

// Rocket holds ideal expansion results. Temperatures are in K, velocities in m/s,
// and remaining fields are dimensionless. Construction performs no validation.
type Rocket[T Float] struct {
	TChamber     T // Chamber temperature in K.
	TThroat      T // Throat temperature in K.
	PtPc         T // Throat pressure / chamber pressure.
	TExit        T // Exit temperature in K.
	VelocityExit T // Exit velocity in m/s.
	AreaRatio    T // Exit area / throat area.
	Cstar        T // p_c A_t / mass flow, in m/s.
	Cf           T // VelocityExit / Cstar, dimensionless.
	IspVacuum    T // VelocityExit + p_e A_e / mass flow, in m/s.
}

// RocketFromArray stores fields in declaration order, unchanged, with no errors.
// Temperatures are in K, velocities in m/s, and pressure/area/thrust ratios unitless.
func RocketFromArray[T Float](v [9]T) Rocket[T] {
	return Rocket[T]{v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8]}
}
