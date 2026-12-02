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
		{"mixture_cp_r", 17, 5},
		{"mixture_h_r", 17, 5},
		{"mixture_s_r", 42, 6},
		{"temperature_from_enthalpy", 22, 4},
		{"temperature_from_entropy", 21, 3},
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
		{nil, math.NaN(), "n"},
		{[]float64{-1}, 0, "n"},
		{[]float64{0}, 1, "n"},
		{[]float64{math.Inf(1)}, 1, "n"},
		{[]float64{1}, math.NaN(), "t"},
	} {
		_, err := MixtureCpR(sp, tc.n, tc.temp)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != tc.name {
			t.Fatalf("%+v: %v", tc, err)
		}
	}
}

func TestMixtureHRTemperatureFromEnthalpyScalingAndRoundTrips(t *testing.T) {
	sp, _ := replaySpecies[float64]([]string{"X2", "Y2", "X2Y"}, nil)
	n, n2 := []float64{.3, .1, 1.7}, []float64{.6, .2, 3.4}
	for _, temp := range []float64{350, 1800, 4200} {
		h := replayMust(MixtureHR(sp, n, temp))
		h2 := replayMust(MixtureHR(sp, n2, temp))
		if math.Abs(h2-2*h) >= 1e-11*math.Max(math.Abs(h), 1) {
			t.Fatalf("enthalpy scaling at %g", temp)
		}
		back := replayMust(TemperatureFromEnthalpy(sp, n, h))
		if math.Abs(back-temp) >= 1e-9*temp {
			t.Fatalf("enthalpy round trip %g: %g", temp, back)
		}
		s := replayMust(MixtureSR(sp, n, temp, 3))
		back = replayMust(TemperatureFromEntropy(sp, n, s, 3))
		if math.Abs(back-temp) >= 1e-9*temp {
			t.Fatalf("entropy round trip %g: %g", temp, back)
		}
		if cp := replayMust(MixtureCpR(sp, n, temp)); cp <= 0 {
			t.Fatal(cp)
		}
	}
}

func TestMixtureSRPressureAndZeroMoles(t *testing.T) {
	sp, _ := replaySpecies[float64]([]string{"X2", "Y2", "X2Y"}, nil)
	n := []float64{.3, 0, 1.7}
	s1 := replayMust(MixtureSR(sp, n, 2000, 1))
	s10 := replayMust(MixtureSR(sp, n, 2000, 10))
	if math.Abs(s1-s10-2*math.Log(10)) >= 1e-12*math.Abs(s1) {
		t.Fatal("pressure shift")
	}
	s2 := replayMust(MixtureSR([]Thermo[float64]{sp[0], sp[2]}, []float64{.3, 1.7}, 2000, 1))
	if math.Abs(s1-s2) >= 1e-13*math.Abs(s1) {
		t.Fatal("zero moles")
	}
}

func TestMixtureSRTemperatureFromEntropyMixingTermAndInverse(t *testing.T) {
	coeff := []float64{2.5, 0, 0, 0, 0, 0, 5}
	species := replayNasa7[float64]{[]float64{200, 1000, 6000}, coeff, coeff}
	sp := []Thermo[float64]{species, species}
	n := []float64{1, 1}
	s := replayMust(MixtureSR(sp, n, 500, 1))
	pure := replayMust(MixtureSR(sp, []float64{2, 0}, 500, 1))
	if math.Abs(s-pure-2*math.Log(2)) >= 1e-13 {
		t.Fatal("mixing term")
	}
	back := replayMust(TemperatureFromEntropy(sp, n, s, 1))
	if math.Abs(back-500) >= 1e-10 {
		t.Fatal(back)
	}
	_, err := TemperatureFromEntropy(sp, n, 1e6, 1)
	if !errors.Is(err, ErrNoSolution) {
		t.Fatal(err)
	}
}
