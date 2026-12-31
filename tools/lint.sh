#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes languages changed relative to shared branches. It builds no library.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin"; do
    PATH="$PATH:$place"
done
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
PATH="$PATH:$JS_TOOLS/node_modules/.bin:$HOME/.local/go/bin:$HOME/go/bin"
export PATH LC_ALL=C.UTF-8 JS_TOOLS
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
OUT=$(mktemp -d) || exit 1
export OUT
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
export COBOL_FORM
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel excel-xll kotlin php swift vb"
step() { printf '\n== %s\n' "$*"; }

changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() {
    folder=$1; shift
    for pattern in "$@"; do
        git ls-files --cached --others --exclude-standard -- "$folder/$pattern"
    done | sort -u
}

lint_capi() {
    bash -euo pipefail <<'LINT_CAPI'
step() { printf '\n== %s\n' "$*"; }
files() { folder=$1; shift; for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u; }
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' | sort)
W="-Wall -Wextra -Wpedantic -Werror"
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
LINT_CAPI
}

lint_wasm() {
    bash -euo pipefail <<'LINT_WASM'
step() { printf '\n== %s\n' "$*"; }
files() { folder=$1; shift; for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u; }
for f in $(files wasm '*.js' '*.mjs'); do node --check "$f" || exit 1; done
if [ -f tools/lint/tsconfig.lint.json ]; then tsc -p tools/lint/tsconfig.lint.json; fi
LINT_WASM
}

lint_go() {
    bash -euo pipefail <<'LINT_GO'
step() { printf '\n== %s\n' "$*"; }
files() { folder=$1; shift; for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u; }
(cd go && go vet ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ./...)
(cd go && golangci-lint run --allow-serial-runners --concurrency 2 ./...)
LINT_GO
}

lint_csharp() {
    bash -euo pipefail <<'LINT_CSHARP'
step() { printf '\n== %s\n' "$*"; }
files() { folder=$1; shift; for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
CS_TESTS=csharp/tests/RiceMath.Combustion.Tests.csproj
# Restore local framework references only; NuGet.config clears all sources.
dotnet restore "$CS_TESTS" --force-evaluate
dotnet format csharp/src/RiceMath.Combustion.csproj --verify-no-changes --no-restore
dotnet format "$CS_TESTS" --verify-no-changes --no-restore
LINT_CSHARP
}

lint_ada() {
    bash -euo pipefail <<'LINT_ADA'
step() { printf '\n== %s\n' "$*"; }
files() { folder=$1; shift; for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u; }
export ADA_BUILD_ROOT="$PWD/target/ada"
mkdir -p "$ADA_BUILD_ROOT"
nice -n 10 gnatformat --check --no-project ada/src/*.ads ada/src/*.adb ada/tests/*.ads ada/tests/*.adb
nice -n 10 gnatcheck -P ada/ricemath_combustion.gpr -U -o "$ADA_BUILD_ROOT/gnatcheck.out" -rules -from="$PWD/ada/gnatcheck.rules"
LINT_ADA
}

lint_perl() {
    bash -euo pipefail <<'LINT_PERL'
step() { printf '\n== %s\n' "$*"; }
files() { folder=$1; shift; for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u; }
step "Perl: perl -c and podchecker (perl/)"
mapfile -t perl_files < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print | sort)
for f in "${perl_files[@]}"; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if ! pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$pod_output"
      exit 1
    fi
    printf '%s\n' "$pod_output"
    if printf '%s\n' "$pod_output" | grep -Eq '^[[:space:]]*\*\*\* (ERROR|WARNING)'; then exit 1; fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perlcritic --profile perl/.perlcriticrc "${perl_files[@]}"
perl -ne '
  if (/\#\#\s*no\s+critic\b/xms &&
      !/\#\#[ ]no[ ]critic[ ]\([A-Za-z]\w*(?:::\w+)+(?:[ ]*,[ ]*[A-Za-z]\w*(?:::\w+)+)*\)[ ]--[ ]\S[^\r\n]*/xms) {
    die "$ARGV:$.: lint exception needs a named policy and -- reason\n";
  }
' "${perl_files[@]}"

step "Perl: perltidy -st shows no change"
for f in "${perl_files[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done
LINT_PERL
}

lint_matlab() {
    bash -euo pipefail <<'LINT_MATLAB'
step() { printf '\n== %s\n' "$*"; }
files() { folder=$1; shift; for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u; }
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
perl -ne '
  if (/mh:ignore_style/ && !/mh:ignore_style\s+--\s+\S/) { die "$ARGV:$.: missing reason\n"; }
  if (/pragma\s+Justify/ && !/Justify\(mh_metric,\s*"[^"]+",\s*"[^"\s][^"]*"\)/) {
    die "$ARGV:$.: missing justification reason\n";
  }
' $(find matlab -name '*.m' | sort)
for tool in mh_style mh_lint mh_metric; do
  if [ "$tool" = mh_metric ]; then "$tool" --ci matlab/; else "$tool" matlab/; fi
done

step "MATLAB: MEX gateway C lint"
MEX_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
MEX_WARN=(-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow
  -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2
  -Wundef -Wnull-dereference -Wdouble-promotion -Wvla)
gcc -std=c99 "${MEX_WARN[@]}" -fanalyzer "${MEX_INC[@]}" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${MEX_WARN[@]}" "${MEX_INC[@]}"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c
LINT_MATLAB
}

