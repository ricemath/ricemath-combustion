package combustion

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-combustion-rust/go/internal/fixture"
)

type replayCase struct {
	fields []string
	inputs map[string]string
}

func (c replayCase) text(k string) string {
	v, ok := c.inputs[k]
	if !ok {
		panic("missing input " + k)
	}
	return v
}

func (c replayCase) count(k string) int {
	v, err := strconv.Atoi(c.text(k))
	if err != nil {
		panic(err)
	}
	return v
}

func replayNum(s string) float64 {
	v, _, err := fixture.Float(s)
	if err != nil {
		panic(err)
	}
	return v
}

func replayList[T Float](s string) []T {
	if s == "" {
		return nil
	}
	parts := strings.Split(s, ",")
	v := make([]T, len(parts))
	for i, p := range parts {
		v[i] = T(replayNum(p))
	}
	return v
}

func replayTable(t *testing.T, name string) *fixture.Table {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + name)
	failPart2(t, err != nil, err)
	return table
}

// Raw species retain formula counts, mass and every interval, including NASA9 rows.
func speciesTable(t *testing.T) [][]string { return replayTable(t, "species.tsv").Rows }

func raw(t *testing.T, name string) []string {
	t.Helper()
	for _, r := range speciesTable(t) {
		if r[0] == name {
			return r
		}
	}
	t.Fatalf("no species %s", name)
	return nil
}

type replayNasa7[T Float] struct {
	bounds    []T
	low, high []T
}

func nasa7[T Float](t *testing.T, r []string) replayNasa7[T] {
	t.Helper()
	failPart2(t, r[1] != "nasa7", "not nasa7", r[0])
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
		poly := T(t * (a[1]/2 + T(t*(a[2]/6+T(t*(a[3]/12+T(t*(a[4]/20))))))))
		return T(a[0]*(1-ln(t))) - poly + a[5]/t - a[6], nil
	}
}
func (s replayNasa7[T]) CpR(t T) (T, error) { return s.value(t, 0) }
func (s replayNasa7[T]) HRt(t T) (T, error) { return s.value(t, 1) }
func (s replayNasa7[T]) SR(t T) (T, error)  { return s.value(t, 2) }
func (s replayNasa7[T]) GRt(t T) (T, error) { return s.value(t, 3) }
func replaySpecies[T Float](t *testing.T, names, elements []string) ([]Thermo[T], []T) {
	sp, f := make([]Thermo[T], len(names)), make([]T, len(names)*len(elements))
	for j, name := range names {
		r := raw(t, name)
		sp[j] = nasa7[T](t, r)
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
	return (want == "Singular" && errors.Is(err, ErrSingular)) || (want == "NoSolution" && errors.Is(err, ErrNoSolution)) || (want == "NoConvergence" && errors.Is(err, ErrNoConvergence))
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

// replay checks O and X with the fixture's unmodified k, unit and scale, collecting failures.
func replay[T Float](t replayTesting, function string, f func(replayCase) (map[string]T, error)) replayReport {
	t.Helper()
	name := "cases.tsv"
	if is32[T]() {
		name = "cases_f32.tsv"
	}
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		t.Errorf("failed rows: %v", err)
		return replayReport{}
	}
	r := replayReport{}
	failures := []string{}
	for _, row := range table.Rows {
		if row[0] != function {
			continue
		}
		r.Rows++
		c := replayCase{row, map[string]string{}}
		for _, p := range strings.Split(row[3], ";") {
			key, v, _ := strings.Cut(p, "=")
			c.inputs[key] = v
		}
		out, err := f(c)
		at := fmt.Sprintf("%s %s %s %s index=%s", name, function, row[1], row[2], row[4])
		if row[5] != "-" {
			r.ErrorRows++
			if !replayError(row[5], err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", at, row[5], err))
			}
			continue
		}
		y, ok := out[row[4]]
		if err != nil || !ok {
			failures = append(failures, fmt.Sprintf("%s: missing output or error %v", at, err))
			continue
		}
		checkReplayValue[T](row, y, at, &r, &failures)
	}
	if r.Rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %s", strings.Join(failures, "\n"))
	}
	t.Logf("%s %s: %+v", name, function, r)
	return r
}

func replayDense[T Float](t *testing.T, f func(int, []T, []T) error) replayReport {
	t.Helper()
	return replay[T](t, "solve_dense", func(c replayCase) (map[string]T, error) {
		a, b := replayList[T](c.text("a")), replayList[T](c.text("b"))
		err := f(c.count("size"), a, b)
		out := map[string]T{}
		for i, v := range b {
			out[fmt.Sprintf("x:%d", i)] = v
		}
		return out, err
	})
}

func replayTP[T Float](t *testing.T, f func(System[T], T, T, Options[T], []T, []T) (Equilibrium[T], error)) replayReport {
	t.Helper()
	return replay[T](t, "equilibrium_tp", func(c replayCase) (map[string]T, error) { return tpRow(t, c, f) })
}

func tpRow[T Float](t *testing.T, c replayCase, f func(System[T], T, T, Options[T], []T, []T) (Equilibrium[T], error)) (map[string]T, error) {
	names := strings.Split(c.text("species"), ",")
	sp, formula := replaySpecies[T](t, names, strings.Split(c.text("elements"), ","))
	variant := c.fields[2]
	if variant == "short_formula" {
		formula = formula[:len(formula)-1]
	}
	s, err := NewSystem(sp, formula, replayList[T](c.text("b")))
	if err != nil {
		return nil, err
	}
	n := make([]T, len(names))
	if variant == "short_n" {
		n = n[:len(n)-1]
	}
	length := EquilibriumWorkLen(s.Elements(), s.Species())
	if variant == "short_work" {
		length--
	}
	o := DefaultOptions[T]()
	if variant == "max_iter_1" {
		o.MaxIter = 1
	}
	r, err := f(s, T(replayNum(c.text("t"))), T(replayNum(c.text("p_ratio"))), o, n, make([]T, length))
	out := map[string]T{"n_total": r.NTotal}
	for j, v := range n {
		out["n:"+names[j]] = v
	}
	return out, err
}

func checkReplayValue[T Float](row []string, y T, at string, r *replayReport, failures *[]string) {
	o, u, scale, k := replayNum(row[6]), 1.0, replayNum(row[9]), replayNum(row[10])
	if row[8] == "eps" {
		u = float64(epsilon[T]())
	}
	delta, bound := math.Abs(float64(y)-o), k*u*scale
	r.Worst = math.Max(r.Worst, delta/(u*scale))
	if delta > bound || isNan(y) {
		*failures = append(*failures, fmt.Sprintf("%s: route O got %g oracle %g bound %g", at, y, o, bound))
	}
	if row[11] != "-" {
		r.XRows++
		x := replayNum(row[11])
		if math.Abs(float64(y)-x) > bound+math.Abs(x-o) {
			*failures = append(*failures, at+": route X")
		}
	}
}
