package combustion

import (
	"errors"
	"math"
	"testing"
)

func TestRootFindsRootsAndReportsNoBracket(t *testing.T) {
	r, err := root(func(x float64) (float64, error) { return x*x - 2, nil }, 0, 2)
	if err != nil || math.Abs(r-math.Sqrt2) > 8*float64(epsilon[float64]()) {
		t.Fatalf("%g %v", r, err)
	}
	s, err := root(func(x float32) (float32, error) { return float32(x*x)*x - 8, nil }, 3, 1)
	if err != nil || abs(s-2) > 1e-6 {
		t.Fatalf("%g %v", s, err)
	}
	for _, edge := range []float64{1, 3} {
		r, err = root(func(x float64) (float64, error) { return x - edge, nil }, 1, 3)
		if err != nil || r != edge {
			t.Fatalf("endpoint %g %v", r, err)
		}
	}
	_, err = root(func(x float64) (float64, error) { return x*x + 1, nil }, -1, 2)
	if !errors.Is(err, ErrNoSolution) {
		t.Fatal(err)
	}
	_, err = root(func(float64) (float64, error) { return 0, ErrSingular }, 0, 1)
	if !errors.Is(err, ErrSingular) {
		t.Fatal(err)
	}
}
