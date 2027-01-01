package combustion

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// headerExceptions lists the C names (no prefix, no f32) that Go does not offer, each with its reason.
var headerExceptions = map[string]string{
	"error_kind":                "Go returns the error values of the package, not a C error kind",
	"error_kind_name":           "Go returns the error values of the package, not a C error kind",
	"note_text":                 "C text buffer helper; Go errors carry their own text",
	"version":                   "C version string; Go uses the module version",
	"reflected_shock_u":         "the result has four values; the Go uncertain forms give one value",
	"reflected_shock_propagate": "the result has four values; the Go uncertain forms give one value",
}

func pascal(name string) string {
	var out strings.Builder
	for _, part := range strings.Split(name, "_") {
		out.WriteString(strings.ToUpper(part[:1]) + part[1:])
	}
	return out.String()
}

// Given the two C headers, when the Go source is read, then each C function has a Go function or a reason.
func TestEveryCHeaderFunctionHasAGoFunction(t *testing.T) {
	var source strings.Builder
	files, err := filepath.Glob("*.go")
	must(t, err)
	for _, file := range files {
		if strings.HasSuffix(file, "_test.go") {
			continue
		}
		data, err := os.ReadFile(filepath.Clean(file))
		must(t, err)
		source.Write(data)
	}
	pattern := regexp.MustCompile(`rm_combustion_([a-z0-9_]+)\(`)
	seen := 0
	for _, header := range []string{"ricemath_combustion.h", "ricemath_combustion_uncertain.h"} {
		text := string(repoFile(t, "capi/include/"+header))
		for _, match := range pattern.FindAllStringSubmatch(text, -1) {
			name := strings.ReplaceAll(match[1], "_f32", "")
			seen++
			// The number forms of this language come with their own task.
			base := regexp.MustCompile(`_(ratio|i64)$`).ReplaceAllString(name, "")
			if base != name && regexp.MustCompile(`func `+pascal(base)+`[\[(]`).MatchString(source.String()) {
				continue
			}
			reason, excepted := headerExceptions[name]
			has := regexp.MustCompile(`func ` + pascal(name) + `[\[(]`).MatchString(source.String())
			if !has && !excepted {
				t.Errorf("Go has no function for the C function %s", name)
			}
			if has && excepted {
				t.Errorf("Go has %s, so remove its reason %q", name, reason)
			}
		}
	}
	if seen < 100 {
		t.Fatalf("read only %d C names", seen)
	}
}
