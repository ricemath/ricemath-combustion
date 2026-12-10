package combustion

import (
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"
)

func docsRead(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc, src := docsRead(t, repoPath(t, "docs/go.md")), docsRead(t, "example_test.go")
	parts := regexp.MustCompile(`(?s)// docs:start\n(.*?)// docs:end`).FindAllStringSubmatch(src, -1)
	if len(parts) != 2 {
		t.Fatalf("want 2 marked parts, got %d", len(parts))
	}
	for _, p := range parts {
		lines := strings.Split(strings.TrimRight(p[1], "\n\t"), "\n")
		for i, l := range lines {
			lines[i] = strings.TrimPrefix(l, "\t")
		}
		if want := "```go\n" + strings.Join(lines, "\n") + "\n```"; !strings.Contains(doc, want) {
			t.Errorf("docs/go.md lacks the marked code:\n%s", want)
		}
	}
	var out []string
	for _, p := range regexp.MustCompile(`(?s)// Output:\n(.*?)\n}`).FindAllStringSubmatch(src, -1) {
		for _, l := range strings.Split(p[1], "\n") {
			out = append(out, strings.TrimPrefix(strings.TrimSpace(l), "// "))
		}
	}
	_, after, _ := strings.Cut(doc, "<!-- expected output of go/example_test.go -->\n```text\n")
	block, _, _ := strings.Cut(after, "\n```")
	got := strings.Split(block, "\n")
	// The document lists the output of the two marked examples only.
	marked := slices.Concat(out[:1], out[len(out)-2:])
	for i, l := range marked {
		if i >= len(got) || got[i] != l {
			t.Errorf("output line %d differs: want %q in docs/go.md", i+1, l)
		}
	}
	if len(got) != len(marked) {
		t.Errorf("docs/go.md output has %d lines, want %d", len(got), len(marked))
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := docsRead(t, repoPath(t, "docs/go.md"))
	src := docsRead(t, "rocket_shifting_test.go")
	_, list, _ := strings.Cut(src, "ports := map[string]any{")
	list, _, _ = strings.Cut(list, "\n\t}")
	names := regexp.MustCompile(`"[a-z_0-9]+": ([A-Za-z0-9]+)\[float64\]|"[a-z_0-9]+": ([A-Za-z0-9]+),`).FindAllStringSubmatch(list, -1)
	if len(names) != 40 {
		t.Fatalf("want 40 functions, got %d", len(names))
	}
	for _, m := range names {
		name := m[1] + m[2]
		if !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("docs/go.md does not name %s", name)
		}
	}
}
