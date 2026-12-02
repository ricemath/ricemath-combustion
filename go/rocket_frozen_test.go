package combustion

import (
	"slices"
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
