package combustion

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"sync"
	"testing"

	"github.com/ricemath/ricemath-combustion-rust/go/internal/fixture"
)

// Fixture parsing is strict; malformed inputs are test setup failures.
func replayMust[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}
func replayNum(s string) float64 { v, _, err := fixture.Float(s); return replayMust(v, err) }

type replayCase []string

func (c replayCase) text(k string) string {
	for _, p := range strings.Split(c[3], ";") {
		key, v, _ := strings.Cut(p, "=")
		if key == k {
			return v
		}
	}
	panic("missing input " + k)
}
func (c replayCase) count(k string) int { return replayMust(strconv.Atoi(c.text(k))) }
func replayList[T Float](s string) []T {
	if s == "" {
		return nil
	}
	values := replayMust(fixture.Floats(s, ","))
	out := make([]T, len(values))
	for i, v := range values {
		out[i] = T(v)
	}
	return out
}

// Raw rows retain formula, mass, intervals and coefficients, including NASA9.
var speciesTable = sync.OnceValue(func() [][]string { return replayMust(fixture.Read("../tests/fixtures/species.tsv")).Rows })

func raw(name string) []string {
	for _, r := range speciesTable() {
		if r[0] == name {
			return r
		}
	}
	panic("no species " + name)
}

type replayNasa7[T Float] struct{ bounds, low, high []T }

func nasa7[T Float](r []string) replayNasa7[T] {
	if r[1] != "nasa7" {
		panic("not nasa7: " + r[0])
	}
	c := strings.Split(r[5], "|")
	return replayNasa7[T]{replayList[T](r[4]), replayList[T](c[0]), replayList[T](c[1])}
}
func (s replayNasa7[T]) TRange() (T, T) { return s.bounds[0], s.bounds[2] }
func (s replayNasa7[T]) value(t T, kind int) (T, error) {
	if err := checkTemperature("t", t, s.bounds[0], s.bounds[2]); err != nil {
		return 0, err
	}
	a := s.low
	if t > s.bounds[1] {
		a = s.high
	}
	switch kind {
	case 0:
		return a[0] + T(t*(a[1]+T(t*(a[2]+T(t*(a[3]+T(t*a[4]))))))), nil
	case 1:
		return (a[0] + T(t*(a[1]/2+T(t*(a[2]/3+T(t*(a[3]/4+T(t*(a[4]/5))))))))) + a[5]/t, nil
	case 2:
		return T(a[0]*ln(t)) + T(t*(a[1]+T(t*(a[2]/2+T(t*(a[3]/3+T(t*(a[4]/4)))))))) + a[6], nil
	default:
		return T(a[0]*(1-ln(t))) - T(t*(a[1]/2+T(t*(a[2]/6+T(t*(a[3]/12+T(t*(a[4]/20)))))))) + a[5]/t - a[6], nil
	}
}
func (s replayNasa7[T]) CpR(t T) (T, error) { return s.value(t, 0) }
func (s replayNasa7[T]) HRt(t T) (T, error) { return s.value(t, 1) }
func (s replayNasa7[T]) SR(t T) (T, error)  { return s.value(t, 2) }
func (s replayNasa7[T]) GRt(t T) (T, error) { return s.value(t, 3) }
func replaySpecies[T Float](names, elements []string) ([]Thermo[T], []T) {
	sp, f := make([]Thermo[T], len(names)), make([]T, len(names)*len(elements))
	for j, name := range names {
		r := raw(name)
		sp[j] = nasa7[T](r)
		for i, e := range elements {
			for _, p := range strings.Split(r[2], ",") {
				key, v, _ := strings.Cut(p, ":")
				if key == e {
					f[i*len(names)+j] = T(replayNum(v))
				}
			}
		}
	}
	return sp, f
}

