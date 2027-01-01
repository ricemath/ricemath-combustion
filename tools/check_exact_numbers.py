# Exact numbers use integer fractions; cited marks measured values, exact-ok marks limits or tables.
"""Check scoped Rust decimal literals using exact rational arithmetic, without dependencies."""

from __future__ import annotations

import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RAW = re.compile(r'(?:br|cr|r)(?P<hashes>\#*)"')
QUOTED = re.compile(r'"(?:\\[\s\S]|[^"\\])*"')
CHAR = re.compile(r"'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])'")
NUMBER = re.compile(
    r"0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[iu](?:8|16|32|64|128|size))?"
    r"|[0-9][0-9_]*(?:\.(?![.a-zA-Z_])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9_]+)?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size))?"
)
TOKEN = re.compile(r"[a-zA-Z_][a-zA-Z_0-9]*|" + NUMBER.pattern + r"|\.\.|[^\s]")
MARK = re.compile(r"^(cited|exact-ok)(-begin|-end)?(?::(.*))?$")


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth = 1
    position = start + 2
    while position < len(text) and depth:
        pair = text[position : position + 2]
        if pair == "/*":
            depth += 1
            position += 2
        elif pair == "*/":
            depth -= 1
            position += 2
        else:
            position += 1
    return position


def hidden_end(text: str, start: int) -> int:
    """Return the end of a comment, string or character, or the unchanged offset."""
    if text.startswith("//", start):
        end = text.find("\n", start)
        return len(text) if end < 0 else end
    if text.startswith("/*", start):
        return block_end(text, start)
    if match := RAW.match(text, start):
        closing = '"' + match.group("hashes")
        end = text.find(closing, match.end())
        return len(text) if end < 0 else end + len(closing)
    for pattern in (QUOTED, CHAR):
        if match := pattern.match(text, start):
            return match.end()
    return start


def rust_code(text: str) -> tuple[str, dict[int, str]]:
    """Mask non-code with spaces, retaining line numbers and real line comments."""
    masked: list[str] = []
    comments: dict[int, str] = {}
    position = 0
    line = 1
    while position < len(text):
        end = hidden_end(text, position)
        if end > position:
            hidden = text[position:end]
            if hidden.startswith("//"):
                comments[line] = hidden[2:].strip()
            masked.append(re.sub(r"[^\n]", " ", hidden))
            line += hidden.count("\n")
            position = end
        elif match := re.match(r"[a-zA-Z_][a-zA-Z_0-9]*", text[position:]):
            # Consume identifiers whole so their suffix cannot start a raw string.
            masked.append(match.group())
            position += len(match.group())
        else:
            masked.append(text[position])
            line += text[position] == "\n"
            position += 1
    return "".join(masked), comments


def decimal_literals(code: str, previous: str) -> tuple[list[str], str]:
    """Extract decimal tokens, excluding base integers, tuple fields and ranges."""
    literals: list[str] = []
    for match in TOKEN.finditer(code):
        token = match.group()
        if token[0].isdigit() and previous != "." and not token.startswith(("0x", "0o", "0b")):
            value = re.sub(r"_?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size))$", "", token)
            if any(char in value for char in ".eE") or token.endswith(("f32", "f64")):
                literals.append(token)
        previous = token
    return literals, previous


def is_exact(literal: str) -> bool:
    """Test whether the exact decimal rational has a power-of-two denominator."""
    value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def line_mark(comment: str, active: set[str]) -> tuple[bool, bool]:
    """Update block marks and return (line exemption, malformed mark)."""
    match = MARK.fullmatch(comment)
    if not match:
        return False, False
    kind, action, reason = match.groups()
    if action == "-end":
        active.discard(kind)
        return False, False
    if not reason or not reason.strip():
        return False, True
    if action == "-begin":
        active.add(kind)
    return True, False


def check_text(text: str, name: str) -> list[str]:
    """Return diagnostics for decimal literals and malformed marks in Rust text."""
    code, comments = rust_code(text)
    errors: list[str] = []
    active: set[str] = set()
    previous = ""
    for line, source in enumerate(code.splitlines(), 1):
        if source.strip() == "#[cfg(test)]":
            break
        literals, previous = decimal_literals(source, previous)
        exempt, malformed = line_mark(comments.get(line, ""), active)
        if malformed:
            errors.append(f"{name}:{line}: mark requires text after the colon")
        if active or exempt:
            continue
        errors.extend(
            f"{name}:{line}: literal {literal} is not exact; use a fraction or mark"
            for literal in literals
            if not is_exact(literal)
        )
    return errors


def self_test() -> None:
    """Exercise every specified accepted and rejected Rust form in memory."""
    passing = (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000",
        "3usize + 2_isize + 1_u128 + 0xFE_u64 + 0o7_i16 + 0b1u8",
        "pair.\n0.1 + pair./* 0.1 */1.0; 1..=2; 1.foo(); 2_f64",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.1 */ */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; '\\n'; '\\u{30}'; b'x'; br##\"0.3\"##",
    )
    failing = (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: source\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: formula\n0.1\n// exact-ok-end\n0.1",
        '"#[cfg(test)]"; 0.1',
        "/*\n#[cfg(test)]\n*/\n0.1",
    )
    for source in passing:
        if errors := check_text(source, "self.rs"):
            raise AssertionError((source, errors))
    for source in failing:
        if not check_text(source, "self.rs"):
            raise AssertionError(source)
    expected = "self.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if check_text("\n0.3333333333333333", "self.rs") != [expected]:
        raise AssertionError(expected)
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Check each path listed relative to the repository root; reject missing files."""
    errors: list[str] = []
    for name in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = root / name
        if not path.is_file():
            errors.append(f"{name}: not a file")
            continue
        errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run the in-memory tests or validate the configured scope."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if sys.argv[1:]:
        print("usage: check_exact_numbers.py [--self-test]", file=sys.stderr)
        return 1
    try:
        errors = check_scope(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
