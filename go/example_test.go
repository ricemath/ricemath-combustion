package combustion_test

import (
	"errors"
	"fmt"
	"strings"

	combustion "github.com/ricemath/ricemath-combustion-rust/go"
	"github.com/ricemath/ricemath-combustion-rust/go/internal/fixture"
)

// row returns the numeric inputs of the first good row of a function, or of the first Singular row.
func row(function string, failing bool) map[string][]float64 {
	table, err := fixture.Read("../tests/fixtures/cases.tsv")
	if err != nil {
		panic(err)
	}
	for _, r := range table.Rows {
		if r[0] == function && r[5] == choose(failing, "Singular", "-") {
			out := map[string][]float64{}
			for _, kv := range strings.Split(r[3], ";") {
				k, v, _ := strings.Cut(kv, "=")
				if list, err := fixture.Floats(v, ","); err == nil {
					out[k] = list
				}
			}
			return out
		}
	}
	panic("no row")
}

func choose(c bool, a, b string) string {
	if c {
		return a
	}
	return b
}

// names returns the text list input of the first good row of a function.
func names(function, key string) []string {
	table, err := fixture.Read("../tests/fixtures/cases.tsv")
	if err != nil {
		panic(err)
	}
	for _, r := range table.Rows {
		if r[0] == function && r[5] == "-" {
			for _, kv := range strings.Split(r[3], ";") {
				if k, v, _ := strings.Cut(kv, "="); k == key {
					return strings.Split(v, ",")
				}
			}
		}
	}
	panic("no names")
}

// speciesRow returns the species.tsv row of a name.
func speciesRow(name string) []string {
	table, err := fixture.Read("../tests/fixtures/species.tsv")
	if err != nil {
		panic(err)
	}
	for _, r := range table.Rows {
		if r[0] == name {
			return r
		}
	}
	panic("no species")
}

// species builds the Nasa7 data of the named fixture species.
func species(list []string) []combustion.Thermo[float64] {
	out := make([]combustion.Thermo[float64], 0, len(list))
	for _, name := range list {
		r := speciesRow(name)
		b, err := fixture.Floats(r[4], ",")
		if err != nil {
			panic(err)
		}
		c := strings.Split(r[5], "|")
		lo, err := fixture.Floats(c[0], ",")
		if err != nil {
			panic(err)
		}
		hi, err := fixture.Floats(c[1], ",")
		if err != nil {
			panic(err)
		}
		s, err := combustion.NewNasa7(b[0], b[1], b[2], [7]float64(lo), [7]float64(hi))
		if err != nil {
			panic(err)
		}
		out = append(out, s)
	}
	return out
}

func ExampleSolveDense() {
	// docs:start
	in := row("solve_dense", false)
	n, a, b := int(in["size"][0]), in["a"], in["b"]
	if err := combustion.SolveDense(n, a, b); err != nil {
		panic(err)
	}
	fmt.Printf("x = %.10g %.10g %.10g\n", b[0], b[1], b[2])
	// docs:end
	// Output:
	// x = 1 -2 3
}

func ExampleMixtureCpR() {
	in := row("mixture_cp_r", false)
	v, err := combustion.MixtureCpR(species(names("mixture_cp_r", "species")), in["n"], in["t"][0])
	fmt.Printf("Cp/R = %.10g %v\n", v, err)
	// Output:
	// Cp/R = 8.894622769 <nil>
}

func ExampleMixtureUR() {
	in := row("mixture_u_r", false)
	v, err := combustion.MixtureUR(species(names("mixture_u_r", "species")), in["n"], in["t"][0])
	fmt.Printf("U/R = %.10g %v\n", v, err)
	// Output:
	// U/R = -894.45 <nil>
}

func ExampleElementTotals() {
	in := row("element_totals", false)
	sp, el := names("element_totals", "species"), names("element_totals", "elements")
	formula := make([]float64, len(el)*len(sp))
	for j, name := range sp {
		for _, part := range strings.Split(speciesRow(name)[2], ",") {
			sym, count, _ := strings.Cut(part, ":")
			for i, e := range el {
				if e == sym {
					v, _, err := fixture.Float(count)
					if err != nil {
						panic(err)
					}
					formula[i*len(sp)+j] = v
				}
			}
		}
	}
	b := make([]float64, len(el))
	err := combustion.ElementTotals(formula, in["n"], b)
	fmt.Printf("b = %.10g %.10g %v\n", b[0], b[1], err)
	// Output:
	// b = 4 1.82 <nil>
}

func Example_errors() {
	// docs:start
	in := row("solve_dense", true)
	err := combustion.SolveDense(int(in["size"][0]), in["a"], in["b"])
	var singular *combustion.SingularError
	fmt.Println(errors.Is(err, combustion.ErrSingular), errors.As(err, &singular))
	fmt.Println(err)
	// docs:end
	// Output:
	// true true
	// the linear system is singular
}
