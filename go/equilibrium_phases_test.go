package combustion

import (
	"testing"

	"ricemath.com/combustion/internal/fixture"
)

type phaseConstant[T Float] struct{ g T }

func (phaseConstant[T]) TRange() (T, T)     { return 200, 6000 }
func (phaseConstant[T]) CpR(T) (T, error)   { return 0, nil }
func (phaseConstant[T]) HRt(T) (T, error)   { return 0, nil }
func (s phaseConstant[T]) SR(T) (T, error)  { return -s.g, nil }
func (s phaseConstant[T]) GRt(T) (T, error) { return s.g, nil }

// Given synthetic phases and ions, when equilibrated from cold and warm starts, then independent references and conservation hold.
func TestEquilibriumPhaseReferences(t *testing.T) {
	phaseReferences[float64](t)
	phaseReferences[float32](t)
}

func phaseReferences[T Float](t *testing.T) {
	for _, kind := range []string{"condensed", "ions"} {
		rows := replayMust(fixture.Read(repoPath(t, "tests/data/equilibrium_"+kind+".tsv"))).Rows
		for ri, row := range rows {
			p, g, b1, b2 := T(replayNum(row[1])), T(replayNum(row[2])), T(replayNum(row[3])), T(replayNum(row[4]))
			sp := []Thermo[T]{phaseConstant[T]{0}, phaseConstant[T]{0}, phaseConstant[T]{g}}
			formula, b := []T{1, 0, 1, 0, 1, 0}, []T{b1, b2}
			if kind == "ions" {
				sp = []Thermo[T]{phaseConstant[T]{0}, phaseConstant[T]{g}, phaseConstant[T]{b1}}
				formula, b = []T{1, 1, 0}, []T{b2}
			}
			s := replayMust(NewSystem(sp, formula, b))
			w := make([]T, EquilibriumCondensedWorkLen(s.Elements(), 3))
			for _, n := range [][]T{make([]T, 3), {1, 1, 10}} {
				var eq Equilibrium[T]
				var err error
				if kind == "ions" {
					eq, err = EquilibriumIonsTp(s, []T{0, 1, -1}, 2, 1000, p, DefaultOptions[T](), n, w)
				} else {
					eq, err = EquilibriumCondensedTp(s, 2, 1000, p, DefaultOptions[T](), n, w)
				}
				failPart2(t, err != nil, row, err)
				bound := replayNum(row[choose(is32[T](), 8, 7)])
				expected := []float64{replayNum(row[5]), float64(b2), replayNum(row[6])}
				scale := float64(b1 + b2)
				if kind == "ions" {
					expected = []float64{replayNum(row[5]), replayNum(row[6]), replayNum(row[6])}
					scale = float64(b2)
				}
				for j, v := range n {
					limit := bound * scale
					if kind == "ions" && j > 0 {
						limit = bound * expected[j]
					}
					failPart2(t, !isFinite(v) || abs(float64(v)-expected[j]) > limit, kind, row, n)
				}
				total := n[0] + n[1]
				if kind == "ions" {
					total += n[2]
				}
				if ri == 0 && !is32[T]() {
					nativeDocValue(t, float64(total))
				}
				failPart2(t, abs(eq.NTotal-total) > T(bound*scale), eq, n)
			}
		}
	}
}

// Given competing phases, when the more favorable phase is selected, then the earlier phase leaves.
func TestEquilibriumPhaseSwitch(t *testing.T) {
	sp := []Thermo[float64]{phaseConstant[float64]{0}, phaseConstant[float64]{0}, phaseConstant[float64]{0}, phaseConstant[float64]{-10}, phaseConstant[float64]{-13}}
	s := replayMust(NewSystem(sp, []float64{1, 0, 0, 1, 1, 0, 1, 0, 1, 2, 0, 0, 1, 0, 0}, []float64{1, 1, 1}))
	n := make([]float64, 5)
	_, err := EquilibriumCondensedTp(s, 3, 1000, 1, DefaultOptions[float64](), n, make([]float64, EquilibriumCondensedWorkLen(3, 5)))
	failPart2(t, err != nil, err)
	for _, row := range replayMust(fixture.Read(repoPath(t, "tests/data/equilibrium_phase_switch.tsv"))).Rows {
		for j, v := range n {
			failPart2(t, abs(v-replayNum(row[j+1])) > replayNum(row[6]), n, row)
		}
	}
}

func TestEquilibriumPhaseInvalid(t *testing.T) {
	s := replayMust(NewSystem([]Thermo[float64]{phaseConstant[float64]{0}, phaseConstant[float64]{0}, phaseConstant[float64]{0}}, []float64{1, 1, 0}, []float64{1}))
	o, n, w := DefaultOptions[float64](), make([]float64, 3), make([]float64, EquilibriumIonsWorkLen(1, 3))
	_, a := EquilibriumCondensedTp(s, 0, 1000, 1, o, n, w)
	_, b := EquilibriumIonsTp(s, []float64{0, .5, -1}, 2, 1000, 1, o, n, w)
	_, c := EquilibriumIonsTp(s, []float64{0, 1, -1}, 3, 1000, 1, o, n, w)
	for i, err := range []error{a, b, c} {
		failPart2(t, !replayError([]string{"InvalidInput:gas_species", "InvalidInput:charges", "InvalidInput:electron"}[i], err), err)
	}
}
