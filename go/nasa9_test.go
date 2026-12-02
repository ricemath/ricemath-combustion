package combustion

import (
	"math"
	"strings"
	"testing"
)

func TestNasa9Replay(t *testing.T) {
	portNasaReplay[float64](t, "nasa9", 21, 5)
	portNasaReplay[float32](t, "nasa9", 21, 5)
}

func TestNasa9DerivativesContinuityAndGibbsIdentity(t *testing.T) {
	for _, name := range []string{"N9A", "N9B"} {
		r := raw(name)
		b := replayList[float64](r[4])
		parts := strings.Split(r[5], "|")
		a := make([][9]float64, len(parts))
		for i, p := range parts {
			a[i] = [9]float64(replayList[float64](p))
		}
		s := replayMust(NewNasa9(b, a))
		for i := range a {
			for _, f := range []float64{0.25, 0.5, 0.75} {
				nasaProperties(t, s, []float64{b[i] + f*(b[i+1]-b[i])})
			}
			for _, v := range []float64{b[i], (b[i] + b[i+1]) / 2, b[i+1]} {
				expected := replayMust(s.HRt(v)) - replayMust(s.SR(v))
				failPart2(t, math.Abs(replayMust(s.GRt(v))-expected) > 1e-12*math.Abs(expected), name, v)
			}
			if i == 0 {
				continue
			}
			lower, upper := replayMust(NewNasa9(b[i-1:i+1], a[i-1:i])), replayMust(NewNasa9(b[i:i+2], a[i:i+1]))
			x, y := replayMust(lower.CpR(b[i])), replayMust(upper.CpR(b[i]))
			failPart2(t, math.Abs(x-y) > 1e-6*math.Abs(x) || replayMust(s.CpR(b[i])) != x, name, b[i])
		}
	}
}

func TestNasa9ConstantCpAndIntervalChoiceConstructorValidation(t *testing.T) {
	a := [9]float64{0, 0, 2.5}
	b := a
	b[2] = 4
	s := replayMust(NewNasa9([]float64{1, 10}, [][9]float64{a}))
	for _, v := range []float64{1, 2, 5, 10} {
		failPart2(t, replayMust(s.CpR(v)) != 2.5, v)
	}
	s = replayMust(NewNasa9([]float64{1, 10, 20, 30}, [][9]float64{a, b, a}))
	for _, tc := range [][2]float64{{1, 2.5}, {10, 2.5}, {10.001, 4}, {20, 4}, {30, 2.5}} {
		failPart2(t, replayMust(s.CpR(tc[0])) != tc[1], tc)
	}
	lo, hi := s.TRange()
	failPart2(t, lo != 1 || hi != 30, lo, hi)
	bad := a
	bad[8] = math.Inf(1)
	for _, bounds := range [][]float64{{1}, {1, math.NaN()}, {1, math.Inf(1)}, {-1, 2}, {2, 1}} {
		_, e := NewNasa9(bounds, [][9]float64{bad})
		failPart2(t, !replayError("InvalidInput:t", e), bounds, e)
	}
	_, e := NewNasa9([]float64{1, 2}, [][9]float64{bad})
	failPart2(t, !replayError("InvalidInput:a", e), e)
	first := replayMust(NewNasa9([]float64{1, 2}, [][9]float64{a}))
	failPart2(t, first != replayMust(NewNasa9([]float64{1, 2}, [][9]float64{a})), first)
}
