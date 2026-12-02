package combustion

import (
	"math"
	"slices"
	"testing"

	"github.com/ricemath/ricemath-combustion-rust/go/internal/fixture"
)

func flameRow[T Float](c replayCase) (T, error) {
	num := func(k string) T { return T(replayNum(c.text(k))) }
	if c[0] == "cj_detonation" {
		v, e := CjDetonation(num("gamma"), num("q_rt"))
		if e != nil {
			return 0, e
		}
		return v[slices.Index([]string{"m", "p", "rho", "t"}, c[4])], e
	}
	r, p := replayList[T](c.text("reactants")), replayList[T](c.text("products"))
	if c[0] == "explosion_pressure_ratio" {
		return ExplosionPressureRatio(r, num("t_reactants"), p, num("t_products"))
	}
	s := portSpecies[T](c.text("species"))
	switch c[0] {
	case "flame_temperature_hp":
		return FlameTemperatureHp(s, r, num("t_reactants"), p)
	case "flame_temperature_uv":
		return FlameTemperatureUv(s, r, num("t_reactants"), p)
	case "flame_temperature_hp_loss":
		return FlameTemperatureHpLoss(s, r, num("t_reactants"), p, num("heat_loss_r"))
	default:
		return PreheatTemperatureHp(s, r, p, num("t_flame"))
	}
}

func flameReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		name string
		rows int
	}{{"mixture_u_r", 9}, {"flame_temperature_hp", 10}, {"flame_temperature_uv", 9}, {"explosion_pressure_ratio", 9}} {
		r := replay[T](t, tc.name, func(c replayCase) (T, error) {
			if tc.name == "mixture_u_r" {
				return MixtureUR(portSpecies[T](c.text("species")), replayList[T](c.text("n")), T(replayNum(c.text("t"))))
			}
			return flameRow[T](c)
		})
		failPart2(t, r.Rows != tc.rows, tc.name, r)
	}
	for _, name := range []string{"cjdetonation", "flameloss"} {
		file := name + choose(is32[T](), "_f32", "") + ".tsv"
		rows, errs := 0, 0
		for _, r := range replayMust(fixture.Read("../tests/data/" + file)).Rows {
			rows++
			c := replayCase(r)
			y, e := flameRow[T](c)
			if r[5] != "-" {
				errs++
				failPart2(t, !replayError(r[5], e), r, e)
				continue
			}
			o := replayNum(r[6])
			bound := replayNum(r[10]) * float64(epsilon[T]()) * replayNum(r[9])
			failPart2(t, e != nil || isNan(y) || math.Abs(float64(y)-o) > bound, r, y, e)
			if r[11] != "-" {
				failPart2(t, math.Abs(replayNum(r[11])-o) > choose(name == "cjdetonation", 1e-8, 1e-6)*math.Abs(o), r)
			}
			if name == "cjdetonation" {
				cjReplayProperty[T](t, c)
			}
			if name == "flameloss" {
				flameLossProperty(t, c, y)
			}
		}
		failPart2(t, rows != choose(name == "cjdetonation", 76, 11) || errs != choose(name == "cjdetonation", 4, 3), file, rows, errs)
		t.Logf("%s: rows=%d errors=%d", file, rows, errs)
	}
}

func TestCjDetonationFlameTemperatureHpFlameTemperatureUvExplosionPressureRatioMixtureURReplay(t *testing.T) {
	flameReplay[float64](t)
	flameReplay[float32](t)
}

