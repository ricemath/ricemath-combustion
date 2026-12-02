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

func frozenMixture() ([]Thermo[float64], []float64, []float64) {
	names := []string{"X2", "Y2", "X2Y", "XY", "X", "Y"}
	sp, mass := make([]Thermo[float64], len(names)), make([]float64, len(names))
	for i, name := range names {
		sp[i] = portSpecies[float64](name)[0]
		mass[i] = replayNum(raw(name)[3])
	}
	return sp, mass, []float64{0.4, 0.2, 1.5, 0.3, 0.2, 0.1}
}

func TestRocketFrozenSonicThroatAndExpansion(t *testing.T) {
	sp, mass, n := frozenMixture()
	var m float64
	for i, v := range n {
		m += v * mass[i]
	}
	for _, temp := range []float64{2400, 3500} {
		a, b := replayMust(RocketFrozen(sp, n, mass, temp, 10)), replayMust(RocketFrozen(sp, n, mass, temp, 100))
		dh := replayMust(MixtureHR(sp, n, temp)) - replayMust(MixtureHR(sp, n, a.TThroat))
		u, sound := math.Sqrt(2*GasConstant*dh/m), replayMust(FrozenSoundSpeed(sp, n, mass, a.TThroat))
		failPart2(t, math.Abs(u/sound-1) >= 1e-5, u, sound)
		failPart2(t, math.Abs(a.Cf/(a.VelocityExit/a.Cstar)-1) >= 1e-14, a)
		failPart2(t, b.VelocityExit <= a.VelocityExit || b.AreaRatio <= a.AreaRatio, a, b)
	}
}

func TestRocketFrozenValidationOrderAndDomains(t *testing.T) {
	sp, mass, n := frozenMixture()
	nan := math.NaN()
	for _, c := range []struct {
		n, m        []float64
		temp, ratio float64
		want        string
	}{
		{nil, nil, nan, nan, "InvalidInput:n"},
		{n, nil, nan, nan, "InvalidInput:molar_mass"},
		{n, mass, nan, nan, "InvalidInput:t_c"},
		{n, mass, 100, nan, "OutOfRange:t_c"},
		{n, mass, 3000, 0, "InvalidInput:pc_pe"},
		{n, mass, 3000, 1, "InvalidInput:pc_pe"},
		{n, mass, 3000, nan, "InvalidInput:pc_pe"},
		{n, mass, 3000, math.Inf(1), "InvalidInput:pc_pe"},
		{n, mass, 3000, 1.1, "InvalidInput:pc_pe"},
	} {
		_, err := RocketFrozen(sp, c.n, c.m, c.temp, c.ratio)
		failPart2(t, !replayError(c.want, err), c, err)
	}
	_, err := FrozenSoundSpeed(sp, n, nil, 100)
	failPart2(t, !replayError("OutOfRange:t", err), err)
	for _, v := range []float64{0, -1, nan, math.Inf(1)} {
		m := slices.Clone(mass)
		m[0] = v
		_, err := FrozenSoundSpeed(sp, n, m, 3000)
		reactionInvalid(t, err, "molar_mass")
	}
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
