package combustion

import (
	"math"
	"strings"
	"testing"

	"ricemath.com/combustion/internal/fixture"
)

func reflectedReplay[T Float](t *testing.T) {
	name := choose(is32[T](), "reflected_shock_f32.tsv", "reflected_shock.tsv")
	table := replayMust(fixture.Read(repoPath(t, "tests/data/"+name)))
	for _, c := range table.Rows {
		r, err := ReflectedShock(T(replayNum(c[1])), T(replayNum(c[2])))
		if err != nil {
			t.Fatal(c, err)
		}
		oracle, scale := replayList[float64](c[3]), replayList[float64](c[4])
		x := strings.Split(c[6], ",")
		for i, y := range r {
			bound := 32 * float64(epsilon[T]()) * scale[i]
			failPart2(t, !isFinite(y) || math.Abs(float64(y)-oracle[i]) > bound, c, y, bound)
			if x[i] != "-" {
				failPart2(t, math.Abs(replayNum(x[i])-oracle[i]) > 1e-9*math.Abs(oracle[i]), c)
			}
		}
	}
	failPart2(t, len(table.Rows) != 48, name, len(table.Rows))
}

func TestReflectedShockReplay(t *testing.T) {
	reflectedReplay[float64](t)
	reflectedReplay[float32](t)
}

func TestReflectedShockInvalid(t *testing.T) {
	_, err := ReflectedShock(1.0, 2.0)
	failPart2(t, !replayError("InvalidInput:gamma", err), err)
	_, err = ReflectedShock(1.4, 0.99)
	failPart2(t, !replayError("InvalidInput:mach", err), err)
	_, err = ReflectedShock(1.4, math.NaN())
	failPart2(t, !replayError("InvalidInput:mach", err), err)
	r, err := ReflectedShock(1.4, 1.0)
	failPart2(t, err != nil || r != [4]float64{1, 1, 1, 1}, r, err)
}
