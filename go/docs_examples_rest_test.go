package combustion_test

import (
	"fmt"

	"ricemath.com/combustion"
)

func ExampleReflectedShock_page() {
	r, err := combustion.ReflectedShock(1.4, 2)
	fmt.Printf("%.6g %.6g %.6g %.6g %v\n", r[0], r[1], r[2], r[3], err)
	// Output:
	// 1.73205 3.33333 2.25 1.48148 <nil>
}

func ExampleRocketFiniteArea_page() {
	c := [7]float64{3.5, 0, 0, 0, 0, 0, 0}
	a, err := combustion.NewNasa7(100.0, 1000.0, 6000.0, c, c)
	if err != nil {
		panic(err)
	}
	sys, err := combustion.NewSystem([]combustion.Thermo[float64]{a}, []float64{1}, []float64{1})
	if err != nil {
		panic(err)
	}
	in := combustion.FiniteAreaInput[float64]{HR: 10500, PinjRatio: 10, PinjPe: 10, AcAt: 2}
	ni, nc, ne := []float64{0}, []float64{0}, []float64{0}
	work := make([]float64, combustion.EquilibriumWorkLen(1, 1))
	r, err := combustion.RocketFiniteArea(sys, []float64{0.028}, in, ni, nc, ne, work)
	fmt.Printf("%.6g %.6g %.6g %.6g %v\n", r.Combustor.T, r.Combustor.Velocity, r.PInfRatio, r.Rocket.VelocityExit, err)
	// Output:
	// 2944.89 338.471 9.43451 1718.09 <nil>
}
