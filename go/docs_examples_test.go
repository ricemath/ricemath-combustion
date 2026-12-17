package combustion_test

import (
	"errors"
	"fmt"

	combustion "ricemath.com/combustion"
)

func ExampleNewNasa7_page() {
	sp, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	lo, hi := sp.TRange()
	cp, err := sp.CpR(500)
	if err != nil {
		panic(err)
	}
	fmt.Println(err, lo, hi, cp)
	// Output:
	// <nil> 200 3000 3.5
}

func ExampleNewNasa9_page() {
	sp, err := combustion.NewNasa9([]float64{200, 3000}, [][9]float64{{0, 0, 3.5, 0, 0, 0, 0, -1000, 5}})
	if err != nil {
		panic(err)
	}
	lo, hi := sp.TRange()
	cp, err := sp.CpR(500)
	if err != nil {
		panic(err)
	}
	fmt.Println(err, lo, hi, cp)
	// Output:
	// <nil> 200 3000 3.5
}

func ExampleNewSystem_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	sys, err := combustion.NewSystem(thermo, []float64{1, 2}, []float64{3})
	fmt.Println(err, sys.Elements(), sys.Species())
	// Output:
	// <nil> 1 2
}

func ExampleDefaultOptions_page() {
	opt := combustion.DefaultOptions[float64]()
	fmt.Printf("%.6g %d\n", opt.Tol, opt.MaxIter)
	// Output:
	// 1.49012e-08 200
}

func ExampleMixtureCpR_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.MixtureCpR(thermo, []float64{1, 2}, 500)
	fmt.Println(v, err)
	// Output:
	// 12.5 <nil>
}

func ExampleMixtureHR_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.MixtureHR(thermo, []float64{1, 2}, 500)
	fmt.Println(v, err)
	// Output:
	// -750 <nil>
}

func ExampleMixtureSR_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.MixtureSR(thermo, []float64{1, 2}, 500, 1)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 96.5921 <nil>
}

func ExampleMixtureUR_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.MixtureUR(thermo, []float64{1, 2}, 500)
	fmt.Println(v, err)
	// Output:
	// -2250 <nil>
}

func ExampleTemperatureFromEnthalpy_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.TemperatureFromEnthalpy(thermo, []float64{1, 2}, 6000)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 1040 <nil>
}

func ExampleTemperatureFromEntropy_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.TemperatureFromEntropy(thermo, []float64{1, 2}, 100, 1)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 656.706 <nil>
}

func ExampleElementTotals_page() {
	totals := make([]float64, 1)
	err := combustion.ElementTotals([]float64{1, 2}, []float64{1, 1}, totals)
	fmt.Println(totals, err)
	// Output:
	// [3] <nil>
}

func ExampleStoichiometricRatio_page() {
	v, err := combustion.StoichiometricRatio([]float64{4, -2}, []float64{1, 0}, []float64{0, 1})
	fmt.Println(v, err)
	// Output:
	// 2 <nil>
}

func ExampleEquivalenceRatio_page() {
	v, err := combustion.EquivalenceRatio([]float64{4, -2}, []float64{1, 0}, []float64{0, 1}, 4)
	fmt.Println(v, err)
	// Output:
	// 0.5 <nil>
}

func ExampleReactionHR_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.ReactionHR(thermo, []float64{-1, 1}, 500)
	fmt.Println(v, err)
	// Output:
	// -1500 <nil>
}

func ExampleReactionSR_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.ReactionSR(thermo, []float64{-1, 1}, 500)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 7.21461 <nil>
}

func ExampleReactionCpR_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.ReactionCpR(thermo, []float64{-1, 1}, 500)
	fmt.Println(v, err)
	// Output:
	// 1 <nil>
}

func ExampleReactionLnKp_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.ReactionLnKp(thermo, []float64{-1, 1}, 500)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 10.2146 <nil>
}

func ExampleReactionLnKc_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.ReactionLnKc(thermo, []float64{-1, 1}, 500, 1)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 10.2146 <nil>
}

func ExampleArrheniusRate_page() {
	v, err := combustion.ArrheniusRate(1000.0, 0, 500, 1000)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 606.531 <nil>
}

func ExampleReverseRateConstant_page() {
	v, err := combustion.ReverseRateConstant(100.0, 2)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 13.5335 <nil>
}

