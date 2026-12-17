# COMBUST-REFACTORY-17-FALLOFF-TEST-FALLOFF

Clear four gocritic sloppyReassign sites in go/falloff.go by using `err :=` in the if-init checks, and fix ruff I001 import order in python/tests/test_falloff.py. Behaviour and public signatures stay the same. Arithmetic is untouched.

Next: edit those two files, then run ruff, gofmt, go vet, golangci-lint, and go test. The ruff baseline has no pair for this file; baseline.txt has no count for these two paths.
