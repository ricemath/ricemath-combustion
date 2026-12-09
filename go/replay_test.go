package combustion

import (
	"errors"
	"fmt"
	"math"
	"slices"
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
	_, v, ok := strings.Cut(";"+c[3], ";"+k+"=")
	replayMust(0, inputUnless(ok, k, "missing fixture input"))
	v, _, _ = strings.Cut(v, ";")
	return v
}
func (c replayCase) count(k string) int { return replayMust(strconv.Atoi(c.text(k))) }
func replayList[T Float](s string) []T {
	values := replayMust(fixture.Floats(choose(s == "", "-", s), ","))
	out := make([]T, len(values))
	writeValues(out, func(i int) T { return T(values[i]) })
	return out
}

// Raw rows retain formula, mass, intervals and coefficients, including NASA9.
var speciesTable = sync.OnceValue(func() [][]string { return replayMust(fixture.Read("../tests/fixtures/species.tsv")).Rows })

func raw(name string) []string {
	rows := speciesTable()
	return rows[slices.IndexFunc(rows, func(r []string) bool { return r[0] == name })]
}

type replayNasa7[T Float] struct{ bounds, low, high []T }

func nasa7[T Float](r []string) replayNasa7[T] {
	replayMust(0, inputUnless(r[1] == "nasa7", r[0], "not nasa7"))
	c := strings.Split(r[5], "|")
	return replayNasa7[T]{replayList[T](r[4]), replayList[T](c[0]), replayList[T](c[1])}
}
func (s replayNasa7[T]) TRange() (low, high T) { return s.bounds[0], s.bounds[2] }
func (s replayNasa7[T]) value(t T, kind int) (T, error) {
	if err := checkTemperature("t", t, s.bounds[0], s.bounds[2]); err != nil {
		return 0, err
	}
	a := choose(t > s.bounds[1], s.high, s.low)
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
func replaySpecies[T Float](names, elements []string) (species []Thermo[T], matrix []T) {
	sp, f := make([]Thermo[T], len(names)), make([]T, len(names)*len(elements))
	for j, name := range names {
		r := raw(name)
		sp[j] = nasa7[T](r)
		for _, p := range strings.Split(r[2], ",") {
			e, v, _ := strings.Cut(p, ":")
			if i := slices.Index(elements, e); i >= 0 {
				f[i*len(names)+j] = T(replayNum(v))
			}
		}
	}
	return sp, f
}

func replayError(want string, err error) bool {
	var invalid *InvalidInputError
	var outside *OutOfRangeError
	kind, name, _ := strings.Cut(want, ":")
	return (errors.As(err, &invalid) && kind == "InvalidInput" && invalid.Name == name) || (errors.As(err, &outside) && kind == "OutOfRange" && outside.Name == name) || (err != nil && errors.Is(err, map[string]error{"Singular": ErrSingular, "NoSolution": ErrNoSolution, "NoConvergence": ErrNoConvergence}[kind]))
}

type replayReport struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}
type replayTesting interface {
	Helper()
	Errorf(string, ...any)
	Logf(string, ...any)
}

// replay checks O: |y-o| <= k*u*scale; X: |y-x| <= k*u*scale+|x-o|.
// u is epsilon(T) for eps, otherwise 1. Failures are collected in one report.
func replay[T Float](t replayTesting, function string, f func(replayCase) (T, error)) (r replayReport) {
	t.Helper()
	name := choose(is32[T](), "cases_f32.tsv", "cases.tsv")
	failures := []string{}
	for _, row := range replayMust(fixture.Read("../tests/fixtures/" + name)).Rows {
		if row[0] != function {
			continue
		}
		r.Rows++
		y, err := f(replayCase(row))
		bad := !replayError(row[5], err)
		if row[5] != "-" {
			r.ErrorRows++
		} else if err == nil {
			o, u, scale := replayNum(row[6]), choose(row[8] == "eps", float64(epsilon[T]()), 1.0), replayNum(row[9])
			delta, bound := math.Abs(float64(y)-o), replayNum(row[10])*u*scale
			r.Worst = math.Max(r.Worst, delta/(u*scale))
			bad = delta > bound || isNan(y)
			if row[11] != "-" {
				r.XRows++
				x := replayNum(row[11])
				bad = bad || math.Abs(float64(y)-x) > bound+math.Abs(x-o)
			}
		}
		if bad {
			failures = append(failures, fmt.Sprintf("%s %v: got %g, error %v", name, row, y, err))
		}
	}
	if r.Rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %s", strings.Join(failures, "\n"))
	}
	t.Logf("%s %s: %+v", name, function, r)
	return
}

func replayValue[T Float](err error, value func() T) (T, error) {
	if err != nil {
		return 0, err
	}
	return value(), nil
}

func replayDense[T Float](t *testing.T, f func(int, []T, []T) error) replayReport {
	return replay[T](t, "solve_dense", func(c replayCase) (T, error) {
		a, b := replayList[T](c.text("a")), replayList[T](c.text("b"))
		return replayValue(f(c.count("size"), a, b), func() T { return b[c.countIndex("x:")] })
	})
}

func (c replayCase) countIndex(prefix string) int {
	return replayMust(strconv.Atoi(strings.TrimPrefix(c[4], prefix)))
}

func replayTP[T Float](t replayTesting, f func(System[T], T, T, Options[T], []T, []T) (Equilibrium[T], error)) replayReport {
	return replay[T](t, "equilibrium_tp", func(c replayCase) (T, error) {
		names := strings.Split(c.text("species"), ",")
		sp, formula := replaySpecies[T](names, strings.Split(c.text("elements"), ","))
		formula = formula[:len(formula)-choose(c[2] == "short_formula", 1, 0)]
		s, err := NewSystem(sp, formula, replayList[T](c.text("b")))
		if err != nil {
			return 0, err
		}
		n := make([]T, len(names)-choose(c[2] == "short_n", 1, 0))
		work := make([]T, EquilibriumWorkLen(s.Elements(), s.Species())-choose(c[2] == "short_work", 1, 0))
		o := DefaultOptions[T]()
		o.MaxIter = choose(c[2] == "max_iter_1", uint32(1), o.MaxIter)
		r, err := f(s, T(replayNum(c.text("t"))), T(replayNum(c.text("p_ratio"))), o, n, work)
		return replayValue(err, func() T {
			return append(n, r.NTotal)[slices.Index(append(names, "n_total"), strings.TrimPrefix(c[4], "n:"))]
		})
	})
}
