package combustion

import "cmp"

// ReflectedShock returns dimensionless [Mr, p3/p2, rho3/rho2, T3/T2] for a normal shock reflected from a closed end in a calorically perfect gas.
// Mr is the reflected-front Mach number relative to the gas behind the incident shock; the ratios compare the wall state with the incident-shocked state. Mach 1 returns four ones.
// With q=1/mach, b=1/gamma, h=(gamma-1)/gamma: A=(1+b)((mach-1)/mach)(1+q)/sqrt((2-h q^2)(h+2 b q^2)), Mr=(A+sqrt(A^2+4))/2, then the normal-shock jumps at Mr.
// InvalidInputError checks finite gamma>1 then finite mach>=1.
func ReflectedShock[T Float](gamma, mach T) ([4]T, error) {
	if err := cmp.Or(gammaLower("gamma", gamma, true), gammaLower("mach", mach, false)); err != nil {
		return [4]T{}, err
	}
	q, b := 1/mach, 1/gamma
	h := (gamma - 1) / gamma
	d := T(mach-1) / mach * (1 + q)
	a := T((1+b)*d) / sqrt(T(2-T(h*q)*q)*(h+T(2*b)*q*q))
	mr := (a + sqrt(T(a*a)+4)) / 2
	jump := T(mr-1) * (mr + 1)
	pressure := 1 + T(2/(1+b))*jump
	r := 1 / mr
	density := 1 + T(2*b)*(1-T(r*r))/(h+T(2*b)*r*r)
	return [4]T{mr, pressure, density, pressure / density}, nil
}
