package combustion

import (
	"math"
	"testing"

	"ricemath.com/combustion/internal/fixture"
)

// falloffUInputs reads one row of tests/data/falloff.tsv into the input vector of the Propagate form.
func falloffUInputs(t *testing.T, row []string) (x []float64, want float64) {
	t.Helper()
	p, err := fixture.Floats(row[5], ",")
	must(t, err)
	for _, c := range row[1:5] {
		v, _, ferr := fixture.Float(c)
		must(t, ferr)
		x = append(x, v)
	}
	want, _, err = fixture.Float(row[6])
	must(t, err)
	return append(x, p...), want
}

func troePlain(hasT2 bool) func(y []float64) float64 {
	return func(y []float64) float64 {
		var t2 *float64
		if hasT2 {
			t2 = &y[7]
		}
		v, err := FalloffRateTroe(y[0], y[1], y[2], y[3], [3]float64{y[4], y[5], y[6]}, t2)
		if err != nil {
			panic(err)
		}
		return v
	}
}

func sriPlain(y []float64) float64 {
	v, err := FalloffRateSri(y[0], y[1], y[2], y[3], [5]float64{y[4], y[5], y[6], y[7], y[8]})
	if err != nil {
		panic(err)
	}
	return v
}

func TestFalloffRateTroeUSriUReplay(t *testing.T) {
	// Given the rows of tests/data/falloff.tsv, when the Propagate and U forms run with exact
	// inputs, then the value is the table value and each slope agrees with a central difference.
	table := replayMust(fixture.Read(repoPath(t, "tests/data/falloff.tsv")))
	seen := 0
	for _, row := range table.Rows {
		x, want := falloffUInputs(t, row)
		z := zeros(len(x))
		var got Propagated[float64]
		var err error
		var plain func(x []float64) float64
		switch row[0] {
		case "falloff_rate_troe":
			hasT2 := len(x) == 8
			if !hasT2 {
				x = append(x, 0)
				z = zeros(8)
			}
			got, err = FalloffRateTroePropagate(x, z, hasT2, nil)
			plain = troePlain(hasT2)
		case "falloff_rate_sri":
			got, err = FalloffRateSriPropagate(x, z, nil)
			plain = sriPlain
		default:
			continue
		}
		must(t, err)
		seen++
		failPart2(t, math.Abs(got.Output.Value-want) > 1e-13*math.Abs(want), row[0], got.Output.Value, want)
		if want == 0 {
			continue
		}
		for i := range x {
			h := 1e-6 * math.Max(math.Abs(x[i]), 1e-3)
			up, dn := append([]float64(nil), x...), append([]float64(nil), x...)
			up[i] += h
			dn[i] -= h
			fd := (plain(up) - plain(dn)) / (2 * h)
			failPart2(t, math.Abs(got.Gradient[i]-fd) > 1e-5*(math.Abs(fd)+math.Abs(want)/math.Max(math.Abs(x[i]), 1e-3)*1e-3), row[0], i, got.Gradient[i], fd)
		}
	}
	failPart2(t, seen == 0, seen)
}

func TestFalloffRateTroeUSriUMeasured(t *testing.T) {
	// Given inputs with a standard deviation, when the U forms run, then the value is the plain
	// value and the standard deviation is positive; an invalid input gives an InvalidInputError.
	m := func(v, s float64) Measured[float64] { return Measured[float64]{v, s} }
	u, err := FalloffRateTroeU(m(1e-2, 1e-3), m(1e4, 10), m(1, 0.01), m(800, 5),
		[3]Measured[float64]{m(0.6, 0.01), m(100, 1), m(1000, 10)}, nil)
	must(t, err)
	plain, err := FalloffRateTroe(1e-2, 1e4, 1.0, 800, [3]float64{0.6, 100, 1000}, nil)
	must(t, err)
	failPart2(t, u.Value != plain || !(u.StdDev > 0), u, plain)
	s, err := FalloffRateSriU(m(1e-2, 1e-3), m(1e4, 10), m(1, 0.01), m(800, 5),
		[5]Measured[float64]{m(0.5, 0.01), m(100, 1), m(1000, 10), m(1, 0.01), m(0.1, 0.01)})
	must(t, err)
	failPart2(t, !(s.StdDev > 0), s)
	_, err = FalloffRateTroeU(m(-1, 0), m(1e4, 0), m(1, 0), m(800, 0), [3]Measured[float64]{m(0.6, 0), m(100, 0), m(1000, 0)}, nil)
	failPart2(t, falloffName(err) != "k0", err)
	_, err = FalloffRateSriU(m(1e-2, 0), m(1e4, 0), m(1, 0), m(-800, 0), [5]Measured[float64]{m(0.5, 0), m(100, 0), m(1000, 0), m(1, 0), m(0, 0)})
	failPart2(t, falloffName(err) != "t", err)
}
