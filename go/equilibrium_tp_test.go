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
	r = replay[T](t, "equilibrium_work_len", func(c replayCase) (map[string]T, error) {
		return map[string]T{"value": T(EquilibriumWorkLen(c.count("n_elements"), c.count("n_species")))}, nil
	})
	failPart2(t, r.Rows != 4 || r.ErrorRows != 0 || r.XRows != 0, r)
}

var tpNames = []string{"X2", "Y2", "X2Y", "XY", "X", "Y"}

func tpSolve(t *testing.T, names []string, temp float64, n []float64) ([]float64, uint32) {
	t.Helper()
	sp, f := replaySpecies[float64](t, names, []string{"X", "Y"})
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
		_, f := replaySpecies[float64](t, tpNames, []string{"X", "Y"})
		for i, b := range []float64{2, 1} {
			sum := 0.0
			for j, n := range cold {
				sum += f[i*6+j] * n
			}
			failPart2(t, abs(sum-b) > 1e-10, sum)
		}
		warm, it := tpSolve(t, tpNames, temp, append([]float64(nil), cold...))
		failPart2(t, it > 3, it)
		ones, _ := tpSolve(t, tpNames, temp, []float64{1, 1, 1, 1, 1, 1})
		back, _ := tpSolve(t, rev, temp, make([]float64, 6))
		for j, a := range cold {
			for k, b := range []float64{warm[j], ones[j], back[5-j]} {
				rel := 1e-10
				if k == 1 {
					rel = 1e-9
				}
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
	sp, _ := replaySpecies[T](t, []string{"X2"}, nil)
	s, err := NewSystem(sp, []T{2}, []T{2})
	failPart2(t, err != nil, err)
	n, work := []T{1}, make([]T, EquilibriumWorkLen(1, 1))
	o := DefaultOptions[T]()
	o.MaxIter = 1
	_, err = EquilibriumTp(s, T(1500), T(1), o, n, work)
	var nc *NoConvergenceError
	failPart2(t, !errors.As(err, &nc) || nc.Iterations != 1, err)
	n[0] = 1
	o.MaxIter = 2
	r, err := EquilibriumTp(s, T(1500), T(1), o, n, work)
	failPart2(t, err != nil || r.Iterations != 2 || r.NTotal != 1 || n[0] != 1, r, err, n)
}

type replayCapture struct{ messages []string }

func (*replayCapture) Helper() {}
func (c *replayCapture) Errorf(format string, args ...any) {
	c.messages = append(c.messages, fmt.Sprintf(format, args...))
}
func (*replayCapture) Logf(string, ...any) {}
func TestReplayRejectsPerturbationAndMissingRows(t *testing.T) {
	for _, fn := range []string{"equilibrium_tp", "absent"} {
		capture := &replayCapture{}
		replay[float64](capture, fn, func(c replayCase) (map[string]float64, error) {
			out, err := tpRow(t, c, EquilibriumTp[float64])
			for k, v := range out {
				out[k] = v * (1 + 1e-6)
			}
			return out, err
		})
		failPart2(t, len(capture.messages) != 1 || !strings.HasPrefix(capture.messages[0], "failed rows"), capture.messages)
	}
}
