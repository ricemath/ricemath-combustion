"""Check public `pub fn` rustdoc sections using only the standard library.

Run with `python3 -I tools/lint/check_fn_docs.py [repository-root]`.
Restricted visibility and trait methods without `pub` are outside this check.
"""

from __future__ import annotations

import pathlib
import re
import sys
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterable

TOKENS = re.compile(
    r'(?://[^\n]*|/\*|(?:br|r)(?P<hashes>\#*)"[\s\S]*?"(?P=hashes)'
    r'|b?"(?:\\[\s\S]|[^"\\])*"|b?\'(?:\\.|[^\'\\\n])\')',
)
BLOCK = re.compile(r"/\*|\*/")
FUNCTION = re.compile(
    r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)\b",
)
RESULT = re.compile(r"->\s*(?:(?:::)?(?:\w+\s*::\s*)*)Result\b")


def code_only(source: str) -> str:
    """Mask comments and string literals, preserving line numbers and offsets."""
    parts = []
    cursor = 0
    for token in TOKENS.finditer(source):
        start, end = token.span()
        if start < cursor:
            continue
        if token.group() == "/*":
            depth = 1
            for delimiter in BLOCK.finditer(source, end):
                depth += 1 if delimiter.group() == "/*" else -1
                if depth == 0:
                    end = delimiter.end()
                    break
            else:
                end = len(source)
        parts.extend((source[cursor:start], re.sub(r"[^\n]", " ", source[start:end])))
        cursor = end
    parts.append(source[cursor:])
    return "".join(parts)


def doc_sections(source: str, code: str, start: int) -> set[str]:
    """Read the attached line-doc block through any intervening attributes."""
    original = source[:start].splitlines()
    masked = code[:start].splitlines()
    docs = []
    brackets = 0
    for line, clean in reversed(list(zip(original, masked, strict=True))):
        text = line.strip()
        if brackets or clean.rstrip().endswith("]"):
            brackets += clean.count("]") - clean.count("[")
        elif text.startswith("///") and not text.startswith("////"):
            docs.append(text[3:].strip())
        elif text and (clean.strip() or not text.startswith("#[")):
            break
    return headings(reversed(docs))


def headings(lines: Iterable[str]) -> set[str]:
    """Return required section headings outside fenced code examples."""
    sections = set()
    fence = ""
    for text in lines:
        if text.startswith(("```", "~~~")):
            marker = text[:3]
            if not fence:
                fence = marker
            elif marker == fence:
                fence = ""
        elif not fence and text in ("# Usage", "# Examples", "# See also", "# Errors"):
            sections.add(text)
    return sections


def returns_result(signature: str) -> bool:
    """Distinguish the function return from Result in bounds or callback arguments."""
    angles = 0
    parens = 0
    for index, char in enumerate(signature):
        if char == "<":
            angles += 1
        elif char == ">" and index and signature[index - 1] != "-":
            angles -= 1
        elif not angles and char == "(":
            parens += 1
        elif not angles and char == ")":
            parens -= 1
            if parens == 0:
                return RESULT.match(signature[index + 1:].lstrip()) is not None
    return False


def check_source(source: str, name: str) -> list[str]:
    """Return location and missing-section diagnostics for public functions."""
    code = code_only(source)
    faults = []
    for function in FUNCTION.finditer(code):
        end = re.search(r"[;{]", code[function.end():])
        signature = code[function.end():function.end() + end.start()] if end else ""
        required = ["# Usage", "# Examples", "# See also"]
        if returns_result(signature):
            required.append("# Errors")
        sections = doc_sections(source, code, function.start())
        missing = [section for section in required if section not in sections]
        if missing:
            line = source.count("\n", 0, function.start()) + 1
            faults.append(f"{name}:{line}: {function.group(1)}: missing {', '.join(missing)}")
    return faults


def main() -> None:
    """Check src/**/*.rs and exit 1 when any public function lacks a section."""
    root = (
        pathlib.Path(sys.argv[1]) if len(sys.argv) == 2
        else pathlib.Path(__file__).resolve().parents[2]
    )
    paths = sorted((root / "src").rglob("*.rs"))
    if not paths:
        print(f"check_fn_docs: {root / 'src'}: no Rust source files")
        sys.exit(1)
    faults = []
    for path in paths:
        source = path.read_text(encoding="utf-8")
        faults.extend(check_source(source, path.relative_to(root).as_posix()))
    for fault in faults:
        print(fault)
    if faults:
        sys.exit(1)
    print(f"check_fn_docs: public function sections present ({len(paths)} source files)")


if __name__ == "__main__":
    main()