func flameLossProperty[T Float](t *testing.T, c replayCase, y T) {
	s := portSpecies[T](c.text("species"))
	r, p := replayList[T](c.text("reactants")), replayList[T](c.text("products"))
	if c[0] == "preheat_temperature_hp" {
		back := replayMust(FlameTemperatureHp(s, r, y, p))
		target := T(replayNum(c.text("t_flame")))
		failPart2(t, abs(back-target) > choose(is32[T](), T(1e-3), T(1e-9)*target), c, back)
	} else {
		tr, loss := T(replayNum(c.text("t_reactants"))), T(replayNum(c.text("heat_loss_r")))
		zero := replayMust(FlameTemperatureHpLoss(s, r, tr, p, T(0)))
		ad := replayMust(FlameTemperatureHp(s, r, tr, p))
		more := replayMust(FlameTemperatureHpLoss(s, r, tr, p, loss*T(1.1)))
		failPart2(t, zero != ad || more >= y || y >= zero, c, zero, ad, more)
	}
}

func TestCjDetonationZeroHeatAndMonotoneInHeatInputChecksInOrder(t *testing.T) {
	for _, g := range []float64{1.1, 1.2, 1.4} {
		failPart2(t, replayMust(CjDetonation(g, 0.)) != [4]float64{1, 1, 1, 1}, g)
		last := [2]float64{1, 1}
		for _, q := range []float64{1e-8, 1, 10, 30, 100} {
			v := replayMust(CjDetonation(g, q))
			failPart2(t, v[0] <= last[0] || v[1] <= last[1] || v[1] <= 1 || v[2] <= 1, v)
			last = [2]float64{v[0], v[1]}
		}
	}
	for _, tc := range []struct {
		g, q float64
		want string
	}{
		{math.NaN(), math.NaN(), "InvalidInput:gamma"},
		{1, 1, "InvalidInput:gamma"},
		{math.Inf(1), 1, "InvalidInput:gamma"},
		{1.4, -1e-300, "InvalidInput:q_rt"},
		{1.4, math.NaN(), "InvalidInput:q_rt"},
		{1.4, math.MaxFloat64, "NoSolution"},
	} {
		_, e := CjDetonation(tc.g, tc.q)
		failPart2(t, !replayError(tc.want, e), tc, e)
	}
}

func TestMixtureURInternalEnergyOperationOrderFlameTemperatureHpEnergyConservation(t *testing.T) {
	s := portSpecies[float64]("X2,Y2,X2Y")
	for _, v := range []float64{350, 1800, 4200} {
		n := []float64{0.3, 0.1, 1.7}
		var total float64
		for _, x := range n {
			total += x
		}
		expected := replayMust(MixtureHR(s, n, v)) - total*v
		failPart2(t, math.Float64bits(replayMust(MixtureUR(s, n, v))) != math.Float64bits(expected), v)
	}
	for _, tc := range [][2][]float64{{{2, 1, 0}, {0, 0, 2}}, {{2, 2, 0}, {0, 1, 2}}, {{2, 0.5, 0}, {1, 0, 1}}} {
		var lastH, lastU float64
		for _, v := range []float64{350, 600} {
			hp, uv := replayMust(FlameTemperatureHp(s, tc[0], v, tc[1])), replayMust(FlameTemperatureUv(s, tc[0], v, tc[1]))
			h, u := replayMust(MixtureHR(s, tc[0], v)), replayMust(MixtureUR(s, tc[0], v))
			failPart2(t, math.Abs(replayMust(MixtureHR(s, tc[1], hp))-h) > 1e-9*math.Abs(h) || math.Abs(replayMust(MixtureUR(s, tc[1], uv))-u) > 1e-9*math.Abs(u) || uv <= hp || hp <= lastH || uv <= lastU, tc, v, hp, uv)
			lastH, lastU = hp, uv
		}
	}
}

