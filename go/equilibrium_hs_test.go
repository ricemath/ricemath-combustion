package combustion

import (
	"strings"
	"testing"
)

func hsReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		name string
		rows int
	}{{"equilibrium_hp", 44}, {"equilibrium_sp", 20}} {
		checked := 0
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
			if is32[T]() && tc.name == "equilibrium_sp" && c[1] == "xyz_air" {
				if err != nil {
					t.Fatalf("xyz_air: %v", err)
				}
				checked++
			}
			return replayValue(err, func() T {
				if c[4] == "t" {
					return out.T
				}
				if c[4] == "n_total" {
					return out.NTotal
				}
				for j, name := range names {
					if c[4] == "n:"+name {
						return n[j]
					}
				}
				panic("unknown HS output")
			})
		})
		if r.Rows != tc.rows || r.ErrorRows != 2 || r.XRows != 0 {
			t.Fatalf("%s: %+v", tc.name, r)
		}
		if is32[T]() && tc.name == "equilibrium_sp" && checked != 10 {
			t.Fatalf("xyz_air count: %d", checked)
		}
	}
}
func TestEquilibriumHpEquilibriumSpReplay(t *testing.T) { hsReplay[float64](t); hsReplay[float32](t) }
