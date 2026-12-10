package combustion

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoPath returns the path of rel (a path from the repository root, the parent of go/).
// A missing path is a fault when RICEMATH_REPO_TESTS is 1, and a skip otherwise.
func repoPath(t testing.TB, rel string) string {
	t.Helper()
	path := filepath.Join("..", filepath.FromSlash(rel))
	if _, err := os.Stat(path); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: not found (RICEMATH_REPO_TESTS=1)", rel)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}

// repoFile returns the bytes of the file rel of the repository.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatalf("%s: %v", rel, err)
	}
	return data
}

// repoDir returns the folder rel of the repository as a file system.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}
