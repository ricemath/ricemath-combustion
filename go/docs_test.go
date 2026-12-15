package combustion

import (
	"io/fs"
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
	out := make([]string, 0, 4)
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

// docsLinks returns the targets of the Markdown links in a text.
func docsLinks(text string) []string {
	out := make([]string, 0, 4)
	for _, m := range regexp.MustCompile(`\]\(([^)\s]+)\)`).FindAllStringSubmatch(text, -1) {
		out = append(out, m[1])
	}
	return out
}

func TestDocsReadmeSectionsInOrder(t *testing.T) {
	text := docsRead(t, "README.md")
	pos := 0
	headings := []string{
		"# combustion, for Go\n", "\n## Install\n", "\n## Quick start\n", "\n## Functions\n", "\n## Errors\n",
		"\n## Number types\n", "\n## Accuracy\n", "\n## Release notes\n", "\n## Help\n", "\n## Technical notes\n",
		"<!-- user-page -->",
	}
	for _, h := range headings {
		i := strings.Index(text[pos:], h)
		if i < 0 {
			t.Fatalf("go/README.md lacks %q after byte %d", strings.TrimSpace(h), pos)
		}
		pos += i + len(h)
	}
}

// TestDocsPageExamples checks that each example of go/README.md is a checked example of
// docs_examples_test.go: the code and the output on the page equal the test, and go test runs the test.
func TestDocsPageExamples(t *testing.T) {
	text, src := docsRead(t, "README.md"), docsRead(t, "docs_examples_test.go")
	parts := regexp.MustCompile(`(?s)func (Example\w+)\(\) \{\n(.*?)\t// Output:\n(.*?)\n}\n`).FindAllStringSubmatch(src, -1)
	if len(parts) < 40 {
		t.Fatalf("want at least 40 page examples, got %d", len(parts))
	}
	for _, p := range parts {
		body := strings.Split(strings.TrimRight(p[2], "\n"), "\n")
		code, wrapped := make([]string, 0, len(body)), make([]string, 0, len(body))
		for _, l := range body {
			code = append(code, strings.TrimPrefix(l, "\t"))
			wrapped = append(wrapped, l)
		}
		lines := strings.Split(p[3], "\n")
		out := make([]string, 0, len(lines))
		for _, l := range lines {
			out = append(out, strings.TrimPrefix(strings.TrimPrefix(strings.TrimSpace(l), "//"), " "))
		}
		after := "\n```\n\nOutput:\n\n```text\n" + strings.Join(out, "\n") + "\n```\n"
		bare := "```go\n" + strings.Join(code, "\n") + after
		inMain := "func main() {\n" + strings.Join(wrapped, "\n") + "\n}\n```\n\nOutput:\n\n```text\n" + strings.Join(out, "\n") + "\n```\n"
		if !strings.Contains(text, bare) && !strings.Contains(text, inMain) {
			t.Errorf("go/README.md lacks the example %s with its output", p[1])
		}
	}
}

func TestDocsLinksResolve(t *testing.T) {
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, link := range docsLinks(docsRead(t, name)) {
			if strings.HasPrefix(link, "https://") || strings.HasPrefix(link, "#") {
				continue
			}
			if strings.Contains(link, "://") || strings.HasPrefix(link, "/") || strings.HasPrefix(link, "..") {
				t.Errorf("%s: link %q is neither relative to go/ nor https", name, link)
				continue
			}
			if _, err := os.Stat(filepath.Clean(strings.SplitN(link, "#", 2)[0])); err != nil {
				t.Errorf("%s: link %q: %v", name, link, err)
			}
		}
	}
}

func TestDocsChangelogTopVersion(t *testing.T) {
	text := docsRead(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("top version of go/CHANGELOG.md is %v, want %q", m, Version)
	}
	if !strings.Contains(text, "go/v"+Version) {
		t.Errorf("go/CHANGELOG.md does not name the tag go/v%s", Version)
	}
}

func TestDocsNoReplaceLine(t *testing.T) {
	// The texts are built in parts so that this file does not name them.
	module := "ricemath.com/" + "combustion"
	old := "github.com/ricemath/" + "ricemath-combustion-rust/go"
	fsys := os.DirFS(".")
	err := fs.WalkDir(fsys, ".", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		data, rerr := fs.ReadFile(fsys, path)
		if rerr != nil {
			return rerr
		}
		text := string(data)
		if strings.Contains(text, old) {
			t.Errorf("%s names %s", path, old)
		}
		for _, l := range strings.Split(text, "\n") {
			if strings.HasPrefix(strings.TrimSpace(l), "replace ") && strings.Contains(l, module) {
				t.Errorf("%s has a replace line: %s", path, l)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
