#!/usr/bin/env bash
# Copies the licence files of the repository root into python/ before maturin builds a wheel.
# maturin gives no error for a missing licence file, so this script stops when one is missing.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [[ ! -f "$root/$name" ]]; then
    echo "stage_licences: ERROR: $root/$name is missing" >&2
    exit 1
  fi
  cp "$root/$name" "$root/python/$name"
done
