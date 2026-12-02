package combustion

import (
	"bufio"
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-combustion-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-combustion-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module definition")
	}
	if _, err = os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	cases := []struct {
		err      error
		sentinel error
		text     string
	}{
		{&InvalidInputError{Name: "t", Reason: "x"}, ErrInvalidInput, "invalid input t: x"},
		{&OutOfRangeError{Name: "t"}, ErrOutOfRange, "t is outside the temperature range of the species data"},
		{&NoSolutionError{Reason: "r"}, ErrNoSolution, "no solution: r"},
		{&NoConvergenceError{Iterations: 3}, ErrNoConvergence, "no convergence after 3 iterations"},
		{&SingularError{}, ErrSingular, "the linear system is singular"},
	}
	for _, tc := range cases {
		t.Run(tc.text, func(t *testing.T) {
			if tc.err.Error() != tc.text {
				t.Fatalf("text: %q", tc.err.Error())
			}
			wrapped := fmt.Errorf("wrapped: %w", tc.err)
			for _, other := range cases {
				if errors.Is(wrapped, other.sentinel) != (tc.sentinel == other.sentinel) {
					t.Fatalf("sentinel %v", other.sentinel)
				}
			}
			target := reflect.New(reflect.TypeOf(tc.err))
			if !errors.As(wrapped, target.Interface()) || !reflect.DeepEqual(target.Elem().Interface(), tc.err) {
				t.Fatal("typed fields did not survive wrapping")
			}
		})
	}
}

func TestFixtureTables(t *testing.T) {
	for _, tc := range []struct {
		name    string
		rows    int
		columns string
	}{
		{"cases.tsv", 1258, "function case variant inputs index error o o_dec unit scale k x"},
		{"cases_f32.tsv", 1245, "function case variant inputs index error o o_dec unit scale k x"},
		{"species.tsv", 10, "name kind formula molar_mass t coef"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			table, err := fixture.Read("../tests/fixtures/" + tc.name)
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, strings.Fields(tc.columns)) {
				t.Fatalf("table shape: %d %v", len(table.Rows), table.Columns)
			}
			for i, name := range table.Columns {
				if table.Col(name) != i {
					t.Fatal(name)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("unknown column found")
			}
		})
	}
}

func TestFixtureReadFailures(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	if _, err := fixture.Read(path); err == nil {
		t.Fatal("missing file accepted")
	}
	for _, input := range []string{"a\tb\nx\n", "a\nb\tc\n", "# comment\n", "a\n" + strings.Repeat("x", bufio.MaxScanTokenSize*2)} {
		if err := os.WriteFile(path, []byte(input), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("malformed table accepted")
		}
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		value, ok, err := fixture.Float(field)
		if field == "bad" {
			if err == nil {
				t.Fatal("invalid number accepted")
			}
			continue
		}
		if err != nil || ok != (field != "-") {
			t.Fatalf("%q: %v %v", field, ok, err)
		}
		if (field == "nan" && !math.IsNaN(value)) || (field == "inf" && !math.IsInf(value, 1)) || (field == "-inf" && !math.IsInf(value, -1)) || (field == "1.25" && value != 1.25) {
			t.Fatal(field)
		}
	}
	values, err := fixture.Floats("1.25|2.5", "|")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, 2.5}) {
		t.Fatalf("list: %v %v", values, err)
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"bad", "1,-", "1,"} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatal("invalid list accepted")
		}
	}
}
