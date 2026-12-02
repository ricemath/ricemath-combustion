package combustion

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func mixtureReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		name         string
		rows, errors int
	}{
		{"mixture_cp_r", 17, 5}, {"mixture_h_r", 17, 5}, {"mixture_s_r", 42, 6},
		{"temperature_from_enthalpy", 22, 4}, {"temperature_from_entropy", 21, 3},
	} {
		r := replay[T](t, tc.name, func(c replayCase) (T, error) {
			sp, _ := replaySpecies[T](strings.Split(c.text("species"), ","), nil)
			n := replayList[T](c.text("n"))
			num := func(k string) T { return T(replayNum(c.text(k))) }
			switch tc.name {
			case "mixture_cp_r":
				return MixtureCpR(sp, n, num("t"))
			case "mixture_h_r":
				return MixtureHR(sp, n, num("t"))
			case "mixture_s_r":
				return MixtureSR(sp, n, num("t"), num("p_ratio"))
			case "temperature_from_enthalpy":
				return TemperatureFromEnthalpy(sp, n, num("h_r"))
			default:
				return TemperatureFromEntropy(sp, n, num("s_r"), num("p_ratio"))
			}
		})
		if r.Rows != tc.rows || r.ErrorRows != tc.errors {
			t.Fatalf("%s: %+v", tc.name, r)
		}
	}
}
func TestMixtureCpRMixtureHRMixtureSRTemperatureFromEnthalpyTemperatureFromEntropyReplay(t *testing.T) {
	mixtureReplay[float64](t)
	mixtureReplay[float32](t)
}

func TestMixtureCpRInvalidInputs(t *testing.T) {
	sp, _ := replaySpecies[float64]([]string{"X2"}, nil)
	for _, tc := range []struct {
		n    []float64
		temp float64
		name string
	}{
		{nil, math.NaN(), "n"}, {[]float64{-1}, 0, "n"}, {[]float64{0}, 1, "n"},
		{[]float64{math.Inf(1)}, 1, "n"}, {[]float64{1}, math.NaN(), "t"},
	} {
		_, err := MixtureCpR(sp, tc.n, tc.temp)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != tc.name {
			t.Fatalf("%+v: %v", tc, err)
		}
	}
}
