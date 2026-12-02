package combustion

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func mixtureReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		name, key    string
		f            func([]Thermo[T], []T, T, T) (T, error)
		rows, errors int
	}{
		{"mixture_cp_r", "t", func(s []Thermo[T], n []T, v, _ T) (T, error) { return MixtureCpR(s, n, v) }, 17, 5},
		{"mixture_h_r", "t", func(s []Thermo[T], n []T, v, _ T) (T, error) { return MixtureHR(s, n, v) }, 17, 5},
		{"mixture_s_r", "t", MixtureSR[T], 42, 6},
		{"temperature_from_enthalpy", "h_r", func(s []Thermo[T], n []T, v, _ T) (T, error) { return TemperatureFromEnthalpy(s, n, v) }, 22, 4},
		{"temperature_from_entropy", "s_r", TemperatureFromEntropy[T], 21, 3},
	} {
		r := replay[T](t, tc.name, func(c replayCase) (T, error) {
			sp, _ := replaySpecies[T](strings.Split(c.text("species"), ","), nil)
			p := T(1)
			if tc.name == "mixture_s_r" || tc.name == "temperature_from_entropy" {
				p = T(replayNum(c.text("p_ratio")))
			}
			return tc.f(sp, replayList[T](c.text("n")), T(replayNum(c.text(tc.key))), p)
		})
		failPart2(t, r.Rows != tc.rows || r.ErrorRows != tc.errors, tc.name, r)
	}
}

func TestMixtureCpRMixtureHRMixtureSRTemperatureFromEnthalpyTemperatureFromEntropyReplay(t *testing.T) {
	mixtureReplay[float64](t)
	mixtureReplay[float32](t)
}

func TestMixtureCpRInvalidInputs(t *testing.T) {
	sp, _ := replaySpecies[float64]([]string{"X2"}, nil)
	for i, n := range [][]float64{nil, {-1}, {0}, {math.Inf(1)}, {1}} {
		_, err := MixtureCpR(sp, n, math.NaN())
		var invalid *InvalidInputError
		failPart2(t, !errors.As(err, &invalid) || invalid.Name != choose(i == 4, "t", "n"), n, err)
	}
}
