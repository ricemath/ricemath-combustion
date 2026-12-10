# Contributing to combustion for Go

## The Go code is a port

The behaviour comes from the Rust crate and from `spec/` of this repository. A change starts there. Then change the Go code to match.

## Test

- In `go/`, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for everything. The last line must be `GATE GREEN`.

## Format and lint

`tools/gate.sh` runs these tools in `go/`:

- `gofumpt -l` and `goimports -l`: both print nothing.
- `go vet`.
- `staticcheck`.
- `golangci-lint` with [.golangci.yml](.golangci.yml).

## Fixtures

The files in `go/testdata/fixtures` are copies of `tests/fixtures`. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-combustion/issues.
