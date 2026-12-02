package combustion

import (
	"errors"
	"math"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-combustion-rust/go/internal/fixture"
)

func reactionRow[T Float](c replayCase) (T, error) {
	num := func(k string) T { return T(replayNum(c.text(k))) }
	list := func(k string) []T { return replayList[T](c.text(k)) }
	switch c[0] {
	case "element_totals":
		elements := strings.Split(c.text("elements"), ",")
		_, formula := replaySpecies[T](strings.Split(c.text("species"), ","), elements)
		b := make([]T, len(elements))
		return replayValue(ElementTotals(formula, list("n"), b), func() T { return b[slices.Index(elements, strings.TrimPrefix(c[4], "b:"))] })
	case "stoichiometric_ratio":
		return StoichiometricRatio(list("valence"), list("fuel"), list("oxidizer"))
	case "equivalence_ratio":
		return EquivalenceRatio(list("valence"), list("fuel"), list("oxidizer"), num("ratio"))
	case "arrhenius_rate":
		return ArrheniusRate(num("a"), num("b"), num("ea_r"), num("t"))
	case "reverse_rate_constant":
		return ReverseRateConstant(num("kf"), num("ln_kc"))
	case "rate_of_progress":
		return RateOfProgress(num("kf"), num("kr"), list("conc"), list("nu"))
	}
	sp, nu, temp := portSpecies[T](c.text("species")), list("nu"), num("t")
	switch c[0] {
	case "reaction_h_r":
		return ReactionHR(sp, nu, temp)
	case "reaction_ln_kp":
		return ReactionLnKp(sp, nu, temp)
	case "reaction_s_r":
		return ReactionSR(sp, nu, temp)
	case "reaction_cp_r":
		return ReactionCpR(sp, nu, temp)
	default:
		return ReactionLnKc(sp, nu, temp, num("p_ref"))
	}
}

func reactionReplay[T Float](t *testing.T) {
	for name, counts := range map[string][2]int{"element_totals": {9, 2}, "stoichiometric_ratio": {12, 3}, "equivalence_ratio": {28, 1}, "reaction_h_r": {17, 1}, "reaction_ln_kp": {17, 1}} {
		r := replay[T](t, name, reactionRow[T])
		failPart2(t, r.Rows != counts[0] || r.ErrorRows != counts[1] || r.XRows != 0, name, r)
	}
	for _, name := range []string{"kinetics", "rxthermo"} {
		reactionData[T](t, name)
	}
	failPart2(t, len(speciesTable()) != 10, "species count")
	for _, r := range speciesTable() {
		portSpecies[T](r[0])
	}
	t.Logf("species.tsv: rows=%d float32=%v", len(speciesTable()), is32[T]())
}

func reactionData[T Float](t *testing.T, name string) {
	file := name + choose(is32[T](), "_f32", "") + ".tsv"
	report := replayReport{}
	for _, row := range replayMust(fixture.Read("../tests/data/" + file)).Rows {
		c := replayCase(row)
		if name == "kinetics" {
			c = replayCase{row[0], row[1], "-", row[2], "value", row[3], row[4], "-", row[5], row[6], row[7], row[8]}
		}
		y, err := reactionRow[T](c)
		report.Rows++
		if c[5] != "-" {
			report.ErrorRows++
			failPart2(t, !replayError(c[5], err), c, err)
			continue
		}
		bound := replayNum(c[10]) * float64(epsilon[T]()) * replayNum(c[9])
		delta := math.Abs(float64(y) - replayNum(c[6]))
		report.Worst = math.Max(report.Worst, delta/bound)
		failPart2(t, err != nil || !isFinite(y) || delta > bound, c, y, err)
		if c[11] != "-" {
			report.XRows++
			extra := choose(name == "kinetics", math.Abs(replayNum(c[11])-replayNum(c[6])), 0.0)
			failPart2(t, math.Abs(float64(y)-replayNum(c[11])) > bound+extra, c, y)
		}
	}
	failPart2(t, report.Rows != choose(name == "kinetics", 72, 39) || report.ErrorRows != choose(name == "kinetics", 3, 7), file, report)
	if name == "rxthermo" {
		failPart2(t, report.XRows != choose(is32[T](), 0, 32), file, report)
	}
	t.Logf("%s: %+v", file, report)
}

func TestArrheniusRateElementTotalsEquivalenceRatioRateOfProgressReactionCpRReactionHRReplay(t *testing.T) {
	reactionReplay[float64](t)
	reactionReplay[float32](t)
}

func reactionInvalid(t *testing.T, err error, name string) {
	t.Helper()
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != name {
		t.Errorf("got %v, want InvalidInput:%s", err, name)
	}
}

func TestElementTotalsValidationOrderAndEmptySpecies(t *testing.T) {
	nan := math.NaN()
	for _, c := range []struct {
		f, n, b []float64
		name    string
	}{
		{[]float64{nan}, []float64{-1}, nil, "b"},
		{[]float64{nan}, []float64{-1}, []float64{9}, "n"},
		{[]float64{nan}, []float64{1}, []float64{9}, "formula"},
		{nil, []float64{1}, []float64{9}, "n"},
		{[]float64{1}, []float64{math.Inf(1)}, []float64{9}, "n"},
	} {
		before := slices.Clone(c.b)
		reactionInvalid(t, ElementTotals(c.f, c.n, c.b), c.name)
		failPart2(t, !slices.Equal(c.b, before), "error mutated output")
	}
	b := []float64{1, 1}
	replayMust(0, ElementTotals[float64](nil, nil, b))
	failPart2(t, !slices.Equal(b, []float64{0, 0}), b)
}
