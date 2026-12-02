package combustion

import (
	"errors"
	"fmt"
	"strings"
	"testing"
)

func TestEquilibriumTpReplay(t *testing.T) { tpReplay[float64](t, 178); tpReplay[float32](t, 172) }
func tpReplay[T Float](t *testing.T, x int) {
	r := replayTP(t, EquilibriumTp[T])
	failPart2(t, r.Rows != 215 || r.ErrorRows != 10 || r.XRows != x, r)
	r = replay[T](t, "equilibrium_work_len", func(c replayCase) (T, error) {
		return T(EquilibriumWorkLen(c.count("n_elements"), c.count("n_species"))), nil
	})
	failPart2(t, r.Rows != 4 || r.ErrorRows != 0 || r.XRows != 0, r)
}

var tpNames = []string{"X2", "Y2", "X2Y", "XY", "X", "Y"}

func tpSolve(t *testing.T, names []string, temp float64, n []float64) ([]float64, uint32) {
	t.Helper()
	sp, f := replaySpecies[float64](names, []string{"X", "Y"})
	s, err := NewSystem(sp, f, []float64{2, 1})
	failPart2(t, err != nil, err)
	r, err := EquilibriumTp(s, temp, 1, DefaultOptions[float64](), n, make([]float64, EquilibriumWorkLen(2, len(names))))
	failPart2(t, err != nil, err)
	return n, r.Iterations
}

func TestEquilibriumTpBalanceStartsAndSpeciesOrder(t *testing.T) {
	rev := []string{"Y", "X", "XY", "X2Y", "Y2", "X2"}
	for _, temp := range []float64{1500, 3000, 5000} {
		cold, _ := tpSolve(t, tpNames, temp, make([]float64, 6))
		_, f := replaySpecies[float64](tpNames, []string{"X", "Y"})
		for i, b := range []float64{2, 1} {
			sum := orderedSum(6, func(j int) float64 { return f[i*6+j] * cold[j] })
			failPart2(t, abs(sum-b) > 1e-10, sum)
		}
		warm, it := tpSolve(t, tpNames, temp, append([]float64(nil), cold...))
		failPart2(t, it > 3, it)
		ones, _ := tpSolve(t, tpNames, temp, []float64{1, 1, 1, 1, 1, 1})
		back, _ := tpSolve(t, rev, temp, make([]float64, 6))
		for k, values := range [][]float64{warm, ones, back} {
			rel := []float64{1e-10, 1e-9, 1e-10}[k]
			for j, a := range cold {
				index := j
				if k == 2 {
					index = 5 - j
				}
				b := values[index]
				failPart2(t, abs(a-b) > rel*max(abs(a), abs(b)), a, b)
			}
		}
	}
}

func TestEquilibriumTpFinishingIterationCountsTowardLimit(t *testing.T) {
	finishingLimit[float64](t)
	finishingLimit[float32](t)
}

func finishingLimit[T Float](t *testing.T) {
	sp, _ := replaySpecies[T]([]string{"X2"}, nil)
	s, err := NewSystem(sp, []T{2}, []T{2})
	failPart2(t, err != nil, err)
	n, work := []T{1}, make([]T, EquilibriumWorkLen(1, 1))
	o := DefaultOptions[T]()
	for limit := uint32(1); limit <= 2; limit++ {
		n[0], o.MaxIter = 1, limit
		r, err := EquilibriumTp(s, T(1500), T(1), o, n, work)
		if limit == 1 {
			var nc *NoConvergenceError
			failPart2(t, !errors.As(err, &nc) || nc.Iterations != 1, err)
		} else {
			failPart2(t, err != nil || r.Iterations != 2 || r.NTotal != 1 || n[0] != 1, r, err, n)
		}
	}
}

type replayCapture struct{ messages []string }

func (*replayCapture) Helper() {}
func (c *replayCapture) Errorf(format string, args ...any) {
	c.messages = append(c.messages, fmt.Sprintf(format, args...))
}
func (*replayCapture) Logf(string, ...any) {}
func TestReplayRejectsPerturbationAndMissingRows(t *testing.T) {
	capture := &replayCapture{}
	replayTP[float64](capture, func(s System[float64], temp, p float64, o Options[float64], n, work []float64) (Equilibrium[float64], error) {
		r, err := EquilibriumTp(s, temp, p, o, n, work)
		for j := range n {
			n[j] *= 1 + 1e-6
		}
		r.NTotal *= 1 + 1e-6
		return r, err
	})
	replay[float64](capture, "absent", func(replayCase) (float64, error) { return 0, nil })
	failPart2(t, len(capture.messages) != 2, capture.messages)
	for _, msg := range capture.messages {
		failPart2(t, !strings.HasPrefix(msg, "failed rows"), msg)
	}
}
