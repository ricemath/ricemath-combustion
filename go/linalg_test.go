package combustion

import (
	"errors"
	"math"
	"slices"
	"testing"
)

func TestSolveDenseReplay(t *testing.T) {
	denseReplay[float64](t, 26, 20)
	denseReplay[float32](t, 24, 18)
}

func denseReplay[T Float](t *testing.T, rows, x int) {
	r := replayDense(t, SolveDense[T])
	failPart2(t, r.Rows != rows || r.ErrorRows != 6 || r.XRows != x, r)
}

func TestSolveDenseResidualAndRowOrder(t *testing.T) {
	a0 := []float64{4, 1, .5, 1, 5, 1, .5, 1, 6}
	b0 := []float64{1, 2, 3}
	a := append([]float64(nil), a0...)
	x := append([]float64(nil), b0...)
	failPart2(t, SolveDense(3, a, x) != nil, "solve")
	for i := range 3 {
		r := orderedSum(3, func(j int) float64 { return a0[i*3+j] * x[j] }) - b0[i]
		failPart2(t, math.Abs(r) >= 1e-14, r)
	}
	p := []float64{.5, 1, 6, 4, 1, .5, 1, 5, 1}
	y := []float64{3, 1, 2}
	failPart2(t, SolveDense(3, p, y) != nil, "permutation")
	failPart2(t, !slices.EqualFunc(x, y, func(a, b float64) bool { return abs(a-b) < 1e-15 }), x, y)
}

func TestSolveDensePivotingAndErrors(t *testing.T) {
	a, b := []float64{0, 1, 1, 0}, []float64{2, 3}
	failPart2(t, SolveDense(2, a, b) != nil || b[0] != 3 || b[1] != 2, b)
	failPart2(t, !errors.Is(SolveDense(2, []float32{1, 2, 2, 4}, []float32{1, 1}), ErrSingular), "singular")
	invalidPart2(t, SolveDense(2, []float64{1, 1, 1}, []float64{1, 1}), "a", "must hold n * n finite values, n at least 1")
	invalidPart2(t, SolveDense(1, []float64{1}, []float64{math.NaN()}), "b", "must hold n finite values")
	failPart2(t, SolveDense[float64](0, nil, nil) == nil, "empty")
}
