package combustion_test

import (
	"fmt"

	combustion "ricemath.com/combustion"
)

func ExampleNewNasa7_page() {
	sp, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	lo, hi := sp.TRange()
	cp, _ := sp.CpR(500)
	fmt.Println(err, lo, hi, cp)
	// Output:
	// TODO
}

func ExampleNewNasa9_page() {
	sp, err := combustion.NewNasa9([]float64{200, 3000}, [][9]float64{{0, 0, 3.5, 0, 0, 0, 0, -1000, 5}})
	lo, hi := sp.TRange()
	cp, _ := sp.CpR(500)
	fmt.Println(err, lo, hi, cp)
	// Output:
	// TODO
}

func ExampleNewSystem_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	sys, err := combustion.NewSystem(thermo, []float64{1, 2}, []float64{3})
	fmt.Println(err, sys.Elements(), sys.Species())
	// Output:
	// TODO
}

func ExampleDefaultOptions_page() {
	opt := combustion.DefaultOptions[float64]()
	fmt.Printf("%.6g %d\n", opt.Tol, opt.MaxIter)
	// Output:
	// TODO
}

func ExampleMixtureCpR_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.MixtureCpR(thermo, []float64{1, 2}, 500)
	fmt.Println(v, err)
	// Output:
	// TODO
}

func ExampleMixtureHR_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.MixtureHR(thermo, []float64{1, 2}, 500)
	fmt.Println(v, err)
	// Output:
	// TODO
}

func ExampleMixtureSR_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.MixtureSR(thermo, []float64{1, 2}, 500, 1)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleMixtureUR_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.MixtureUR(thermo, []float64{1, 2}, 500)
	fmt.Println(v, err)
	// Output:
	// TODO
}

func ExampleTemperatureFromEnthalpy_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.TemperatureFromEnthalpy(thermo, []float64{1, 2}, 6000)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleTemperatureFromEntropy_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.TemperatureFromEntropy(thermo, []float64{1, 2}, 50, 1)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleElementTotals_page() {
	totals := make([]float64, 1)
	err := combustion.ElementTotals([]float64{1, 2}, []float64{1, 1}, totals)
	fmt.Println(totals, err)
	// Output:
	// TODO
}

func ExampleStoichiometricRatio_page() {
	v, err := combustion.StoichiometricRatio([]float64{4, -2}, []float64{1, 0}, []float64{0, 1})
	fmt.Println(v, err)
	// Output:
	// TODO
}

func ExampleEquivalenceRatio_page() {
	v, err := combustion.EquivalenceRatio([]float64{4, -2}, []float64{1, 0}, []float64{0, 1}, 4)
	fmt.Println(v, err)
	// Output:
	// TODO
}

func ExampleReactionHR_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.ReactionHR(thermo, []float64{-1, 1}, 500)
	fmt.Println(v, err)
	// Output:
	// TODO
}

func ExampleReactionSR_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.ReactionSR(thermo, []float64{-1, 1}, 500)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleReactionCpR_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.ReactionCpR(thermo, []float64{-1, 1}, 500)
	fmt.Println(v, err)
	// Output:
	// TODO
}

