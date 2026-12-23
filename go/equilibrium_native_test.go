package combustion

import (
	"fmt"
	"math"
	"slices"
	"strings"
	"testing"

	"ricemath.com/combustion/internal/fixture"
)

// Given the independent reference rows, when each native solver runs, then every value meets its stored bound.
func TestEquilibriumNativeReferences(t *testing.T) {
	seen := map[string]bool{}
	for _, file := range []string{"equilibrium_newton", "equilibrium_derivatives"} {
		rows := replayMust(fixture.Read(repoPath(t, "tests/data/"+file+".tsv"))).Rows
		failPart2(t, len(rows) == 0, "no reference rows")
		for _, row := range rows {
			c := replayCase(row)
			names := strings.Split(c.text("species"), ",")
			sp, f := replaySpecies[float64](names, strings.Split(c.text("elements"), ","))
			s := replayMust(NewSystem(sp, f, replayList[float64](c.text("b"))))
			n, w := make([]float64, len(sp)), make([]float64, EquilibriumDerivativesWorkLen(s.Elements(), len(sp))+EquilibriumNewtonWorkLen(s.Elements(), len(sp)))
			p := replayNum(c.text("p_ratio"))
			o := DefaultOptions[float64]()
			var eq Equilibrium[float64]
			var err error
			var got float64
			switch row[0] {
			case "equilibrium_newton_tp":
				eq, err = EquilibriumNewtonTp(s, replayNum(c.text("t")), p, o, n, w)
			case "equilibrium_newton_hp":
				eq, err = EquilibriumNewtonHp(s, replayNum(c.text("h_r")), p, replayNum(c.text("t_start")), o, n, w)
			case "equilibrium_newton_sp":
				eq, err = EquilibriumNewtonSp(s, replayNum(c.text("s_r")), p, replayNum(c.text("t_start")), o, n, w)
			default:
				d, e := EquilibriumDerivatives(s, replayNum(c.text("t")), p, o, n, w)
				err = e
				values := map[string]float64{"cp_r": d.CpR, "cv_r": d.CvR, "dlnv_dlnt": d.DlnvDlnt, "dlnv_dlnp": d.DlnvDlnp, "gamma_s": d.GammaS}
				got = values[row[4]]
				if row[4] == "sound_speed" {
					masses := make([]float64, len(sp))
					for j, name := range names {
						masses[j] = replayNum(raw(name)[3])
					}
					got, err = EquilibriumSoundSpeed(s, replayNum(c.text("t")), p, masses, o, n, w)
				}
			}
			if file == "equilibrium_newton" {
				got = nativeValue(row[4], names, n, eq)
			}
			key := row[0] + row[4]
			if (row[4] == "n_total" || row[4] == "cp_r" || row[4] == "sound_speed") && !seen[key] {
				nativeDocValue(t, replayNum(row[6]))
				seen[key] = true
			}
			failPart2(t, err != nil || math.IsNaN(got) || abs(got-replayNum(row[6])) > replayNum(row[9])*replayNum(row[10]), row, got, err)
		}
	}
}

// Given invalid arguments, when each new public solver runs, then the argument name survives the error.
func TestEquilibriumNativeInvalid(t *testing.T) {
	sp, _ := replaySpecies[float64]([]string{"X2"}, nil)
	s := replayMust(NewSystem(sp, []float64{2}, []float64{2}))
	o, n := DefaultOptions[float64](), []float64{1}
	w := make([]float64, EquilibriumDerivativesWorkLen(1, 1))
	_, a := EquilibriumNewtonTp(s, 1500, 0, o, n, w)
	_, b := EquilibriumNewtonHp(s, math.NaN(), 1, 1500, o, n, w)
	_, c := EquilibriumNewtonSp(s, math.NaN(), 1, 1500, o, n, w)
	_, d := EquilibriumDerivatives(s, 1500, 1, o, n, nil)
	_, e := EquilibriumSoundSpeed(s, 1500, 1, []float64{-1}, o, n, w)
	for i, err := range []error{a, b, c, d, e} {
		failPart2(t, !replayError("InvalidInput:"+[]string{"p_ratio", "h_r", "s_r", "work", "molar_mass"}[i], err), err)
	}
}

func nativeValue(index string, names []string, n []float64, eq Equilibrium[float64]) float64 {
	switch index {
	case "t":
		return eq.T
	case "n_total":
		return eq.NTotal
	default:
		return n[slices.Index(names, strings.TrimPrefix(index, "n:"))]
	}
}

func nativeDocValue(t *testing.T, v float64) {
	t.Helper()
	for _, path := range []string{"go/README.md", "docs/go.md"} {
		failPart2(t, !strings.Contains(string(repoFile(t, path)), fmt.Sprintf("%.10g", v)), path, v)
	}
}