func replayError(want string, err error) bool {
	var invalid *InvalidInputError
	var outside *OutOfRangeError
	if strings.HasPrefix(want, "InvalidInput:") {
		return errors.As(err, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:")
	}
	if strings.HasPrefix(want, "OutOfRange:") {
		return errors.As(err, &outside) && outside.Name == strings.TrimPrefix(want, "OutOfRange:")
	}
	return errors.Is(err, map[string]error{"Singular": ErrSingular, "NoSolution": ErrNoSolution, "NoConvergence": ErrNoConvergence}[want]) && err != nil
}

type (
	replayReport struct {
		Rows, ErrorRows, XRows int
		Worst                  float64
	}
	replayTesting interface {
		Helper()
		Errorf(string, ...any)
		Logf(string, ...any)
	}
)

// replay checks O: |y-o| <= k*u*scale; X: |y-x| <= k*u*scale+|x-o|.
// u is epsilon(T) for eps, otherwise 1. Every failure is collected in one report.
func replay[T Float](t replayTesting, function string, f func(replayCase) (T, error)) (r replayReport) {
	t.Helper()
	name := "cases.tsv"
	if is32[T]() {
		name = "cases_f32.tsv"
	}
	table := replayMust(fixture.Read("../tests/fixtures/" + name))
	failures := []string{}
	check := func(bad bool, row []string, why string) {
		if bad {
			failures = append(failures, fmt.Sprintf("%s %v: %s", name, row, why))
		}
	}
	for _, row := range table.Rows {
		if row[0] != function {
			continue
		}
		r.Rows++
		y, err := f(replayCase(row))
		if row[5] != "-" {
			r.ErrorRows++
			check(!replayError(row[5], err), row, fmt.Sprintf("expected %s, got %v", row[5], err))
			continue
		}
		if err != nil {
			check(true, row, err.Error())
			continue
		}
		o, u, scale, k := replayNum(row[6]), 1.0, replayNum(row[9]), replayNum(row[10])
		if row[8] == "eps" {
			u = float64(epsilon[T]())
		}
		delta, bound := math.Abs(float64(y)-o), k*u*scale
		r.Worst = math.Max(r.Worst, delta/(u*scale))
		check(delta > bound || isNan(y), row, fmt.Sprintf("route O got %g oracle %g bound %g", y, o, bound))
		if row[11] != "-" {
			r.XRows++
			x := replayNum(row[11])
			check(math.Abs(float64(y)-x) > bound+math.Abs(x-o), row, "route X")
		}
	}
	check(r.Rows == 0, nil, "no rows of "+function)
	if len(failures) > 0 {
		t.Errorf("failed rows: %s", strings.Join(failures, "\n"))
	}
	t.Logf("%s %s: %+v", name, function, r)
	return
}

func replayDense[T Float](t *testing.T, f func(int, []T, []T) error) replayReport {
	return replay[T](t, "solve_dense", func(c replayCase) (T, error) {
		a, b := replayList[T](c.text("a")), replayList[T](c.text("b"))
		err := f(c.count("size"), a, b)
		if err != nil {
			return 0, err
		}
		return b[int(replayNum(strings.TrimPrefix(c[4], "x:")))], nil
	})
}

func replayTP[T Float](t *testing.T, f func(System[T], T, T, Options[T], []T, []T) (Equilibrium[T], error)) replayReport {
	return replay[T](t, "equilibrium_tp", func(c replayCase) (T, error) { return tpRow(c, f) })
}

func tpRow[T Float](c replayCase, f func(System[T], T, T, Options[T], []T, []T) (Equilibrium[T], error)) (T, error) {
	names := strings.Split(c.text("species"), ",")
	sp, formula := replaySpecies[T](names, strings.Split(c.text("elements"), ","))
	if c[2] == "short_formula" {
		formula = formula[:len(formula)-1]
	}
	s, err := NewSystem(sp, formula, replayList[T](c.text("b")))
	if err != nil {
		return 0, err
	}
	n, length, o := make([]T, len(names)), EquilibriumWorkLen(s.Elements(), s.Species()), DefaultOptions[T]()
	switch c[2] {
	case "short_n":
		n = n[:len(n)-1]
	case "short_work":
		length--
	case "max_iter_1":
		o.MaxIter = 1
	}
	r, err := f(s, T(replayNum(c.text("t"))), T(replayNum(c.text("p_ratio"))), o, n, make([]T, length))
	if err != nil || c[4] == "n_total" {
		return r.NTotal, err
	}
	for j, name := range names {
		if c[4] == "n:"+name {
			return n[j], nil
		}
	}
	return 0, fmt.Errorf("missing output %s", c[4])
}
