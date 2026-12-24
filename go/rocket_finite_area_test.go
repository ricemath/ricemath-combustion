package combustion

import (
	"math"
	"strings"
	"testing"

	"ricemath.com/combustion/internal/fixture"
)

func finiteSpecies[T Float](mode string) []Thermo[T] {
	mk := func(c [7]T) Thermo[T] { return replayMust(NewNasa7[T](100, 1000, 6000, c, c)) }
	if mode == "1" {
		return []Thermo[T]{mk([7]T{3.5, 0.0001, 0, 0, 0, 0, 0}), mk([7]T{4, 0.0002, 0, 0, 0, 1000, -3})}
	}
	return []Thermo[T]{mk([7]T{3.5, 0, 0, 0, 0, 0, 0})}
}

func finiteSystem[T Float](mode string) (sys System[T], mass []T) {
	sp := finiteSpecies[T](mode)
	ones := make([]T, len(sp))
	for i := range ones {
		ones[i] = 1
	}
	mass = make([]T, len(sp))
	for i := range mass {
		mass[i] = 0.028
	}
	return replayMust(NewSystem(sp, ones, []T{1})), mass
}

func finiteReplay[T Float](t *testing.T) {
	name := choose(is32[T](), "rocket_finite_area_f32.tsv", "rocket_finite_area.tsv")
	table := replayMust(fixture.Read(repoPath(t, "tests/data/"+name)))
	for _, c := range table.Rows {
		s, mass := finiteSystem[T](c[1])
		k := s.Species()
		ni, nc, ne, work := make([]T, k), make([]T, k), make([]T, k), make([]T, EquilibriumWorkLen(1, k))
		in := FiniteAreaInput[T]{HR: T(replayNum(c[3])), PinjRatio: T(replayNum(c[4])), PinjPe: T(replayNum(c[5])), AcAt: T(replayNum(c[2]))}
		r, err := RocketFiniteArea(s, mass, in, ni, nc, ne, work)
		if err != nil {
			t.Fatal(c, err)
		}
		ro := r.Rocket
		actual := []T{
			r.Injector.T, r.Injector.PRatio, r.Injector.Velocity, r.Injector.NTotal, r.Combustor.T, r.Combustor.PRatio, r.Combustor.Velocity, r.Combustor.NTotal, r.PInfRatio,
			ro.TChamber, ro.TThroat, ro.PtPc, ro.TExit, ro.VelocityExit, ro.AreaRatio, ro.Cstar, ro.Cf, ro.IspVacuum,
		}
		for _, n := range [][]T{ni, nc, ne} {
			actual = append(actual, choose(len(n) > 1, n[min(1, len(n)-1)], 0))
		}
		oracle := replayList[float64](c[6])
		rtol := replayNum(c[8])
		failPart2(t, len(actual) != len(oracle), c, len(actual))
		for i, v := range actual {
			failPart2(t, math.Abs(float64(v)-oracle[i]) > rtol*math.Max(1, math.Abs(oracle[i])), c, i, v, oracle[i])
		}
		if c[7] != "-" {
			for i, x := range strings.Split(c[7], ",") {
				failPart2(t, math.Abs(replayNum(x)-oracle[i]) > 1e-7*math.Max(1, math.Abs(oracle[i])), c, i)
			}
		}
	}
	failPart2(t, len(table.Rows) != 20, name, len(table.Rows))
}

func TestRocketFiniteAreaReplay(t *testing.T) {
	finiteReplay[float64](t)
	finiteReplay[float32](t)
}

func TestRocketFiniteAreaInvalid(t *testing.T) {
	s, mass := finiteSystem[float64]("0")
	good := FiniteAreaInput[float64]{HR: 10500, PinjRatio: 10, PinjPe: 10, AcAt: 2}
	ni, nc, ne, work := []float64{0}, []float64{0}, []float64{0}, make([]float64, 8)
	for _, tc := range []struct {
		name string
		edit func(*FiniteAreaInput[float64])
	}{
		{"h_r", func(in *FiniteAreaInput[float64]) { in.HR = math.NaN() }},
		{"pinj_ratio", func(in *FiniteAreaInput[float64]) { in.PinjRatio = 0 }},
		{"pinj_pe", func(in *FiniteAreaInput[float64]) { in.PinjPe = 1 }},
		{"ac_at", func(in *FiniteAreaInput[float64]) { in.AcAt = 0.99 }},
	} {
		in := good
		tc.edit(&in)
		_, err := RocketFiniteArea(s, mass, in, ni, nc, ne, work)
		failPart2(t, !replayError("InvalidInput:"+tc.name, err), tc.name, err)
	}
	_, err := RocketFiniteArea(s, nil, good, ni, nc, ne, work)
	failPart2(t, !replayError("InvalidInput:molar_mass", err), err)
	_, err = RocketFiniteArea(s, mass, good, ni, nc, nil, work)
	failPart2(t, !replayError("InvalidInput:n_exit", err), err)
	_, err = RocketFiniteArea(s, mass, good, ni, nc, ne, nil)
	failPart2(t, !replayError("InvalidInput:work", err), err)
	_, err = RocketFiniteAreaWithOptions(s, mass, good, Options[float64]{Tol: 0, MaxIter: 200}, ni, nc, ne, work)
	failPart2(t, !replayError("InvalidInput:tol", err), err)
}
