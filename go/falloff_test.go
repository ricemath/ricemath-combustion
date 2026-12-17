package combustion

import (
	"errors"
	"fmt"
	"math"
	"os"
	"strings"
	"testing"

	"ricemath.com/combustion/internal/fixture"
)

func falloffCall[T Float](name string, k0, kinf, m, t T, p []T) (T, error) {
	switch name {
	case "falloff_rate_lindemann":
		return FalloffRateLindemann(k0, kinf, m)
	case "falloff_rate_troe":
		if len(p) < 3 || len(p) > 4 {
			return 0, &InvalidInputError{"params", "want 3 or 4 Troe values"}
		}
		var extra *T
		if len(p) == 4 {
			v := p[3]
			extra = &v
		}
		return FalloffRateTroe(k0, kinf, m, t, [3]T{p[0], p[1], p[2]}, extra)
	case "falloff_rate_sri":
		if len(p) != 5 {
			return 0, &InvalidInputError{"params", "want 5 SRI values"}
		}
		return FalloffRateSri(k0, kinf, m, t, [5]T{p[0], p[1], p[2], p[3], p[4]})
	default:
		return 0, &InvalidInputError{name, "unknown falloff row"}
	}
}

func falloffReplay[T Float](t *testing.T, rows [][]string, tol float64) {
	t.Helper()
	for _, row := range rows {
		parse := func(s string) T {
			v, ok, err := fixture.Float(s)
			failPart2(t, err != nil || !ok, s, err)
			return T(v)
		}
		raw, err := fixture.Floats(row[5], ",")
		failPart2(t, err != nil, row, err)
		params := make([]T, len(raw))
		for i, v := range raw {
			params[i] = T(v)
		}
		y, err := falloffCall(row[0], parse(row[1]), parse(row[2]), parse(row[3]), parse(row[4]), params)
		got := float64(y)
		for _, col := range []int{6, 7} {
			want, ok, perr := fixture.Float(row[col])
			failPart2(t, perr != nil || !ok || err != nil || math.Abs(got-want) > tol*math.Abs(want), row[0], got, want, err)
		}
	}
}

func TestFalloffExampleText(t *testing.T) {
	var b strings.Builder
	v, err := FalloffRateLindemann(2.0, 4.0, 2.0)
	fmt.Fprintf(&b, "L %.6g %v\n", v, err)
	t2 := 5000.0
	v, err = FalloffRateTroe(2.0, 8.0, 1.0, 1000.0, [3]float64{0.6, 100, 2000}, &t2)
	fmt.Fprintf(&b, "T %.6g %v\n", v, err)
	v, err = FalloffRateSri(2.0, 8.0, 1.0, 1000.0, [5]float64{0.54, 201, 1024, 1, 0})
	fmt.Fprintf(&b, "S %.6g %v\n", v, err)
	if err := os.WriteFile("/tmp/falloff-examples.txt", []byte(b.String()), 0o644); err != nil {
		t.Fatal(err)
	}
}

func TestFalloffRateLindemannFalloffRateTroeFalloffRateSriReplay(t *testing.T) {
	table := replayMust(fixture.Read(repoPath(t, "tests/data/falloff.tsv")))
	failPart2(t, len(table.Rows) != 10, len(table.Rows))
	falloffReplay[float64](t, table.Rows, 1e-13)
	falloffReplay[float32](t, table.Rows, 5e-5)
}

