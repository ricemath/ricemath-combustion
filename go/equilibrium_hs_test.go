package combustion

import (
	"errors"
	"math"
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
	if err == nil {
		if r.T < 200 || r.T > 6000 {
			t.Fatal(r)
		}
	} else if !errors.Is(err, ErrNoSolution) {
		t.Fatal(err)
	}
}

func TestEquilibriumHpEquilibriumSpRouteP(t *testing.T) {
	s := hsSystem[float64]()
	work, n := make([]float64, EquilibriumWorkLen(2, 6)), make([]float64, 6)
	options := DefaultOptions[float64]()
	h := replayMust(MixtureHR(s.thermo, []float64{2, 1, 0, 0, 0, 0}, 298.15))
	r := replayMust(EquilibriumHp(s, h, 1, options, n, work))
	scale := math.Abs(replayMust(MixtureHR(s.thermo, []float64{0, 0, 2, 0, 0, 0}, 3000)))
	if math.Abs(replayMust(MixtureHR(s.thermo, n, r.T))-h) > 1e-9*scale {
		t.Fatal("enthalpy target")
	}
	full := replayMust(TemperatureFromEnthalpy(s.thermo, []float64{0, 0, 2, 0, 0, 0}, h))
	if r.T >= full {
		t.Fatalf("%g >= %g", r.T, full)
	}
	m, k := make([]float64, 6), make([]float64, 6)
	replayMust(EquilibriumTp(s, 3000, 1, options, m, work))
	entropy := replayMust(MixtureSR(s.thermo, m, 3000, 1))
	out := replayMust(EquilibriumSp(s, entropy, 1, options, k, work))
	if math.Abs(out.T-3000) > 1e-8*math.Max(out.T, 3000) {
		t.Fatal(out)
	}
	back := replayMust(MixtureSR(s.thermo, k, out.T, 1))
	if math.Abs(back-entropy) > 1e-9*math.Max(math.Abs(back), math.Abs(entropy)) {
		t.Fatalf("%g vs %g", back, entropy)
	}
}
