package combustion

import "math"

// Uncertain forms of the plain functions in scope: a function with U at the end of its name takes
// one Measured for each input, in the order of the plain function. A function with Propagate at
// the end takes slices of values and standard deviations (and an optional correlation matrix,
// nil for none) and gives the full gradient. The derivatives are written for each formula.

var (
	limGamma     = lim("gamma", 1, true, inf)
	limRSpecific = lim("r_specific", 0, true, inf)
	limTc        = lim("t_c", 0, true, inf)
	limPePc      = lim("pe_pc", 0, true, 1)
	limPaPc      = lim("pa_pc", 0, false, inf)
	limAreaRatio = lim("area_ratio", 1, false, inf)
	limMachPos   = lim("mach", 0, true, inf)
	limMachShock = lim("mach", 1, false, inf)
	limP2P1      = lim("p2_p1", 1, false, inf)
)

func minusL(gm dual) dual { return gm.div(k(2)).ln1p().neg() }

func (a dual) plus1() dual  { return a.add(k(1)) }
func (a dual) minus1() dual { return a.sub(k(1)) }
func (a dual) times2() dual { return a.mul(k(2)) }

// ---- reaction

var arrheniusLimits = []limit{lim("a", 0, true, inf), lim("b", -inf, false, inf), lim("ea_r", -inf, false, inf), lim("t", 0, true, inf)}

func arrheniusD(x []dual) dual {
	a, b, eaR, t := x[0], x[1], x[2], x[3]
	return a.ln().add(b.mul(t.ln())).sub(eaR.div(t)).exp()
}

