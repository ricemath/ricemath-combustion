package combustion

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

var licenceNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that each licence file is in the module folder and not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceNames {
		data, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: file is empty", name)
		}
	}
}

// TestLicenceFilesMatchRoot checks that each copy equals the file in the repository root.
func TestLicenceFilesMatchRoot(t *testing.T) {
	for _, name := range licenceNames {
		t.Run(name, func(t *testing.T) {
			root := repoFile(t, name)
			copyData, err := fs.ReadFile(os.DirFS("."), name)
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			if !bytes.Equal(root, copyData) {
				t.Fatalf("%s: go/%s differs from the root file", name, name)
			}
		})
	}
}
