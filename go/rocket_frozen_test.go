package combustion

import (
	"errors"
	"math"
	"slices"
	"testing"
)

func frozenRow[T Float](c replayCase) (T, error) {
	sp, n := portSpecies[T](c.text("species")), replayList[T](c.text("n"))
	num := func(k string) T { return T(replayNum(c.text(k))) }
	if c[0] == "frozen_gamma" {
		return FrozenGamma(sp, n, num("t"))
	}
	mass := replayList[T](c.text("molar_mass"))
	if c[0] == "frozen_sound_speed" {
		return FrozenSoundSpeed(sp, n, mass, num("t"))
	}
	r, err := RocketFrozen(sp, n, mass, num("t_c"), num("pc_pe"))
	return replayValue(err, func() T {
		return []T{r.TChamber, r.TThroat, r.PtPc, r.TExit, r.VelocityExit, r.AreaRatio, r.Cstar, r.Cf, r.IspVacuum}[slices.Index([]string{"t_chamber", "t_throat", "pt_pc", "t_exit", "velocity_exit", "area_ratio", "cstar", "cf", "isp_vacuum"}, c[4])]
	})
}

func frozenReplay[T Float](t *testing.T) {
	for name, counts := range map[string][2]int{"frozen_gamma": {6, 0}, "frozen_sound_speed": {7, 1}, "rocket_frozen": {56, 2}} {
		r := replay[T](t, name, frozenRow[T])
		failPart2(t, r.Rows != counts[0] || r.ErrorRows != counts[1] || r.XRows != 0, name, r)
	}
}

func TestFrozenGammaFrozenSoundSpeedRocketFrozenReplay(t *testing.T) {
	frozenReplay[float64](t)
	frozenReplay[float32](t)
}

func TestRocketFrozenQuadraticMaximumAndError(t *testing.T) {
	p := replayMust(maxFlux(func(p float64) (float64, error) { return -(p - 0.6) * (p - 0.6), nil }))
	failPart2(t, math.Abs(p-0.6) >= 1e-7, p)
	for _, failAt := range []int{1, 2, 3, 4} {
		calls := 0
		_, err := maxFlux(func(p float64) (float64, error) {
			calls++
			if calls == failAt {
				return 0, ErrSingular
			}
			return -(p - 0.6) * (p - 0.6), nil
		})
		failPart2(t, !errors.Is(err, ErrSingular), failAt, err)
	}
}
