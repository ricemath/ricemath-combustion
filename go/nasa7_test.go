package combustion

import (
	"math"
	"strings"
	"testing"
)

func portSpecies[T Float](names string) []Thermo[T] {
	var out []Thermo[T]
	for _, name := range strings.Split(names, ",") {
		r := raw(name)
		b, c := replayList[T](r[4]), strings.Split(r[5], "|")
		if r[1] == "nasa7" {
			out = append(out, replayMust(NewNasa7(b[0], b[1], b[2], [7]T(replayList[T](c[0])), [7]T(replayList[T](c[1])))))
		} else {
			a := nasa9Rows[T](c)
			out = append(out, replayMust(NewNasa9(b, a)))
		}
	}
	return out
}

func portNasaReplay[T Float](t *testing.T, kind string, rows, constructors int) {
	for i, suffix := range []string{"cp_r", "h_rt", "s_r", "g_rt", "new"} {
		r := replay[T](t, kind+"_"+suffix, func(c replayCase) (T, error) {
			if suffix == "new" {
				return portNasaNew[T](c, kind)
			}
			s := portSpecies[T](c.text("species"))[0]
			return []func(T) (T, error){s.CpR, s.HRt, s.SR, s.GRt}[i](T(replayNum(c.text("t"))))
		})
		failPart2(t, r.Rows != choose(suffix == "new", constructors, rows) || r.ErrorRows != choose(suffix == "new", constructors, 4), suffix, r)
	}
}

func TestNasa7Replay(t *testing.T) {
	portNasaReplay[float64](t, "nasa7", 76, 6)
	portNasaReplay[float32](t, "nasa7", 76, 6)
	failPart2(t, len(speciesTable()) != 10, "species rows")
	for _, r := range speciesTable() {
		portSpecies[float64](r[0])
		portSpecies[float32](r[0])
	}
}

func portNasaNew[T Float](c replayCase, kind string) (T, error) {
	r := raw(c.text("species"))
	b, parts := replayList[T](r[4]), strings.Split(r[5], "|")
	nan, inf := T(math.NaN()), T(math.Inf(1))
	if kind == "nasa7" {
		low, high := [7]T(replayList[T](parts[0])), [7]T(replayList[T](parts[1]))
		mutate := map[string]func(){
			"t_low_zero": func() { b[0] = 0 }, "t_mid_not_above_t_low": func() { b[1] = b[0] },
			"t_high_not_above_t_mid": func() { b[2] = b[1] }, "t_high_infinite": func() { b[2] = inf },
			"low_nan": func() { low[3] = nan }, "high_infinite": func() { high[0] = inf },
		}
		mutate[c[2]]()
		_, e := NewNasa7(b[0], b[1], b[2], low, high)
		return 0, e
	}
	a := nasa9Rows[T](parts)
	mutate := map[string]func(){
		"no_interval": func() { a = nil; b = b[:1] }, "four_intervals": func() { a = make([][9]T, 4); b = []T{1, 2, 3, 4, 5} },
		"bounds_length": func() { b = b[:len(b)-1] }, "t_low_zero": func() { b[0] = 0 },
		"bounds_not_rising": func() { b[1] = b[0] }, "coefficient_nan": func() { a[0][0] = nan },
	}
	mutate[c[2]]()
	_, e := NewNasa9(b, a)
	return 0, e
}

func nasa9Rows[T Float](parts []string) [][9]T {
	a := make([][9]T, len(parts))
	for i, p := range parts {
		a[i] = [9]T(replayList[T](p))
	}
	return a
}