func TestFalloffIdentitiesAndLimits(t *testing.T) {
	k := replayMust(FalloffRateLindemann(1.5e3, 2.0e6, 40.0))
	with := func(d float64) float64 {
		return replayMust(FalloffRateSri(1.5e3, 2.0e6, 40.0, 1000.0, [5]float64{1, 0, 1e-3, d, 0}))
	}
	eps := float64(epsilon[float64]())
	failPart2(t, math.Abs(with(1)-k) > 8*eps*k, with(1), k)
	failPart2(t, math.Abs(with(2)-2*k) > 16*eps*k, with(2))
	p := [3]float64{0.6, 100, 2000}
	failPart2(t, replayMust(FalloffRateTroe(1.5e3, 2.0e6, 40.0, 1000.0, p, nil)) >= k)
	failPart2(t, replayMust(FalloffRateLindemann(2.0, 3.0, 0.0)) != 0)
	failPart2(t, replayMust(FalloffRateTroe(2.0, 3.0, 0.0, 1000.0, p, nil)) != 0)
	s := [5]float64{0.5, 200, 1000, 1, 0}
	failPart2(t, replayMust(FalloffRateSri(2.0, 3.0, 0.0, 1000.0, s)) != 0)
	hi := replayMust(FalloffRateLindemann(1e300, 7.0, 1e300))
	failPart2(t, math.Abs(hi-7) >= 1e-12, hi)
	hi32 := replayMust(FalloffRateLindemann[float32](1e20, 7, 1e20))
	failPart2(t, math.Abs(float64(hi32)-7) > 5e-5*7, hi32)
}

func falloffName(err error) string {
	var input *InvalidInputError
	if !errors.As(err, &input) {
		return ""
	}
	return input.Name
}

func TestFalloffNonPhysicalInputs(t *testing.T) {
	p := [3]float64{0.6, 100, 2000}
	s := [5]float64{0.5, 200, 1000, 1, 0}
	troeOf := func(temp float64, pp [3]float64, t2 *float64) string {
		_, err := FalloffRateTroe(1.0, 1.0, 1.0, temp, pp, t2)
		return falloffName(err)
	}
	sriOf := func(temp float64, pp [5]float64) string {
		_, err := FalloffRateSri(1.0, 1.0, 1.0, temp, pp)
		return falloffName(err)
	}
	for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		_, err := FalloffRateLindemann(bad, 1, 1)
		failPart2(t, falloffName(err) != "k0", bad, err)
		_, err = FalloffRateLindemann(1, bad, 1)
		failPart2(t, falloffName(err) != "kinf", bad, err)
		failPart2(t, troeOf(bad, p, nil) != "t", bad)
		failPart2(t, sriOf(bad, s) != "t", bad)
		failPart2(t, troeOf(900, [3]float64{0.5, bad, 1}, nil) != "t3", bad)
		failPart2(t, troeOf(900, [3]float64{0.5, 1, bad}, nil) != "t1", bad)
		failPart2(t, sriOf(900, [5]float64{1, 1, bad, 1, 0}) != "c", bad)
		failPart2(t, sriOf(900, [5]float64{1, 1, 1, bad, 0}) != "d", bad)
	}
	for _, bad := range []float64{-1, math.NaN(), math.Inf(1)} {
		_, err := FalloffRateLindemann(1, 1, bad)
		failPart2(t, falloffName(err) != "m", bad, err)
	}
	nan := math.NaN()
	failPart2(t, troeOf(900, [3]float64{nan, 1, 1}, nil) != "a")
	failPart2(t, troeOf(900, p, &nan) != "t2")
	failPart2(t, troeOf(900, [3]float64{9, 1e4, 1}, nil) != "f_cent")
	_, err := FalloffRateTroe(0.0, 1.0, -1.0, 0.0, p, nil)
	failPart2(t, falloffName(err) != "k0", err)
	_, err = FalloffRateTroe(2.0, 3.0, 0.0, 0.0, p, nil)
	failPart2(t, falloffName(err) != "t", err)
	_, err = FalloffRateSri(2.0, 3.0, 0.0, 0.0, s)
	failPart2(t, falloffName(err) != "t", err)
	for _, c := range []struct {
		p    [5]float64
		name string
	}{
		{[5]float64{nan, 1, 1, 1, 0}, "a"},
		{[5]float64{1, nan, 1, 1, 0}, "b"},
		{[5]float64{1, 1, 1, 1, nan}, "e"},
		{[5]float64{-9, 0, 1, 1, 0}, "base"},
		{[5]float64{1, 1, 1000, 1, 1000}, "result"},
	} {
		failPart2(t, sriOf(900, c.p) != c.name, c.name)
	}
}
