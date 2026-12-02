package combustion

import (
	"math"
	"strings"
	"testing"
)

func portSpecies[T Float](names string) []Thermo[T] {
	var out []Thermo[T]
	for _, name := range strings.Split(names, ",") {
		r := raw(name)
		b, c := replayList[T](r[4]), strings.Split(r[5], "|")
		if r[1] == "nasa7" {
			out = append(out, replayMust(NewNasa7(b[0], b[1], b[2], [7]T(replayList[T](c[0])), [7]T(replayList[T](c[1])))))
		} else {
			a := make([][9]T, len(c))
			for i, v := range c {
				a[i] = [9]T(replayList[T](v))
			}
			out = append(out, replayMust(NewNasa9(b, a)))
		}
	}
	return out
}

func portNasaReplay[T Float](t *testing.T, kind string, rows, constructors int) {
	for i, suffix := range []string{"cp_r", "h_rt", "s_r", "g_rt", "new"} {
		r := replay[T](t, kind+"_"+suffix, func(c replayCase) (T, error) {
			if suffix == "new" {
				return portNasaNew[T](c, kind)
			}
			s := portSpecies[T](c.text("species"))[0]
			return []func(T) (T, error){s.CpR, s.HRt, s.SR, s.GRt}[i](T(replayNum(c.text("t"))))
		})
		failPart2(t, r.Rows != choose(suffix == "new", constructors, rows) || r.ErrorRows != choose(suffix == "new", constructors, 4), suffix, r)
	}
}

func TestNasa7Replay(t *testing.T) {
	portNasaReplay[float64](t, "nasa7", 76, 6)
	portNasaReplay[float32](t, "nasa7", 76, 6)
	failPart2(t, len(speciesTable()) != 10, "species rows")
	for _, r := range speciesTable() {
		portSpecies[float64](r[0])
		portSpecies[float32](r[0])
	}
}

func portNasaNew[T Float](c replayCase, kind string) (T, error) {
	r := raw(c.text("species"))
	b := replayList[T](r[4])
	parts := strings.Split(r[5], "|")
	nan, inf := T(math.NaN()), T(math.Inf(1))
	if kind == "nasa7" {
		low, high := [7]T(replayList[T](parts[0])), [7]T(replayList[T](parts[1]))
		switch c[2] {
		case "t_low_zero":
			b[0] = 0
		case "t_mid_not_above_t_low":
			b[1] = b[0]
		case "t_high_not_above_t_mid":
			b[2] = b[1]
		case "t_high_infinite":
			b[2] = inf
		case "low_nan":
			low[3] = nan
		case "high_infinite":
			high[0] = inf
		default:
			tpanic(c[2])
		}
		_, err := NewNasa7(b[0], b[1], b[2], low, high)
		return 0, err
	}
	return portNasa9New[T](c)
}

func portNasa9New[T Float](c replayCase) (T, error) {
	r := raw(c.text("species"))
	b, parts := replayList[T](r[4]), strings.Split(r[5], "|")
	nan := T(math.NaN())
	a := make([][9]T, len(parts))
	for i, p := range parts {
		a[i] = [9]T(replayList[T](p))
	}
	switch c[2] {
	case "no_interval":
		a = nil
		b = b[:1]
	case "four_intervals":
		a = make([][9]T, 4)
		b = []T{1, 2, 3, 4, 5}
	case "bounds_length":
		b = b[:len(b)-1]
	case "t_low_zero":
		b[0] = 0
	case "bounds_not_rising":
		b[1] = b[0]
	case "coefficient_nan":
		a[0][0] = nan
	default:
		tpanic(c[2])
	}
	_, err := NewNasa9(b, a)
	return 0, err
}
func tpanic(s string) { panic("unknown variant: " + s) }

func nasaProperties(t *testing.T, s Thermo[float64], temps []float64) {
	for _, v := range temps {
		d := 1e-3
		cp := replayMust(s.CpR(v))
		dh := ((v+d)*replayMust(s.HRt(v+d)) - (v-d)*replayMust(s.HRt(v-d))) / (2 * d)
		ds := (replayMust(s.SR(v+d)) - replayMust(s.SR(v-d))) / (2 * d)
		g, h, entropy := replayMust(s.GRt(v)), replayMust(s.HRt(v)), replayMust(s.SR(v))
		failPart2(t, math.Abs(dh-cp) > 1e-6*math.Abs(cp) || math.Abs(ds*v-cp) > 1e-6*math.Abs(cp) || math.Abs(g-(h-entropy)) > 1e-12*(math.Abs(h)+math.Abs(entropy)), v, cp, dh, ds, g)
	}
}

func TestNasa7DerivativesAndContinuityF32AgreesWithF64(t *testing.T) {
	for _, name := range []string{"X2", "Y2", "X2Y", "XY", "X", "Y", "Z2", "ZY"} {
		s := portSpecies[float64](name)[0]
		nasaProperties(t, s, []float64{400, 1500, 4500})
		failPart2(t, math.Abs(replayMust(s.CpR(1000))-replayMust(s.CpR(1000+1e-9))) >= 1e-9, name)
	}
	s32, s64 := portSpecies[float32]("X2Y")[0], portSpecies[float64]("X2Y")[0]
	for _, v := range []float32{300, 1200, 5000} {
		a, b := float64(replayMust(s32.GRt(v))), replayMust(s64.GRt(float64(v)))
		failPart2(t, math.Abs(a-b) >= 1e-5*math.Abs(b), v, a, b)
	}
}

func TestNasa7IntervalChoiceAndChecksGIsHMinusSNewChecksInOrder(t *testing.T) {
	low, high := [7]float64{1}, [7]float64{2}
	s := replayMust(NewNasa7(200., 1000., 6000., low, high))
	for _, v := range []float64{200, 1000, math.Nextafter(1000, math.Inf(1)), 6000} {
		failPart2(t, replayMust(s.CpR(v)) != choose(v <= 1000, 1., 2.), v)
	}
	for _, tc := range []struct {
		v    float64
		want string
	}{{199, "OutOfRange:t"}, {6000.5, "OutOfRange:t"}, {math.NaN(), "InvalidInput:t"}, {0, "InvalidInput:t"}} {
		for _, f := range []func(float64) (float64, error){s.CpR, s.HRt, s.SR, s.GRt} {
			_, e := f(tc.v)
			failPart2(t, !replayError(tc.want, e), tc, e)
		}
	}
	lo, hi := s.TRange()
	failPart2(t, lo != 200 || hi != 6000, lo, hi)
	c := [7]float64{3.1, 1e-3, -2e-7, 3e-11, -1e-15, -900, 4.2}
	nasaProperties(t, replayMust(NewNasa7(200., 1000., 6000., c, c)), []float64{300, 999, 2500})
	bad := low
	bad[6] = math.NaN()
	for _, tc := range []struct {
		b    [3]float64
		l, h [7]float64
		name string
	}{
		{[3]float64{0, 0, 0}, bad, bad, "t_low"},
		{[3]float64{1, 1, 1}, bad, bad, "t_mid"},
		{[3]float64{1, 2, 2}, bad, bad, "t_high"},
		{[3]float64{1, 2, 3}, bad, bad, "low"},
		{[3]float64{1, 2, 3}, low, bad, "high"},
	} {
		_, e := NewNasa7(tc.b[0], tc.b[1], tc.b[2], tc.l, tc.h)
		failPart2(t, !replayError("InvalidInput:"+tc.name, e), tc, e)
	}
}
