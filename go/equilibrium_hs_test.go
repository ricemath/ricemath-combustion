package combustion

import (
	"errors"
	"slices"
	"strings"
	"testing"
)

func hsReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		name string
		rows int
	}{{"equilibrium_hp", 44}, {"equilibrium_sp", 20}} {
		r := replay[T](t, tc.name, func(c replayCase) (T, error) {
			names := strings.Split(c.text("species"), ",")
			sp, formula := replaySpecies[T](names, strings.Split(c.text("elements"), ","))
			formula = formula[:len(formula)-choose(c[2] == "short_formula", 1, 0)]
			s, err := NewSystem(sp, formula, replayList[T](c.text("b")))
			if err != nil {
				return 0, err
			}
			n := make([]T, len(names)-choose(c[2] == "short_n", 1, 0))
			work := make([]T, EquilibriumWorkLen(s.Elements(), s.Species())-choose(c[2] == "short_work", 1, 0))
			f, key := EquilibriumHp[T], "h_r"
			if tc.name == "equilibrium_sp" {
				f, key = EquilibriumSp[T], "s_r"
			}
			out, err := f(s, T(replayNum(c.text(key))), T(replayNum(c.text("p_ratio"))), DefaultOptions[T](), n, work)
			return replayValue(err, func() T {
				return append(n, out.T, out.NTotal)[slices.Index(append(names, "t", "n_total"), strings.TrimPrefix(c[4], "n:"))]
			})
		})
		failPart2(t, r.Rows != tc.rows || r.ErrorRows != 2 || r.XRows != 0, tc.name, r)
	}
}

func TestEquilibriumHpEquilibriumSpReplay(t *testing.T) { hsReplay[float64](t); hsReplay[float32](t) }

func hsSystem[T Float]() System[T] {
	sp, f := replaySpecies[T]([]string{"X2", "Y2", "X2Y", "XY", "X", "Y"}, []string{"X", "Y"})
	return replayMust(NewSystem(sp, f, []T{2, 1}))
}

func TestEquilibriumHpColdFrozenProductsF32(t *testing.T) {
	s := hsSystem[float32]()
	h := replayMust(MixtureHR(s.thermo, []float32{0, 0, 1, 0, 0, 0}, 200))
	n := make([]float32, 6)
	work := make([]float32, EquilibriumWorkLen(2, 6))
	r, err := EquilibriumHp(s, h, 1, DefaultOptions[float32](), n, work)
	failPart2(t, (err == nil && (r.T < 200 || r.T > 6000)) || (err != nil && !errors.Is(err, ErrNoSolution)), r, err)
}
