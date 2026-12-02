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

func TestArrheniusRateRoutePIdentities(t *testing.T) {
	failPart2(t, replayMust(ArrheniusRate(2.0, 0.0, 0.0, 300.0)) != 2, "constant rate")
	kf, lnk := 2.0, 0.7
	kr := replayMust(ReverseRateConstant(kf, lnk))
	q := replayMust(RateOfProgress(kf, kr, []float64{1, math.Exp(lnk)}, []float64{-1, 1}))
	failPart2(t, math.Abs(q) > 64*epsilon[float64]()*(kf+kr), "equilibrium", q)
	c := []float64{1, 0.4}
	failPart2(t, replayMust(RateOfProgress(kf, kr, c, []float64{-1, 1})) != -replayMust(RateOfProgress(kr, kf, c, []float64{1, -1})), "reverse")
	failPart2(t, replayMust(ArrheniusRate(1.0, 1.0, 1000.0, 1200.0)) <= replayMust(ArrheniusRate(1.0, 1.0, 1000.0, 1000.0)), "temperature trend")
}

func TestReactionHRReverseReactionAndVanTHoff(t *testing.T) {
	sp, nu := portSpecies[float64]("X2,Y2,X2Y"), []float64{-2, -1, 2}
	for _, temp := range []float64{350, 1500, 4200} {
		forward := replayMust(ReactionLnKp(sp, nu, temp))
		back := replayMust(ReactionLnKp(sp, []float64{2, 1, -2}, temp))
		failPart2(t, math.Abs(forward+back) >= 1e-14, temp)
	}
	slope := (replayMust(ReactionLnKp(sp, nu, 1500.01)) - replayMust(ReactionLnKp(sp, nu, 1499.99))) / 0.02
	expected := replayMust(ReactionHR(sp, nu, 1500)) / (1500 * 1500)
	failPart2(t, math.Abs(slope-expected) > 1e-6*math.Abs(expected), slope, expected)
}

func TestElementTotalsStoichiometricEquivalenceAndElementBalance(t *testing.T) {
	v, f, o := []float64{1, -2, 0}, []float64{2.5, 0.25, 0}, []float64{0.1, 2, 7.52}
	ratio := replayMust(StoichiometricRatio(v, f, o))
	failPart2(t, math.Abs(replayMust(EquivalenceRatio(v, f, o, ratio))-1) > 1e-15, ratio)
	_, formula := replaySpecies[float64]([]string{"X2", "Y2", "X2Y"}, []string{"X", "Y"})
	a, b := make([]float64, 2), make([]float64, 2)
	replayMust(0, ElementTotals(formula, []float64{2, 1, 0}, a))
	replayMust(0, ElementTotals(formula, []float64{0, 0, 2}, b))
	failPart2(t, !slices.Equal(a, b), a, b)
}

func TestReactionCpRThermodynamicIdentities(t *testing.T) {
	for _, c := range []struct {
		names string
		nu    []float64
	}{{"X2,Y2,X2Y", []float64{-1, -0.5, 1}}, {"Y2,Z2,ZY", []float64{-0.5, -0.5, 1}}} {
		sp := portSpecies[float64](c.names)
		for _, temp := range []float64{1000, 2500} {
			h, s, kp := replayMust(ReactionHR(sp, c.nu, temp))/temp, replayMust(ReactionSR(sp, c.nu, temp)), replayMust(ReactionLnKp(sp, c.nu, temp))
			failPart2(t, math.Abs(kp+h-s) > 1e-10*(math.Abs(h)+math.Abs(s)+1), c, temp)
			if c.names == "Y2,Z2,ZY" {
				for _, p := range []float64{1e5, 101325} {
					failPart2(t, math.Float64bits(replayMust(ReactionLnKc(sp, c.nu, temp, p))) != math.Float64bits(kp), p)
				}
			}
		}
		cp := replayMust(ReactionCpR(sp, c.nu, 1500))
		slope := (replayMust(ReactionHR(sp, c.nu, 1500.01)) - replayMust(ReactionHR(sp, c.nu, 1499.99))) / 0.02
		failPart2(t, math.Abs(slope-cp) > 1e-6*(math.Abs(cp)+1), slope, cp)
	}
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
	for _, c := range []struct {
		v, f, o []float64
		name    string
	}{
		{[]float64{nan}, nil, nil, "fuel"}, {[]float64{nan}, []float64{0}, nil, "oxidizer"}, {[]float64{nan}, []float64{nan}, []float64{nan}, "valence"}, {[]float64{1}, []float64{nan}, []float64{nan}, "fuel"}, {[]float64{1}, []float64{1}, []float64{nan}, "oxidizer"},
	} {
		_, err := StoichiometricRatio(c.v, c.f, c.o)
		reactionInvalid(t, err, c.name)
	}
	_, err := EquivalenceRatio([]float64{1}, []float64{0}, []float64{0}, nan)
	failPart2(t, !errors.Is(err, ErrNoSolution), err)
	for _, bad := range []float64{nan, math.Inf(1), 0, -1} {
		_, err := EquivalenceRatio([]float64{1}, []float64{1}, []float64{-1}, bad)
		reactionInvalid(t, err, "ratio")
	}
	reactionValidation(t)
}