func ExampleRateOfProgress_page() {
	v, err := combustion.RateOfProgress(2.0, 0.5, []float64{1, 3}, []float64{-1, 1})
	fmt.Println(v, err)
	// Output:
	// 0.5 <nil>
}

func ExampleFalloffRateLindemann_page() {
	v, err := combustion.FalloffRateLindemann(2.0, 4.0, 2.0)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 2 <nil>
}

func ExampleFalloffRateTroe_page() {
	t2 := 5000.0
	v, err := combustion.FalloffRateTroe(2.0, 8.0, 1.0, 1000.0, [3]float64{0.6, 100, 2000}, &t2)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 0.728141 <nil>
}

func ExampleFalloffRateSri_page() {
	v, err := combustion.FalloffRateSri(2.0, 8.0, 1.0, 1000.0, [5]float64{0.54, 201, 1024, 1, 0})
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 1.381 <nil>
}

func ExampleFrozenGamma_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.FrozenGamma(thermo, []float64{1, 2}, 500)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 1.31579 <nil>
}

func ExampleFrozenSoundSpeed_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.FrozenSoundSpeed(thermo, []float64{1, 2}, []float64{0.002, 0.004}, 500)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 1281.02 <nil>
}

func ExampleFlameTemperatureHp_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.FlameTemperatureHp(thermo, []float64{1, 0}, 300, []float64{0, 1})
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 677.778 <nil>
}

func ExampleFlameTemperatureUv_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.FlameTemperatureUv(thermo, []float64{1, 0}, 300, []float64{0, 1})
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 785.714 <nil>
}

func ExampleExplosionPressureRatio_page() {
	v, err := combustion.ExplosionPressureRatio([]float64{1, 0}, 300.0, []float64{0, 1}, 900)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 3 <nil>
}

func ExampleFlameTemperatureHpLoss_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.FlameTemperatureHpLoss(thermo, []float64{1, 0}, 300, []float64{0, 1}, 100)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 655.556 <nil>
}

func ExamplePreheatTemperatureHp_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	v, err := combustion.PreheatTemperatureHp(thermo, []float64{1, 0}, []float64{0, 1}, 700)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 328.571 <nil>
}

func ExampleCjDetonation_page() {
	d, err := combustion.CjDetonation(1.4, 10)
	fmt.Printf("%.6g %.6g %.6g %.6g %v\n", d[0], d[1], d[2], d[3], err)
	// Output:
	// 3.95606 9.54606 1.63946 5.82268 <nil>
}

func ExampleEquilibriumWorkLen_page() {
	fmt.Println(combustion.EquilibriumWorkLen(1, 2))
	// Output:
	// 10
}

func ExampleEquilibriumTp_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	sys, err := combustion.NewSystem(thermo, []float64{1, 2}, []float64{3})
	if err != nil {
		panic(err)
	}
	n := []float64{1, 1}
	work := make([]float64, combustion.EquilibriumWorkLen(1, 2))
	opt := combustion.DefaultOptions[float64]()
	eq, err := combustion.EquilibriumTp(sys, 2000, 1, opt, n, work)
	fmt.Printf("%.6g %.6g %v\n", eq.T, eq.NTotal, err)
	// Output:
	// 2000 3 <nil>
}

func ExampleEquilibriumHp_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	sys, err := combustion.NewSystem(thermo, []float64{1, 2}, []float64{3})
	if err != nil {
		panic(err)
	}
	n := []float64{1, 1}
	work := make([]float64, combustion.EquilibriumWorkLen(1, 2))
	opt := combustion.DefaultOptions[float64]()
	eq, err := combustion.EquilibriumHp(sys, 6000, 1, opt, n, work)
	fmt.Printf("%.6g %.6g %v\n", eq.T, eq.NTotal, err)
	// Output:
	// 857.143 3 <nil>
}

func ExampleEquilibriumSp_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	sys, err := combustion.NewSystem(thermo, []float64{1, 2}, []float64{3})
	if err != nil {
		panic(err)
	}
	n := []float64{1, 1}
	work := make([]float64, combustion.EquilibriumWorkLen(1, 2))
	opt := combustion.DefaultOptions[float64]()
	eq, err := combustion.EquilibriumSp(sys, 90, 1, opt, n, work)
	fmt.Printf("%.6g %.6g %v\n", eq.T, eq.NTotal, err)
	// Output:
	// 1265.04 3 <nil>
}