// ArrheniusRateU is ArrheniusRate with numbers that have an uncertainty (inputs a, b, ea_r, t).
// The value has the bits of the plain result.
func ArrheniusRateU[T Float](a, b, eaR, t Measured[T]) (Uncertain[T], error) {
	v, err := ArrheniusRate(a.Value, b.Value, eaR.Value, t.Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return runU1(v, []Measured[T]{a, b, eaR, t}, arrheniusLimits, arrheniusD)
}

// ArrheniusRatePropagate is ArrheniusRate with slices, an optional correlation matrix and the
// full gradient (order a, b, ea_r, t).
func ArrheniusRatePropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := checkLen(4, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	v, err := ArrheniusRate(x[0], x[1], x[2], x[3])
	if err != nil {
		return Propagated[T]{}, err
	}
	return runP1(v, x, stdDev, corr, arrheniusLimits, arrheniusD)
}

var reverseLimits = []limit{lim("kf", 0, false, inf), lim("ln_kc", -inf, false, inf)}

func reverseD(x []dual) dual { return x[0].mul(x[1].neg().exp()) }

// ReverseRateConstantU is ReverseRateConstant with numbers that have an uncertainty (kf, ln_kc).
func ReverseRateConstantU[T Float](kf, lnKc Measured[T]) (Uncertain[T], error) {
	v, err := ReverseRateConstant(kf.Value, lnKc.Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return runU1(v, []Measured[T]{kf, lnKc}, reverseLimits, reverseD)
}

// ReverseRateConstantPropagate is ReverseRateConstant with slices, an optional correlation
// matrix and the full gradient (order kf, ln_kc).
func ReverseRateConstantPropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := checkLen(2, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	v, err := ReverseRateConstant(x[0], x[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	return runP1(v, x, stdDev, corr, reverseLimits, reverseD)
}

// ---- falloff

var lindemannLimits = []limit{lim("k0", 0, true, inf), lim("kinf", 0, true, inf), lim("m", 0, false, inf)}

func lindemannD(x []dual) dual {
	k0, kinf, m := x[0], x[1], x[2]
	if m.v <= 0 {
		// The plain call gives 0 at m = 0; only m has a slope there (the value k0).
		return dual{0, []float64{0, 0, k0.v}}
	}
	lnPr := k0.ln().add(m.ln()).sub(kinf.ln())
	return kinf.div(k(1).add(lnPr.neg().exp()))
}

// FalloffRateLindemannU is FalloffRateLindemann with numbers that have an uncertainty (k0, kinf, m).
// At m = 0 the value is 0 and only m has a slope; m within 2 standard deviations of 0 gives a
// near_limit warning.
func FalloffRateLindemannU[T Float](k0, kinf, m Measured[T]) (Uncertain[T], error) {
	v, err := FalloffRateLindemann(k0.Value, kinf.Value, m.Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return runU1(v, []Measured[T]{k0, kinf, m}, lindemannLimits, lindemannD)
}

// FalloffRateLindemannPropagate is FalloffRateLindemann with slices, an optional correlation
// matrix and the full gradient (order k0, kinf, m).
func FalloffRateLindemannPropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := checkLen(3, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	v, err := FalloffRateLindemann(x[0], x[1], x[2])
	if err != nil {
		return Propagated[T]{}, err
	}
	return runP1(v, x, stdDev, corr, lindemannLimits, lindemannD)
}

// ---- flame

var cjLimits = []limit{lim("gamma", 1, true, inf), lim("q_rt", 0, false, inf)}

func cjD(x []dual) []dual {
	gamma, qRt := x[0], x[1]
	h := gamma.mul(gamma).minus1().mul(qRt).div(gamma.times2())
	mach := h.plus1().sqrt().add(h.sqrt())
	m2 := mach.mul(mach)
	d := gamma.mul(m2).plus1()
	p := d.div(gamma.plus1())
	rho := gamma.plus1().mul(m2).div(d)
	t := p.mul(d).div(gamma.plus1().mul(m2))
	return []dual{mach, p, rho, t}
}

// CjDetonationResultU holds the outputs of CjDetonationU. Each output is available or has an Err.
type CjDetonationResultU[T Float] struct {
	Mach, PressureRatio, DensityRatio, TemperatureRatio Uncertain[T]
}

// CjDetonationU is CjDetonation with numbers that have an uncertainty (gamma, q_rt). At q_rt = 0
// an output with an infinite slope for an input with a standard deviation above 0 is
// unavailable (NaN and an Err).
func CjDetonationU[T Float](gamma, qRt Measured[T]) (CjDetonationResultU[T], error) {
	v, err := CjDetonation(gamma.Value, qRt.Value)
	if err != nil {
		return CjDetonationResultU[T]{}, err
	}
	o, err := runU(v[:], []Measured[T]{gamma, qRt}, cjLimits, cjD)
	if err != nil {
		return CjDetonationResultU[T]{}, err
	}
	return CjDetonationResultU[T]{o[0], o[1], o[2], o[3]}, nil
}

// CjDetonationPropagate is CjDetonation with slices, an optional correlation matrix and the full
// gradient of each output [mach, p2/p1, rho2/rho1, T2/T1] (order gamma, q_rt). An output with a
// gradient that is not finite is unavailable, also when the inputs are exact.
func CjDetonationPropagate[T Float](x, stdDev []T, corr [][]T) ([4]Propagated[T], error) {
	if err := checkLen(2, x, stdDev); err != nil {
		return [4]Propagated[T]{}, err
	}
	v, err := CjDetonation(x[0], x[1])
	if err != nil {
		return [4]Propagated[T]{}, err
	}
	o, err := runP(v[:], x, stdDev, corr, cjLimits, cjD)
	if err != nil {
		return [4]Propagated[T]{}, err
	}
	return [4]Propagated[T]{o[0], o[1], o[2], o[3]}, nil
}

// ---- rocket_gamma

func cstarD(x []dual) dual {
	gamma, r, t := x[0], x[1], x[2]
	gm, gp := gamma.minus1(), gamma.plus1()
	l := minusL(gm)
	return r.mul(t).sqrt().div(gamma.sqrt().mul(gp.div(gm.times2()).mul(l).exp()))
}

var cstarLimits = []limit{limGamma, limRSpecific, limTc}

// CharacteristicVelocityU is CharacteristicVelocity with numbers that have an uncertainty.
func CharacteristicVelocityU[T Float](gamma, rSpecific, tc Measured[T]) (Uncertain[T], error) {
	v, err := CharacteristicVelocity(gamma.Value, rSpecific.Value, tc.Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return runU1(v, []Measured[T]{gamma, rSpecific, tc}, cstarLimits, cstarD)
}

// CharacteristicVelocityPropagate is CharacteristicVelocity with slices (gamma, r_specific, t_c).
func CharacteristicVelocityPropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := checkLen(3, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	v, err := CharacteristicVelocity(x[0], x[1], x[2])
	if err != nil {
		return Propagated[T]{}, err
	}
	return runP1(v, x, stdDev, corr, cstarLimits, cstarD)
}

func thrustD(x []dual) dual {
	gamma, pe, pa, ar := x[0], x[1], x[2], x[3]
	gm, gp := gamma.minus1(), gamma.plus1()
	l := minusL(gm)
	root := gamma.mul(gamma).times2().div(gm).mul(gp.div(gm).mul(l).exp()).mul(gm.div(gamma).mul(pe.ln()).expm1().neg()).sqrt()
	return root.add(pe.sub(pa).mul(ar))
}

var thrustLimits = []limit{limGamma, limPePc, limPaPc, limAreaRatio}

// ThrustCoefficientU is ThrustCoefficient with numbers that have an uncertainty
// (gamma, pe_pc, pa_pc, area_ratio). At pe_pc = 1 the slope is infinite: with a standard
// deviation above 0 for pe_pc the output is unavailable, which is an error here.
func ThrustCoefficientU[T Float](gamma, pePc, ambientPc, areaRatio Measured[T]) (Uncertain[T], error) {
	v, err := ThrustCoefficient(gamma.Value, pePc.Value, ambientPc.Value, areaRatio.Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return runU1(v, []Measured[T]{gamma, pePc, ambientPc, areaRatio}, thrustLimits, thrustD)
}

// ThrustCoefficientPropagate is ThrustCoefficient with slices (gamma, pe_pc, pa_pc, area_ratio).
func ThrustCoefficientPropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := checkLen(4, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	v, err := ThrustCoefficient(x[0], x[1], x[2], x[3])
	if err != nil {
		return Propagated[T]{}, err
	}
	return runP1(v, x, stdDev, corr, thrustLimits, thrustD)
}

func exhaustD(x []dual) dual {
	gamma, r, t, pe := x[0], x[1], x[2], x[3]
	gm := gamma.minus1()
	return gamma.times2().div(gm).mul(r).mul(t).mul(gm.div(gamma).mul(pe.ln()).expm1().neg()).sqrt()
}

var exhaustLimits = []limit{limGamma, limRSpecific, limTc, limPePc}

// ExhaustVelocityU is ExhaustVelocity with numbers that have an uncertainty (gamma, r_specific, t_c, pe_pc).
func ExhaustVelocityU[T Float](gamma, rSpecific, tc, pePc Measured[T]) (Uncertain[T], error) {
	v, err := ExhaustVelocity(gamma.Value, rSpecific.Value, tc.Value, pePc.Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return runU1(v, []Measured[T]{gamma, rSpecific, tc, pePc}, exhaustLimits, exhaustD)
}

// ExhaustVelocityPropagate is ExhaustVelocity with slices (gamma, r_specific, t_c, pe_pc).
func ExhaustVelocityPropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := checkLen(4, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	v, err := ExhaustVelocity(x[0], x[1], x[2], x[3])
	if err != nil {
		return Propagated[T]{}, err
	}
	return runP1(v, x, stdDev, corr, exhaustLimits, exhaustD)
}

func areaD(gamma, mach dual) dual {
	gm, gp := gamma.minus1(), gamma.plus1()
	l := minusL(gm)
	return gp.div(gm.times2()).mul(gm.div(k(2)).mul(mach).mul(mach).ln1p().add(l)).exp().div(mach)
}

func areaMachD(x []dual) dual { return areaD(x[0], x[1]) }

var machPosLimits = []limit{limGamma, limMachPos}

// AreaRatioFromMachU is AreaRatioFromMach with numbers that have an uncertainty (gamma, mach).
func AreaRatioFromMachU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	v, err := AreaRatioFromMach(gamma.Value, mach.Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return runU1(v, []Measured[T]{gamma, mach}, machPosLimits, areaMachD)
}

// AreaRatioFromMachPropagate is AreaRatioFromMach with slices (gamma, mach).
func AreaRatioFromMachPropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := checkLen(2, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	v, err := AreaRatioFromMach(x[0], x[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	return runP1(v, x, stdDev, corr, machPosLimits, areaMachD)
}

func pressureMachD(x []dual) dual {
	gamma, mach := x[0], x[1]
	gm := gamma.minus1()
	return gamma.neg().div(gm).mul(gm.div(k(2)).mul(mach).mul(mach).ln1p()).exp()
}

// PressureRatioFromMachU is PressureRatioFromMach with numbers that have an uncertainty (gamma, mach).
func PressureRatioFromMachU[T Float](gamma, mach Measured[T]) (Uncertain[T], error) {
	v, err := PressureRatioFromMach(gamma.Value, mach.Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return runU1(v, []Measured[T]{gamma, mach}, machPosLimits, pressureMachD)
}

// PressureRatioFromMachPropagate is PressureRatioFromMach with slices (gamma, mach).
func PressureRatioFromMachPropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := checkLen(2, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	v, err := PressureRatioFromMach(x[0], x[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	return runP1(v, x, stdDev, corr, machPosLimits, pressureMachD)
}

// machRootD gives the Mach number root with the slopes of the implicit function
// ln(A(gamma, mach)) = ln(area_ratio) at the root mach.
func machRootD(mach float64) func([]dual) dual {
	return func(x []dual) dual {
		gamma, ar := x[0], x[1]
		lnA := areaD(variable(gamma.v, 0, 2), variable(mach, 1, 2)).ln()
		dg, dm := lnA.g[0], lnA.g[1]
		cGamma, cAr := 0.0, inf
		if dm != 0 {
			cGamma, cAr = -dg/dm, 1/(ar.v*dm)
		}
		g := make([]float64, 2)
		for i := range g {
			if gamma.g[i] != 0 {
				g[i] += gamma.g[i] * cGamma
			}
			if ar.g[i] != 0 {
				g[i] += ar.g[i] * cAr
			}
		}
		return dual{mach, g}
	}
}

var machRootLimits = []limit{limGamma, limAreaRatio}

// MachFromAreaRatioU is MachFromAreaRatio with numbers that have an uncertainty (gamma, area_ratio).
// At area_ratio = 1 the slope is infinite: with a standard deviation above 0 the output is
// unavailable, which is an error here.
func MachFromAreaRatioU[T Float](gamma, areaRatio Measured[T], supersonic bool) (Uncertain[T], error) {
	v, err := MachFromAreaRatio(gamma.Value, areaRatio.Value, supersonic)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return runU1(v, []Measured[T]{gamma, areaRatio}, machRootLimits, machRootD(float64(v)))
}

// MachFromAreaRatioPropagate is MachFromAreaRatio with slices (gamma, area_ratio).
func MachFromAreaRatioPropagate[T Float](x, stdDev []T, supersonic bool, corr [][]T) (Propagated[T], error) {
	if err := checkLen(2, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	v, err := MachFromAreaRatio(x[0], x[1], supersonic)
	if err != nil {
		return Propagated[T]{}, err
	}
	return runP1(v, x, stdDev, corr, machRootLimits, machRootD(float64(v)))
}

func normalShockD(x []dual) []dual {
	gamma, mach := x[0], x[1]
	gm, gp := gamma.minus1(), gamma.plus1()
	m2m1 := mach.minus1().mul(mach.plus1())
	dp := gamma.div(gp).times2().mul(m2m1)
	dr := m2m1.times2().div(gp.add(gm.mul(m2m1)))
	pressure, density := dp.plus1(), dr.plus1()
	downstream := gm.div(gp).mul(m2m1).plus1().div(pressure).sqrt()
	stagnation := gamma.mul(dr.ln1p()).sub(dp.ln1p()).div(gm).exp()
	return []dual{downstream, pressure, density, pressure.div(density), stagnation}
}

var normalShockLimits = []limit{limGamma, limMachShock}

// NormalShockResultU holds the outputs of NormalShockU. Each output is available or has an Err.
type NormalShockResultU[T Float] struct {
	MachDownstream, PressureRatio, DensityRatio, TemperatureRatio, StagnationPressureRatio Uncertain[T]
}

// NormalShockU is NormalShock with numbers that have an uncertainty (gamma, mach).
func NormalShockU[T Float](gamma, mach Measured[T]) (NormalShockResultU[T], error) {
	v, err := NormalShock(gamma.Value, mach.Value)
	if err != nil {
		return NormalShockResultU[T]{}, err
	}
	o, err := runU(v[:], []Measured[T]{gamma, mach}, normalShockLimits, normalShockD)
	if err != nil {
		return NormalShockResultU[T]{}, err
	}
	return NormalShockResultU[T]{o[0], o[1], o[2], o[3], o[4]}, nil
}

// NormalShockPropagate is NormalShock with slices and the full gradient of each output
// (order gamma, mach).
func NormalShockPropagate[T Float](x, stdDev []T, corr [][]T) ([5]Propagated[T], error) {
	if err := checkLen(2, x, stdDev); err != nil {
		return [5]Propagated[T]{}, err
	}
	v, err := NormalShock(x[0], x[1])
	if err != nil {
		return [5]Propagated[T]{}, err
	}
	o, err := runP(v[:], x, stdDev, corr, normalShockLimits, normalShockD)
	if err != nil {
		return [5]Propagated[T]{}, err
	}
	return [5]Propagated[T]{o[0], o[1], o[2], o[3], o[4]}, nil
}

func shockRatioD(x []dual) dual {
	gamma, p := x[0], x[1]
	return p.minus1().mul(gamma.plus1().div(gamma).div(k(2))).plus1().sqrt()
}

var shockRatioLimits = []limit{limGamma, limP2P1}

// MachFromShockPressureRatioU is MachFromShockPressureRatio with numbers that have an uncertainty (gamma, p2_p1).
func MachFromShockPressureRatioU[T Float](gamma, p2p1 Measured[T]) (Uncertain[T], error) {
	v, err := MachFromShockPressureRatio(gamma.Value, p2p1.Value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return runU1(v, []Measured[T]{gamma, p2p1}, shockRatioLimits, shockRatioD)
}

// MachFromShockPressureRatioPropagate is MachFromShockPressureRatio with slices (gamma, p2_p1).
func MachFromShockPressureRatioPropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := checkLen(2, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	v, err := MachFromShockPressureRatio(x[0], x[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	return runP1(v, x, stdDev, corr, shockRatioLimits, shockRatioD)
}

// ---- falloff, Troe and SRI

var troeLimits = []limit{
	lim("k0", 0, true, inf), lim("kinf", 0, true, inf), lim("m", 0, false, inf), lim("t", 0, true, inf),
	lim("a", -inf, false, inf), lim("t3", 0, true, inf), lim("t1", 0, true, inf), lim("t2", -inf, false, inf),
}

func troeD(hasT2 bool) func(x []dual) dual {
	return func(x []dual) dual {
		k0, kinf, m, t, a, t3, t1, t2 := x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]
		fc := k(1).sub(a).mul(t.neg().div(t3).exp()).add(a.mul(t.neg().div(t1).exp()))
		if hasT2 {
			fc = fc.add(t2.neg().div(t).exp())
		}
		if m.v <= 0 {
			// The plain call gives 0 at m = 0; only m has a slope: k0 times the limit of the factor at Pr -> 0.
			f0 := math.Exp(math.Log(fc.v) / (1 + 1/(0.14*0.14)))
			return dual{0, []float64{0, 0, k0.v * f0, 0, 0, 0, 0, 0}}
		}
		lnPr := k0.ln().add(m.ln()).sub(kinf.ln())
		kl := kinf.div(k(1).add(lnPr.neg().exp()))
		lgPr := lnPr.div(k(math.Ln10))
		lgFc := fc.ln().div(k(math.Ln10))
		xc := lgPr.sub(k(0.4)).sub(k(0.67).mul(lgFc))
		n := k(0.75).sub(k(1.27).mul(lgFc))
		f1 := xc.div(n.sub(k(0.14).mul(xc)))
		return kl.mul(fc.ln().div(k(1).add(f1.mul(f1))).exp())
	}
}

// FalloffRateTroeU is FalloffRateTroe with numbers that have an uncertainty. p is [a, t3, t1];
// t2 is nil when that parameter is absent. At m = 0 the value is 0 and only m has a slope.
func FalloffRateTroeU[T Float](k0, kinf, m, t Measured[T], p [3]Measured[T], t2 *Measured[T]) (Uncertain[T], error) {
	var t2v *T
	t2m := Exact(T(0))
	if t2 != nil {
		t2v, t2m = &t2.Value, *t2
	}
	v, err := FalloffRateTroe(k0.Value, kinf.Value, m.Value, t.Value, [3]T{p[0].Value, p[1].Value, p[2].Value}, t2v)
	if err != nil {
		return Uncertain[T]{}, err
	}
	return runU1(v, []Measured[T]{k0, kinf, m, t, p[0], p[1], p[2], t2m}, troeLimits, troeD(t2 != nil))
}

// FalloffRateTroePropagate is FalloffRateTroe with slices, an optional correlation matrix and the
// full gradient (order k0, kinf, m, t, a, t3, t1, t2). With hasT2 false, t2 has no effect.
func FalloffRateTroePropagate[T Float](x, stdDev []T, hasT2 bool, corr [][]T) (Propagated[T], error) {
	if err := checkLen(8, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	var t2v *T
	if hasT2 {
		t2v = &x[7]
	}
	v, err := FalloffRateTroe(x[0], x[1], x[2], x[3], [3]T{x[4], x[5], x[6]}, t2v)
	if err != nil {
		return Propagated[T]{}, err
	}
	return runP1(v, x, stdDev, corr, troeLimits, troeD(hasT2))
}

var sriLimits = []limit{
	lim("k0", 0, true, inf), lim("kinf", 0, true, inf), lim("m", 0, false, inf), lim("t", 0, true, inf),
	lim("a", -inf, false, inf), lim("b", -inf, false, inf), lim("c", 0, true, inf), lim("d", 0, true, inf),
	lim("e", -inf, false, inf),
}

func sriD(x []dual) dual {
	k0, kinf, m, t, a, b, c, d, e := x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8]
	if m.v <= 0 {
		g := make([]float64, 9)
		g[2] = k0.v * d.v * math.Exp(e.v*math.Log(t.v))
		return dual{0, g}
	}
	lnPr := k0.ln().add(m.ln()).sub(kinf.ln())
	kl := kinf.div(k(1).add(lnPr.neg().exp()))
	lgPr := lnPr.div(k(math.Ln10))
	xs := k(1).div(k(1).add(lgPr.mul(lgPr)))
	base := a.mul(b.neg().div(t).exp()).add(t.neg().div(c).exp())
	lnF := d.ln().add(xs.mul(base.ln())).add(e.mul(t.ln()))
	return kl.mul(lnF.exp())
}

// FalloffRateSriU is FalloffRateSri with numbers that have an uncertainty. p is [a, b, c, d, e].
// At m = 0 the value is 0 and only m has a slope.
func FalloffRateSriU[T Float](k0, kinf, m, t Measured[T], p [5]Measured[T]) (Uncertain[T], error) {
	v, err := FalloffRateSri(k0.Value, kinf.Value, m.Value, t.Value,
		[5]T{p[0].Value, p[1].Value, p[2].Value, p[3].Value, p[4].Value})
	if err != nil {
		return Uncertain[T]{}, err
	}
	return runU1(v, []Measured[T]{k0, kinf, m, t, p[0], p[1], p[2], p[3], p[4]}, sriLimits, sriD)
}

// FalloffRateSriPropagate is FalloffRateSri with slices, an optional correlation matrix and the
// full gradient (order k0, kinf, m, t, a, b, c, d, e).
func FalloffRateSriPropagate[T Float](x, stdDev []T, corr [][]T) (Propagated[T], error) {
	if err := checkLen(9, x, stdDev); err != nil {
		return Propagated[T]{}, err
	}
	v, err := FalloffRateSri(x[0], x[1], x[2], x[3], [5]T{x[4], x[5], x[6], x[7], x[8]})
	if err != nil {
		return Propagated[T]{}, err
	}
	return runP1(v, x, stdDev, corr, sriLimits, sriD)
}
