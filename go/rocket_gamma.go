package combustion

import "cmp"

func gammaLower[T Float](name string, value T, strict bool) error {
	return inputUnless(isFinite(value) && (value > 1 || (!strict && value == 1)), name, "must be finite and above the lower bound")
}

func gammaPressure[T Float](pePc T) error {
	return cmp.Or(checkPositive("pe_pc", pePc), inputUnless(pePc <= 1, "pe_pc", "must be at most 1"))
}

// CharacteristicVelocity returns sqrt(R*Tc)/(sqrt(gamma)*exp((gamma+1)/(2*(gamma-1))*ln(2/(gamma+1)))), in m/s.
// R is in J/(kg K), Tc in K. InvalidInputError checks gamma>1, r_specific>0, t_c>0 in order; all must be finite.
func CharacteristicVelocity[T Float](gamma, rSpecific, tc T) (T, error) {
	if err := cmp.Or(gammaLower("gamma", gamma, true), checkPositive("r_specific", rSpecific), checkPositive("t_c", tc)); err != nil {
		return 0, err
	}
	gm, gp := gamma-1, gamma+1
	l := -ln1p(gm / 2)
	return sqrt(rSpecific*tc) / (sqrt(gamma) * exp(gp/(2*gm)*l)), nil
}

// ThrustCoefficient returns sqrt(2*gamma²/(gamma-1)*(2/(gamma+1))^((gamma+1)/(gamma-1))*(1-pePc^((gamma-1)/gamma)))+(pePc-ambientPc)*areaRatio, dimensionless.
// InvalidInputError checks finite gamma>1, 0<pe_pc<=1, pa_pc>=0, area_ratio>=1 in order.
func ThrustCoefficient[T Float](gamma, pePc, ambientPc, areaRatio T) (T, error) {
	if err := cmp.Or(gammaLower("gamma", gamma, true), gammaPressure(pePc), inputUnless(isFinite(ambientPc) && ambientPc >= 0, "pa_pc", "must be finite and at least 0"), gammaLower("area_ratio", areaRatio, false)); err != nil {
		return 0, err
	}
	gm, gp := gamma-1, gamma+1
	l := -ln1p(gm / 2)
	return sqrt(2*gamma*gamma/gm*exp(gp/gm*l)*-expM1(gm/gamma*ln(pePc))) + T((pePc-ambientPc)*areaRatio), nil
}

// ExhaustVelocity returns sqrt(2*gamma/(gamma-1)*R*Tc*(1-pePc^((gamma-1)/gamma))), in m/s, with R in J/(kg K) and Tc in K.
// InvalidInputError checks finite gamma>1, r_specific>0, t_c>0, 0<pe_pc<=1 in order.
func ExhaustVelocity[T Float](gamma, rSpecific, tc, pePc T) (T, error) {
	if err := cmp.Or(gammaLower("gamma", gamma, true), checkPositive("r_specific", rSpecific), checkPositive("t_c", tc), gammaPressure(pePc)); err != nil {
		return 0, err
	}
	gm := gamma - 1
	return sqrt(2 * gamma / gm * rSpecific * tc * -expM1(gm/gamma*ln(pePc))), nil
}

// AreaRatioFromMach returns exp((gamma+1)/(2*(gamma-1))*(ln1p((gamma-1)*mach²/2)-ln1p((gamma-1)/2)))/mach, dimensionless.
// InvalidInputError checks finite gamma>1 then mach>0.
func AreaRatioFromMach[T Float](gamma, mach T) (T, error) {
	if err := cmp.Or(gammaLower("gamma", gamma, true), checkPositive("mach", mach)); err != nil {
		return 0, err
	}
	gm, gp := gamma-1, gamma+1
	l := -ln1p(gm / 2)
	return exp(gp/(2*gm)*(ln1p(gm/2*mach*mach)+l)) / mach, nil
}

// PressureRatioFromMach returns exp(-gamma/(gamma-1)*ln1p((gamma-1)*mach²/2)), dimensionless static/chamber pressure.
// InvalidInputError checks finite gamma>1 then mach>0.
func PressureRatioFromMach[T Float](gamma, mach T) (T, error) {
	if err := cmp.Or(gammaLower("gamma", gamma, true), checkPositive("mach", mach)); err != nil {
		return 0, err
	}
	gm := gamma - 1
	return exp(-gamma / gm * ln1p(gm/2*mach*mach)), nil
}

// MachFromAreaRatio inverts ln(A/A*) on the selected Mach branch; area ratio 1 gives Mach 1. Inputs and output are dimensionless.
// InvalidInputError checks finite gamma>1 then area_ratio>=1; NoSolutionError means no bracket, and root-search errors propagate.
func MachFromAreaRatio[T Float](gamma, areaRatio T, supersonic bool) (T, error) {
	if err := cmp.Or(gammaLower("gamma", gamma, true), gammaLower("area_ratio", areaRatio, false)); err != nil {
		return 0, err
	}
	if areaRatio == 1 {
		return 1, nil
	}
	target := ln(areaRatio)
	f := func(mach T) (T, error) { a, err := AreaRatioFromMach(gamma, mach); return ln(a) - target, err }
	end, factor, limit := T(0.5), T(0.5), 200
	if supersonic {
		end, factor, limit = 2, 2, 64
	}
	for step := 0; step <= limit; step++ {
		value, err := f(end)
		if err != nil {
			return 0, err
		}
		if value > 0 {
			if supersonic {
				return root(f, T(1), end)
			}
			return root(f, end, T(1))
		}
		if step < limit {
			end *= factor
		}
	}
	return 0, &NoSolutionError{"no Mach number bracket in the search range"}
}

// NormalShock returns dimensionless [M2,p2/p1,rho2/rho1,T2/T1,p02/p01] from mass, momentum and energy jump relations.
// With d=(mach-1)*(mach+1), dp=2*gamma/(gamma+1)*d, dr=2*d/(gamma+1+(gamma-1)*d), M2=sqrt((1+(gamma-1)/(gamma+1)*d)/(1+dp)).
// Pressure and density ratios are 1+dp and 1+dr; temperature is their quotient, and stagnation pressure is exp((gamma*ln1p(dr)-ln1p(dp))/(gamma-1)).
// InvalidInputError checks finite gamma>1 then mach>=1.
func NormalShock[T Float](gamma, mach T) ([5]T, error) {
	if err := cmp.Or(gammaLower("gamma", gamma, true), gammaLower("mach", mach, false)); err != nil {
		return [5]T{}, err
	}
	gm, gp := gamma-1, gamma+1
	m2m1 := T(mach-1) * (mach + 1)
	dp := 2 * (gamma / gp) * m2m1
	dr := 2 * m2m1 / (gp + T(gm*m2m1))
	pressure, density := 1+dp, 1+dr
	downstream := sqrt((1 + T(gm/gp*m2m1)) / pressure)
	stagnation := exp((T(gamma*ln1p(dr)) - ln1p(dp)) / gm)
	return [5]T{downstream, pressure, density, pressure / density, stagnation}, nil
}

// MachFromShockPressureRatio returns sqrt(1+(p2p1-1)*((gamma+1)/gamma/2)), dimensionless upstream Mach.
// InvalidInputError checks finite gamma>1 then p2_p1>=1.
func MachFromShockPressureRatio[T Float](gamma, p2p1 T) (T, error) {
	if err := cmp.Or(gammaLower("gamma", gamma, true), gammaLower("p2_p1", p2p1, false)); err != nil {
		return 0, err
	}
	return sqrt(1 + T((p2p1-1)*((gamma+1)/gamma/2))), nil
}