func ExampleSolveDense_page() {
	a := []float64{2, 1, 1, 3}
	rhs := []float64{5, 10}
	err := combustion.SolveDense(2, a, rhs)
	fmt.Printf("%.6g %.6g %v\n", rhs[0], rhs[1], err)
	// Output:
	// 1 3 <nil>
}

func ExampleCharacteristicVelocity_page() {
	v, err := combustion.CharacteristicVelocity(1.4, 300.0, 3000)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 1385.48 <nil>
}

func ExampleThrustCoefficient_page() {
	v, err := combustion.ThrustCoefficient(1.4, 0.02, 0.01, 8)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 1.56617 <nil>
}

func ExampleExhaustVelocity_page() {
	v, err := combustion.ExhaustVelocity(1.4, 300.0, 3000, 0.02)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 2059.06 <nil>
}

func ExampleAreaRatioFromMach_page() {
	v, err := combustion.AreaRatioFromMach(1.4, 2)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 1.6875 <nil>
}

func ExamplePressureRatioFromMach_page() {
	v, err := combustion.PressureRatioFromMach(1.4, 2)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 0.127805 <nil>
}

func ExampleMachFromAreaRatio_page() {
	v, err := combustion.MachFromAreaRatio(1.4, 1.6875, true)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 2 <nil>
}

func ExampleNormalShock_page() {
	s, err := combustion.NormalShock(1.4, 2)
	fmt.Printf("%.6g %.6g %.6g %.6g %.6g %v\n", s[0], s[1], s[2], s[3], s[4], err)
	// Output:
	// 0.57735 4.5 2.66667 1.6875 0.720874 <nil>
}

func ExampleMachFromShockPressureRatio_page() {
	v, err := combustion.MachFromShockPressureRatio(1.4, 4.5)
	fmt.Printf("%.6g %v\n", v, err)
	// Output:
	// 2 <nil>
}

func ExampleRocketFrozen_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	r, err := combustion.RocketFrozen(thermo, []float64{1, 2}, []float64{0.002, 0.004}, 2500, 50)
	fmt.Printf("%.6g %.6g %.6g %v\n", r.TExit, r.VelocityExit, r.AreaRatio, err)
	// Output:
	// 977.659 5625.27 5.8165 <nil>
}

func ExampleRocketShifting_page() {
	a, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{3.5, 0, 0, 0, 0, -1000, 5}, [7]float64{3.5, 0, 0, 0, 0, -1000, 5})
	if err != nil {
		panic(err)
	}
	b, err := combustion.NewNasa7(200.0, 1000.0, 3000.0, [7]float64{4.5, 0, 0, 0, 0, -3000, 6}, [7]float64{4.5, 0, 0, 0, 0, -3000, 6})
	if err != nil {
		panic(err)
	}
	thermo := []combustion.Thermo[float64]{a, b}
	sys, err := combustion.NewSystem(thermo, []float64{1, 2}, []float64{3})
	if err != nil {
		panic(err)
	}
	n := []float64{1, 1}
	work := make([]float64, combustion.EquilibriumWorkLen(1, 2))
	opt := combustion.DefaultOptions[float64]()
	hR, err := combustion.MixtureHR(thermo, []float64{1, 1}, 2500)
	if err != nil {
		panic(err)
	}
	r, err := combustion.RocketShifting(sys, []float64{0.002, 0.004}, hR, 1, 50, opt, n, work)
	fmt.Printf("%.6g %.6g %.6g %v\n", r.TChamber, r.VelocityExit, r.AreaRatio, err)
	// Output:
	// 1809.52 5952.96 5.15848 <nil>
}

func Example_quickResult() {
	a := []float64{2, 1, 1, 3}
	rhs := []float64{5, 10}
	if err := combustion.SolveDense(2, a, rhs); err != nil {
		panic(err)
	}
	fmt.Printf("x = %.6g %.6g\n", rhs[0], rhs[1])
	// Output:
	// x = 1 3
}

func Example_quickError() {
	err := combustion.SolveDense(2, []float64{1, 2, 2, 4}, []float64{1, 2})
	var singular *combustion.SingularError
	fmt.Println(errors.Is(err, combustion.ErrSingular), errors.As(err, &singular))
	fmt.Println(err)
	// Output:
	// true true
	// the linear system is singular
}