func ExampleReactionLnKp_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.ReactionLnKp(thermo, []float64{-1, 1}, 500)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleReactionLnKc_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.ReactionLnKc(thermo, []float64{-1, 1}, 500, 1)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleArrheniusRate_page() {
	v, err := combustion.ArrheniusRate(1000.0, 0, 500, 1000)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleReverseRateConstant_page() {
	v, err := combustion.ReverseRateConstant(100.0, 2)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleRateOfProgress_page() {
	v, err := combustion.RateOfProgress(2.0, 0.5, []float64{1, 3}, []float64{-1, 1})
	fmt.Println(v, err)
	// Output:
	// TODO
}

func ExampleFrozenGamma_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.FrozenGamma(thermo, []float64{1, 2}, 500)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleFrozenSoundSpeed_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.FrozenSoundSpeed(thermo, []float64{1, 2}, []float64{0.002, 0.004}, 500)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleFlameTemperatureHp_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.FlameTemperatureHp(thermo, []float64{1, 0}, 300, []float64{0, 1})
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleFlameTemperatureUv_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.FlameTemperatureUv(thermo, []float64{1, 0}, 300, []float64{0, 1})
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleExplosionPressureRatio_page() {
	v, err := combustion.ExplosionPressureRatio([]float64{1, 0}, 300.0, []float64{0, 1}, 900)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleFlameTemperatureHpLoss_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.FlameTemperatureHpLoss(thermo, []float64{1, 0}, 300, []float64{0, 1}, 100)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExamplePreheatTemperatureHp_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.PreheatTemperatureHp(thermo, []float64{1, 0}, []float64{0, 1}, 700)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleCjDetonation_page() {
	d, err := combustion.CjDetonation(1.4, 10)
	fmt.Printf("%.6g %.6g %.6g %.6g %v\n", d[0], d[1], d[2], d[3], err)
	// Output:
	// TODO
}

func ExampleEquilibriumWorkLen_page() {
	fmt.Println(combustion.EquilibriumWorkLen(1, 2))
	// Output:
	// TODO
}

func ExampleEquilibriumTp_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	sys, _ := combustion.NewSystem(thermo, []float64{1, 2}, []float64{3})
	n := []float64{1, 1}
	work := make([]float64, combustion.EquilibriumWorkLen(1, 2))
	opt := combustion.DefaultOptions[float64]()
	eq, err := combustion.EquilibriumTp(sys, 2000, 1, opt, n, work)
	fmt.Printf("%.6g %.6g %v\n", eq.T, eq.NTotal, err)
	// Output:
	// TODO
}

func ExampleEquilibriumHp_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	sys, _ := combustion.NewSystem(thermo, []float64{1, 2}, []float64{3})
	n := []float64{1, 1}
	work := make([]float64, combustion.EquilibriumWorkLen(1, 2))
	opt := combustion.DefaultOptions[float64]()
	eq, err := combustion.EquilibriumHp(sys, 6000, 1, opt, n, work)
	fmt.Printf("%.6g %.6g %v\n", eq.T, eq.NTotal, err)
	// Output:
	// TODO
}

func ExampleEquilibriumSp_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	sys, _ := combustion.NewSystem(thermo, []float64{1, 2}, []float64{3})
	n := []float64{1, 1}
	work := make([]float64, combustion.EquilibriumWorkLen(1, 2))
	opt := combustion.DefaultOptions[float64]()
	eq, err := combustion.EquilibriumSp(sys, 40, 1, opt, n, work)
	fmt.Printf("%.6g %.6g %v\n", eq.T, eq.NTotal, err)
	// Output:
	// TODO
}

func ExampleSolveDense_page() {
	a := []float64{2, 1, 1, 3}
	rhs := []float64{5, 10}
	err := combustion.SolveDense(2, a, rhs)
	fmt.Printf("%.6g %.6g %v\n", rhs[0], rhs[1], err)
	// Output:
	// TODO
}

func ExampleCharacteristicVelocity_page() {
	v, err := combustion.CharacteristicVelocity(1.4, 300.0, 3000)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleThrustCoefficient_page() {
	v, err := combustion.ThrustCoefficient(1.4, 0.02, 0.01, 8)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleExhaustVelocity_page() {
	v, err := combustion.ExhaustVelocity(1.4, 300.0, 3000, 0.02)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleAreaRatioFromMach_page() {
	v, err := combustion.AreaRatioFromMach(1.4, 2)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExamplePressureRatioFromMach_page() {
	v, err := combustion.PressureRatioFromMach(1.4, 2)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleMachFromAreaRatio_page() {
	v, err := combustion.MachFromAreaRatio(1.4, 1.6875, true)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleNormalShock_page() {
	s, err := combustion.NormalShock(1.4, 2)
	fmt.Printf("%.6g %.6g %.6g %.6g %.6g %v\n", s[0], s[1], s[2], s[3], s[4], err)
	// Output:
	// TODO
}

func ExampleMachFromShockPressureRatio_page() {
	v, err := combustion.MachFromShockPressureRatio(1.4, 4.5)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// TODO
}

func ExampleRocketFrozen_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	r, err := combustion.RocketFrozen(thermo, []float64{1, 2}, []float64{0.002, 0.004}, 2500, 50)
	fmt.Printf("%.6g %.6g %.6g %v\n", r.TExit, r.VelocityExit, r.AreaRatio, err)
	// Output:
	// TODO
}

func ExampleRocketShifting_page() {
	a, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	b, _ := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	thermo := []combustion.Thermo[float64]{a, b}
	sys, _ := combustion.NewSystem(thermo, []float64{1, 2}, []float64{3})
	n := []float64{1, 1}
	work := make([]float64, combustion.EquilibriumWorkLen(1, 2))
	opt := combustion.DefaultOptions[float64]()
	hR, _ := combustion.MixtureHR(thermo, []float64{1, 1}, 2500)
	r, err := combustion.RocketShifting(sys, []float64{0.002, 0.004}, hR, 1, 50, opt, n, work)
	fmt.Printf("%.6g %.6g %.6g %v\n", r.TChamber, r.VelocityExit, r.AreaRatio, err)
	// Output:
	// TODO
}