lint_excel() {
    bash -euo pipefail <<'LINT_EXCEL'
step() { printf '\n== %s\n' "$*"; }
files() { folder=$1; shift; for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u; }
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'EXCEL_LINT'
from pathlib import Path
import re
for path in sorted(Path('excel').rglob('*')):
    if path.is_file() and path.suffix in {'.ts', '.js', '.mjs'}:
        for line, text in enumerate(path.read_text().splitlines(), 1):
            if 'eslint-disable' in text and not re.fullmatch(
                r'\s*// eslint-disable-next-line [@\w/.-]+(?:,\s*[@\w/.-]+)* -- \S.*', text
            ):
                raise SystemExit(f'{path}:{line}: lint exception needs named rules and -- reason')
EXCEL_LINT
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
LINT_EXCEL
}

lint_excel_xll() {
    bash -euo pipefail <<'LINT_EXCEL_XLL'
step() { printf '\n== %s\n' "$*"; }
files() { folder=$1; shift; for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u; }
XLL_CC=x86_64-w64-mingw32-gcc
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
step "XLL: clang-tidy and cppcheck"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c -- --target=x86_64-w64-mingw32 $XLL_FLAGS -isystem "$(dirname "$(command -v "$XLL_CC")")/../x86_64-w64-mingw32/include"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c
LINT_EXCEL_XLL
}

lint_java() {
    bash -euo pipefail <<'LINT_JAVA'
step() { printf '\n== %s\n' "$*"; }
files() { folder=$1; shift; for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u; }
javac --release 22 -Xlint:all -Werror -d "$OUT/java" java/src/main/java/com/ricemath/combustion/*.java
javac --release 22 -Xlint:all -Werror -cp "$OUT/java" -d "$OUT/java-test" java/src/test/java/*.java
LINT_JAVA
}

lint_r() {
    bash -euo pipefail <<'LINT_R'
step() { printf '\n== %s\n' "$*"; }
files() { folder=$1; shift; for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u; }
Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null
Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
    x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
    x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
LINT_R
}

lint_fortran() {
    bash -euo pipefail <<'LINT_FORTRAN'
step() { printf '\n== %s\n' "$*"; }
files() { folder=$1; shift; for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u; }
todo=$(files fortran 'src/*.f90')
while [ -n "$todo" ]; do
    wait=
    for f in $todo; do
        gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/fortran.txt" || wait="$wait $f"
    done
    [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/fortran.txt" >&2; exit 1; }
    todo=$wait
done
LINT_FORTRAN
}

lint_cobol() {
    bash -euo pipefail <<'LINT_COBOL'
step() { printf '\n== %s\n' "$*"; }
files() { folder=$1; shift; for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u; }
books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
for f in $(files cobol '*.cbl' '*.cob'); do
    cobc -fsyntax-only -Wall $COBOL_FORM $books "$f"
done
LINT_COBOL
}

lint_php() {
    bash -euo pipefail <<'LINT_PHP'
step() { printf '\n== %s\n' "$*"; }
files() { folder=$1; shift; for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u; }
step "php -l"
while IFS= read -r f; do
  php -l "$f" >/dev/null
done < <(find php -name '*.php' | sort)
LINT_PHP
}

lint_kotlin() {
    bash -euo pipefail <<'LINT_KOTLIN'
step() { printf '\n== %s\n' "$*"; }
files() { folder=$1; shift; for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u; }
javac --release 22 -d "$OUT/kotlin-java" java/src/main/java/com/ricemath/combustion/*.java
kotlinc -Werror -jvm-target 22 -cp "$OUT/kotlin-java" -d "$OUT/kotlin" kotlin/src/main/kotlin/com/ricemath/combustion/kotlin/*.kt
LINT_KOTLIN
}

lint_swift() {
    bash -euo pipefail <<'LINT_SWIFT'
step() { printf '\n== %s\n' "$*"; }
files() { folder=$1; shift; for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u; }
for f in $(files swift '*.swift'); do swiftc -frontend -parse -warnings-as-errors "$f"; done
LINT_SWIFT
}

lint_vb() {
    bash -euo pipefail <<'LINT_VB'
step() { printf '\n== %s\n' "$*"; }
files() { folder=$1; shift; for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u; }
DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace vb --folder --verify-no-changes
LINT_VB
}
case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    case "$language" in excel-xll) function_name=excel_xll ;; *) function_name=$language ;; esac
    (lint_"$function_name") >"$OUT/$language.txt" 2>&1 || { cat "$OUT/$language.txt"; echo "lint: $language has findings"; touch "$OUT/red"; }
    echo "lint: $language is done"
done
test ! -e "$OUT/red"
