#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "usage: tools/python/build_sdist.sh OUT_FOLDER" >&2
  exit 2
fi

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
out_folder="$1"
if [[ "$out_folder" != /* ]]; then
  out_folder="$PWD/$out_folder"
fi

saved="$(mktemp -d "${TMPDIR:-/tmp}/combust-sdist-licences.XXXXXX")"
restore_licences() {
  local status=$?
  local name
  trap - EXIT
  for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
    if [[ -f "$saved/$name" ]]; then
      mv "$saved/$name" "$root/python/$name"
    fi
  done
  rmdir "$saved"
  exit "$status"
}
trap restore_licences EXIT

for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [[ -f "$root/python/$name" ]]; then
    mv "$root/python/$name" "$saved/$name"
  fi
done

(cd "$root/python" && "${MATURIN:-maturin}" sdist --out "$out_folder")