func reactionValidation(t *testing.T) {
	sp := portSpecies[float64]("X2")
	for _, f := range []func([]Thermo[float64], []float64, float64) (float64, error){ReactionHR[float64], ReactionLnKp[float64], ReactionSR[float64], ReactionCpR[float64]} {
		_, err := f(sp, []float64{math.NaN()}, 0)
		reactionInvalid(t, err, "nu")
		_, err = f(sp, nil, 0)
		reactionInvalid(t, err, "nu")
		_, err = f(sp, []float64{0}, 7000)
		failPart2(t, !replayError("OutOfRange:t", err), err)
		v, err := f(nil, nil, 0)
		failPart2(t, err != nil || v != 0, v, err)
	}
	for _, p := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		_, err := ReactionLnKc(sp, []float64{0}, 0, p)
		reactionInvalid(t, err, "p_ref")
	}
	_, err := ReactionLnKc(sp, []float64{math.NaN()}, 0, 0)
	reactionInvalid(t, err, "nu")
}

func TestArrheniusRateRateOfProgressValidationAndLimits(t *testing.T) {
	nan, inf := math.NaN(), math.Inf(1)
	for _, c := range []struct {
		a, b, e, temp float64
		name          string
	}{
		{0, nan, nan, 0, "a"}, {1, nan, nan, 0, "b"}, {1, 0, nan, 0, "ea_r"}, {1, 0, 0, 0, "t"}, {1, 0, -1e308, 1, "result"},
	} {
		_, err := ArrheniusRate(c.a, c.b, c.e, c.temp)
		reactionInvalid(t, err, c.name)
	}
	for _, c := range []struct {
		kf, lk float64
		name   string
	}{{-1, nan, "kf"}, {1, nan, "ln_kc"}, {1, -1000, "result"}, {0, -1000, "result"}} {
		_, err := ReverseRateConstant(c.kf, c.lk)
		reactionInvalid(t, err, c.name)
	}
	for _, c := range []struct {
		kf, kr   float64
		conc, nu []float64
		name     string
	}{
		{-1, -1, nil, nil, "kf"},
		{1, -1, nil, nil, "kr"},
		{1, 1, nil, []float64{nan}, "conc"},
		{1, 1, []float64{-1}, []float64{nan}, "conc"},
		{1, 1, []float64{1}, []float64{nan}, "nu"},
		{1, 1, []float64{1}, []float64{inf}, "nu"},
		{1, 1, []float64{1e308}, []float64{-2}, "result"},
	} {
		_, err := RateOfProgress(c.kf, c.kr, c.conc, c.nu)
		reactionInvalid(t, err, c.name)
	}
	failPart2(t, replayMust(ArrheniusRate(1.0, 0.0, 1e308, 1.0)) != 0, "underflow")
	failPart2(t, replayMust(ReverseRateConstant(0.0, 0.0)) != 0, "zero forward")
	failPart2(t, replayMust(RateOfProgress(3.0, 1.0, []float64{4, 9}, []float64{-0.5, 0.5})) != 3, "fractional orders")
	failPart2(t, replayMust(RateOfProgress(3.0, 1.0, []float64{0}, []float64{0})) != 2, "zero coefficient")
}
