package combustion

import (
	"errors"
	"slices"
	"strings"
	"testing"
)

func hsReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		name, key string
		f         func(System[T], T, T, Options[T], []T, []T) (Equilibrium[T], error)
		rows      int
	}{{"equilibrium_hp", "h_r", EquilibriumHp[T], 44}, {"equilibrium_sp", "s_r", EquilibriumSp[T], 20}} {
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
			out, err := tc.f(s, T(replayNum(c.text(tc.key))), T(replayNum(c.text("p_ratio"))), DefaultOptions[T](), n, work)
			return replayValue(err, func() T {
				return append(n, out.T, out.NTotal)[slices.Index(append(names, "t", "n_total"), strings.TrimPrefix(c[4], "n:"))]
			})
		})
		failPart2(t, r.Rows != tc.rows || r.ErrorRows != 2 || r.XRows != 0, tc.name, r)
	}
}

func TestEquilibriumHpEquilibriumSpReplay(t *testing.T) { hsReplay[float64](t); hsReplay[float32](t) }

func TestEquilibriumHpColdFrozenProductsF32(t *testing.T) {
	sp, f := replaySpecies[float32](tpNames, []string{"X", "Y"})
	s := replayMust(NewSystem(sp, f, []float32{2, 1}))
	h := replayMust(MixtureHR(s.thermo, []float32{0, 0, 1, 0, 0, 0}, 200))
	n := make([]float32, 6)
	work := make([]float32, EquilibriumWorkLen(2, 6))
	r, err := EquilibriumHp(s, h, 1, DefaultOptions[float32](), n, work)
	failPart2(t, (err == nil && (r.T < 200 || r.T > 6000)) || (err != nil && !errors.Is(err, ErrNoSolution)), r, err)
}
