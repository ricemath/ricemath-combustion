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
		if e != nil { return 0,e }; return v[slices.Index([]string{"m", "p", "rho", "t"}, c[4])], e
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
		failPart2(t, zero != ad || !(more < y && y < zero), c, zero, ad, more)
	}
}
