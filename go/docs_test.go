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
		"# combustion\n", "\n## Install\n", "\n## Example\n", "\n## Functions\n", "\n## Errors\n",
		"\n## Accuracy\n", "\n## Versions\n", "\n## Documentation\n", "\n## License\n",
	}
	for _, h := range headings {
		i := strings.Index(text[pos:], h)
		if i < 0 {
			t.Fatalf("go/README.md lacks %q after byte %d", strings.TrimSpace(h), pos)
		}
		pos += i + len(h)
	}
}

func TestDocsReadmeHoldsTheExample(t *testing.T) {
	text, src := docsRead(t, "README.md"), docsRead(t, "example_test.go")
	part := regexp.MustCompile(`(?s)// docs:start\n(.*?)// docs:end`).FindStringSubmatch(src)
	if part == nil {
		t.Fatal("example_test.go has no marked part")
	}
	want := make([]string, 0, 8)
	for _, l := range strings.Split(strings.TrimRight(part[1], "\n\t"), "\n") {
		want = append(want, strings.TrimPrefix(l, "\t"))
	}
	_, after, _ := strings.Cut(text, "```go\n")
	code, _, _ := strings.Cut(after, "\n```")
	_, body, ok := strings.Cut(code, "func main() {\n")
	if !ok || !strings.HasPrefix(code, "package main\n") {
		t.Fatal("go/README.md example is not a main program")
	}
	body = strings.TrimSuffix(body, "\n}")
	got := make([]string, 0, 8)
	for _, l := range strings.Split(body, "\n") {
		got = append(got, strings.TrimPrefix(l, "\t"))
	}
	if !slices.Equal(got, want) {
		t.Errorf("go/README.md code differs from the first marked part of example_test.go:\n%s", strings.Join(got, "\n"))
	}
	m := regexp.MustCompile(`(?s)// Output:\n(.*?)\n}`).FindStringSubmatch(src)
	out := make([]string, 0, 4)
	for _, l := range strings.Split(m[1], "\n") {
		out = append(out, strings.TrimPrefix(strings.TrimSpace(l), "// "))
	}
	_, after, _ = strings.Cut(text, "```text\n")
	block, _, _ := strings.Cut(after, "\n```")
	have := strings.Split(block, "\n")
	for i, l := range out {
		if i >= len(have) || have[i] != l {
			t.Errorf("go/README.md output line %d differs: want %q", i+1, l)
		}
	}
	if len(have) != len(out) {
		t.Errorf("go/README.md output has %d lines, want %d", len(have), len(out))
	}
}

func TestDocsLinksResolve(t *testing.T) {
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, link := range docsLinks(docsRead(t, name)) {
			if strings.HasPrefix(link, "https://") {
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
