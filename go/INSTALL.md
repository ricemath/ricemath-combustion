# Install combustion for Go

## Requirements

- Go 1.24 or later (the `go` line of [go.mod](go.mod)).
- No C compiler. The package is pure Go.

## Install

Get the latest version:

```sh
go get ricemath.com/combustion@latest
```

Or get a fixed version:

```sh
go get ricemath.com/combustion@v0.1.1
```

Import the package:

```go
import "ricemath.com/combustion"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/combustion"
)

func main() { fmt.Println(combustion.Version) }
```

Run it with `go run .`. It prints the version.

## Direct access

With `GOPROXY=direct`, use Go 1.25 or later. The go-import page of ricemath.com names the `go/` folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` in your module. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-combustion
cd ricemath-combustion/go
go test ./...
```

Some tests run only in a clone. They read files outside `go/`.

## For maintainers

The folder `go/cgo` holds no package today. If a cgo package is added, it uses the build tag `ricemath_capi`.
