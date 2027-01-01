#!/bin/sh
set -eu

bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

bad=0
for entry in "kotlin:kotlinc" "php:php" "swift:swift" "vb:dotnet"; do
  script=${entry%%:*}
  tool=${entry#*:}
  output="$PWD/target/language-gate-tools/$script.out"
  status=0
  PATH="$bin" /bin/bash "$PWD/$script/gate.sh" >"$output" 2>&1 || status=$?
  if [ "$status" -ne 1 ] || ! grep -Fx "MISSING TOOL: $tool" "$output" >/dev/null 2>&1; then
    printf 'Language gate tool check failed for %s (status %s)\n' "$script" "$status" >&2
    cat "$output" >&2
    bad=1
  fi
  if grep -E 'S[K]IPPED' "$PWD/$script/gate.sh" >/dev/null 2>&1; then
    printf 'Language gate script still contains a skipped check: %s/gate.sh\n' "$script" >&2
    bad=1
  fi
done

if [ "$bad" -ne 0 ]; then
  exit 1
fi
printf 'Language gate scripts stop when their tool is missing\n'
