XLL_CC=x86_64-w64-mingw32-gcc
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c -- --target=x86_64-w64-mingw32 $XLL_FLAGS -isystem "$(dirname "$(command -v $XLL_CC)")/../x86_64-w64-mingw32/include" 2>&1 | grep -E "error|warning" | cut -c1-260 | head -20
echo tidy-done
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c 2>&1 | head
echo cpp=${PIPESTATUS[0]}