func TestFlameTemperatureHpFlameTemperatureUvValidationOrderAndSearchBoundaries(t *testing.T) {
	s := portSpecies[float64]("X2,Y2,X2Y")
	r, p := []float64{2, 1, 0}, []float64{0, 0, 2}
	for _, solve := range []func([]Thermo[float64], []float64, float64, []float64) (float64, error){FlameTemperatureHp[float64], FlameTemperatureUv[float64]} {
		for _, tc := range []struct {
			r, p []float64
			v    float64
			want string
		}{
			{nil, nil, math.NaN(), "InvalidInput:reactants"}, {r, nil, 100, "OutOfRange:t_reactants"}, {r, nil, 300, "InvalidInput:products"}, {p, r, 300, "NoSolution"},
		} {
			_, e := solve(s, tc.r, tc.v, tc.p)
			failPart2(t, !replayError(tc.want, e), tc, e)
		}
		for _, v := range []float64{200, 6000} {
			failPart2(t, replayMust(solve(s, r, v, r)) != v, v)
		}
	}
	for _, tc := range []struct {
		r, p   []float64
		tr, tp float64
		want   string
	}{
		{nil, nil, 0, 0, "InvalidInput:reactants"}, {r, r, 0, 0, "InvalidInput:t_reactants"}, {[]float64{1}, []float64{-1}, 300, 0, "InvalidInput:products"}, {r, r, 300, math.NaN(), "InvalidInput:t_products"},
	} {
		_, e := ExplosionPressureRatio(tc.r, tc.tr, tc.p, tc.tp)
		failPart2(t, !replayError(tc.want, e), tc, e)
	}
	for _, n := range [][]float64{nil, {-1, 1, 1}, {0, 0, 0}, {math.Inf(1), 0, 0}, r} {
		_, e := MixtureUR(s, n, math.NaN())
		failPart2(t, !replayError(choose(len(n) == 3 && n[0] == 2, "InvalidInput:t", "InvalidInput:n"), e), n, e)
	}
}

func TestFlameTemperatureHpLossValidationAndBoundaries(t *testing.T) {
	s := portSpecies[float64]("X2,Y2,X2Y")
	r, p := []float64{2, 1, 0}, []float64{0, 0, 2}
	nan := math.NaN()
	for _, tc := range []struct {
		r, p    []float64
		v, loss float64
		want    string
	}{
		{nil, nil, nan, nan, "InvalidInput:reactants"},
		{r, nil, nan, nan, "InvalidInput:t_reactants"},
		{r, nil, 300, nan, "InvalidInput:products"},
		{r, p, 300, nan, "InvalidInput:heat_loss_r"},
		{r, p, 300, math.Inf(1), "InvalidInput:heat_loss_r"},
		{r, p, 300, math.Inf(-1), "InvalidInput:heat_loss_r"},
		{r, p, 300, 1e9, "NoSolution"},
	} {
		_, e := FlameTemperatureHpLoss(s, tc.r, tc.v, tc.p, tc.loss)
		failPart2(t, !replayError(tc.want, e), tc, e)
	}
	for _, tc := range []struct {
		r, p []float64
		want string
	}{{nil, nil, "reactants"}, {r, nil, "products"}, {r, p, "t_flame"}} {
		_, e := PreheatTemperatureHp(s, tc.r, tc.p, nan)
		failPart2(t, !replayError("InvalidInput:"+tc.want, e), tc, e)
	}
	for _, v := range []float64{200, 6000} {
		failPart2(t, replayMust(PreheatTemperatureHp(s, r, r, v)) != v, v)
	}
	failPart2(t, replayMust(FlameTemperatureHpLoss(s, r, 300., p, -100.)) <= replayMust(FlameTemperatureHp(s, r, 300., p)), "negative loss")
}

func cjReplayProperty[T Float](t *testing.T, c replayCase) {
	v := replayMust(CjDetonation(T(replayNum(c.text("gamma"))), T(replayNum(c.text("q_rt")))))
	failPart2(t, abs(v[3]-v[1]/v[2]) > 8*epsilon[T]()*v[3], c, v)
	if replayNum(c.text("q_rt")) > 0 {
		failPart2(t, v[1] <= 1 || v[2] <= 1, c, v)
	} else {
		failPart2(t, v != [4]T{1, 1, 1, 1}, c, v)
	}
}
