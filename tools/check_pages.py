"""Check the user pages. Standard library only. Run `--self-test` to test the checker."""

import re
import sys
from pathlib import Path

B = "https://github.com/ricemath/ricemath-combustion/blob/main/"
LANGUAGES = "**Languages:** " + " | ".join(
    [
        f"[Rust]({B}README.md)",
        f"[Go]({B}go/README.md)",
        f"[Python]({B}python/README.md)",
        f"[JavaScript and TypeScript]({B}wasm/js/README.md)",
        f"[C]({B}docs/c-api.md)",
        f"[R]({B}r/README.md)",
        f"[Perl]({B}docs/perl.md)",
        f"[Java]({B}java/README.md)",
        f"[Ada]({B}docs/ada.md)",
        f"[Kotlin]({B}kotlin/README.md)",
        f"[Fortran]({B}fortran/README.md)",
        f"[COBOL]({B}cobol/README.md)",
        f"[MATLAB and Octave]({B}docs/matlab.md)",
        f"[C# and .NET]({B}csharp/README.md)",
        f"[Excel]({B}docs/excel.md)",
        f"[PHP]({B}php/README.md)",
        f"[Swift]({B}swift/README.md)",
        f"[Visual Basic]({B}vb/README.md)",
    ]
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({B}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({B}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
_BAN = "factory-progress|dev-0|PLAN.md|mutants|lint standard|fixture|route O|route X"
BANNED = [*_BAN.split("|"), "not yet published", "names no overlap"]
_PG = ("README.md python/README.md wasm/js/README.md go/README.md java/README.md r/README.md "
       "fortran/README.md cobol/README.md csharp/README.md kotlin/README.md php/README.md "
       "swift/README.md vb/README.md")
PAGES = [*_PG.split(), "docs/*.md", "docs/pages/*.md", "docs/guide/numbers-with-an-uncertainty.md"]
FUNCTIONS = "docs/pages/functions.md"
# These pages must name every function of docs/pages/functions.md, in a section or on the
# "Not in this language" line.
STRICT_PAGES = ("csharp/README.md", "cobol/README.md")
# These pages list the functions in a table; the full text is on the page of csharp/README.md.
TABLE_PAGES = ("vb/README.md",)
PREP = "<!-- package: in preparation -->"
NO_RELEASE_NOTES = ("functions.md", "under-construction.md", "numbers-with-an-uncertainty.md")


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def root_functions(lib_text: str, generated: Path | None = None) -> set[str]:
    """Return the function names that src/lib.rs re-exports at the crate root."""
    names = set()
    for block in re.findall(r"pub use [^;]*;", lib_text):
        for word in re.findall(r"[a-z][a-z_0-9]*", block.split("::", 1)[-1]):
            if "_" in word or word.startswith(("equil", "rocket")):
                names.add(word)
    if generated is None:
        generated = Path(__file__).resolve().parents[1] / "src/generated"
    # Generated forms share their plain function's documentation and language coverage.
    for path in generated.glob("*.rs"):
        names.difference_update(
            re.findall(r"^pub fn (\w+)\s*[(<]", path.read_text(encoding="utf-8"), re.MULTILINE)
        )
    return names


def sections(text: str) -> dict[str, str | None]:
    """Map each `###` header to its In plain words paragraph (or None)."""
    out = {}
    for m in re.finditer(r"^### (.+?)\s*$(.*?)(?=^#{1,3} |\Z)", text, re.MULTILINE | re.DOTALL):
        p = re.search(r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n\s*\n|\Z)", m.group(2), re.DOTALL)
        out[m.group(1).strip("` ")] = p.group(1).strip() if p else None
    return out


def check_functions(text: str, names: set[str]) -> list[str]:
    """Check that each name has a header and an In plain words paragraph."""
    have = {norm(k): v for k, v in sections(text).items()}
    errs = []
    for n in sorted(names):
        if norm(n) not in have:
            errs.append(f"no ### header for function {n}")
        elif not have[norm(n)]:
            errs.append(f"no 'In plain words' paragraph for function {n}")
    return errs


def check_functions_in_page(
    body: str, text: str, fns: dict[str, str | None], names: set[str], *, table: bool = False
) -> list[str]:
    """Check the paragraphs and the omissions of the functions that a page documents."""
    known = {norm(k): v for k, v in fns.items()}
    skip: set[str] = set()
    for m in re.finditer(r"^Not in this language:\s*(.+)$", text, re.MULTILINE):
        skip |= {norm(x) for x in re.findall(r"[A-Za-z_0-9:]+", m.group(1))}
    errs = []
    seen = set()
    if table:
        # A page of this kind has one table line for each function: | `Name` | text |
        seen.update(norm(n) for n in re.findall(r"^\| `(\w+)` \|", body, re.MULTILINE))
    for name, para in sections(body).items():
        key = norm(name)
        if key.startswith("new") and key[3:] in known:
            key = key[3:]
        if key in known:
            seen.add(key)
            if para != known[key]:
                errs.append(f"the 'In plain words' paragraph of {name} differs from functions.md")
    errs += [
        f"function {n} is left out without a 'Not in this language' line"
        for n in sorted(names)
        if norm(n) not in seen and norm(n) not in skip
    ]
    return errs


def check_page(path: str, text: str, fns: dict[str, str | None], names: set[str]) -> list[str]:
    """Return the faults of one page; a page without the user-page line has none."""
    if MARK not in text:
        return []
    errs = []
    if LANGUAGES not in text:
        errs.append("the Languages line is missing")
    if FOOTER not in text:
        errs.append("the footer text is missing")
    base = path.rsplit("/", 1)[-1]
    if base not in NO_RELEASE_NOTES and not re.search(r"^## Release notes\s*$", text, re.MULTILINE):
        errs.append("the '## Release notes' header is missing")
    body = re.split(r"^## Technical notes\s*$", text, flags=re.MULTILINE)[0]
    errs += [f"banned text '{w}'" for w in BANNED if w in body]
    if base not in NO_RELEASE_NOTES and PREP not in body:
        errs += check_functions_in_page(body, text, fns, names, table=path in TABLE_PAGES)
    return errs


def check_strict(text: str, fns: dict[str, str | None]) -> list[str]:
    """Check that a page has a section or a 'Not in this language' name for each function."""
    body = re.split(r"^## Technical notes\s*$", text, flags=re.MULTILINE)[0]
    return check_functions_in_page(body, text, fns, set(fns))


def run() -> list[str]:
    """Check the files of the repository and return the faults."""
    try:
        lib = Path("src/lib.rs").read_text(encoding="utf-8")
        text = Path(FUNCTIONS).read_text(encoding="utf-8")
    except OSError as e:
        return [f"{e.filename}: cannot read"]
    names = root_functions(lib)
    errs = [f"{FUNCTIONS}: {e}" for e in check_functions(text, names)]
    fns = sections(text)
    paths = sorted({str(q) for pat in PAGES for q in Path().glob(pat)})
    found = False
    for p in paths:
        t = Path(p).read_text(encoding="utf-8")
        found = found or MARK in t
        strict = p in STRICT_PAGES
        errs += [f"{p}: {e}" for e in check_page(p, t, fns, set(fns) if strict else names)]
        if strict and MARK not in t:
            errs += [f"{p}: {e}" for e in check_strict(t, fns)]
    if not found:
        errs.append("no page has the user-page line")
    return errs


def self_test() -> None:
    """Test each fault case."""
    good = f"# x\n\n## Release notes\n\nNew.\n\n{LANGUAGES}\n\n{FOOTER}\n"
    fns: dict[str, str | None] = {"rafter_length": "Tells you a length."}
    names = {"rafter_length"}
    sec = "### RafterLength\n\n**In plain words:** Tells you a length.\n\n**Inputs:** x\n"
    ok = good.replace("New.", sec)
    assert not check_page("a/README.md", ok, fns, names)
    cases = {
        "Languages": ok.replace(LANGUAGES, ""),
        "footer": ok.replace(FOOTER, MARK),
        "Release notes": ok.replace("## Release notes", "## Other"),
        "banned": ok + "\nSee PLAN.md\n",
        "left out": good,
        "differs": ok.replace("Tells you a length.", "Tells you more."),
    }
    for want, page in cases.items():
        got = check_page("a/README.md", page, fns, names)
        assert any(want in e for e in got), (want, got)
    two = names | {"other_fn"}
    assert any("left out" in e for e in check_page("a/README.md", ok, fns, two))
    skipped = ok + "\nNot in this language: other_fn\n"
    assert not check_page("a/README.md", skipped, fns, two)
    assert not check_page("a/under-construction.md", good, fns, names)
    prep = good.replace("# x\n", f"# x\n\n{PREP}\n")
    assert not check_page("kotlin/README.md", prep, fns, names)
    assert any("left out" in e for e in check_page("kotlin/README.md", good, fns, names))
    omitted = good + "\nNot in this language: rafter_length\n"
    assert not check_page("a/README.md", omitted, fns, names)
    tech = ok + "\n## Technical notes\n\nPLAN.md\n"
    assert not check_page("a/README.md", tech, fns, names)
    other = ok.replace("## Release notes", "## Other")
    assert not check_page("a/functions.md", other, fns, names)
    lib = "pub use a::{rafter_length, Foo};\npub use b::solve_dense;\npub use equilibrium_hs::x;"
    assert root_functions(lib) == {"rafter_length", "solve_dense"}
    assert any("no ###" in e for e in check_functions("x", names))
    assert any("In plain" in e for e in check_functions("### rafter_length\n\nx\n", names))
    strict_fns: dict[str, str | None] = {"a_fn": "Does a.", "Nasa7::new": "Makes a."}
    page = "### AFn\n\n**In plain words:** Does a.\n"
    assert any("Nasa7::new" in e for e in check_strict(page, strict_fns))
    assert not check_strict(page + "\nNot in this language: `Nasa7::new`.\n", strict_fns)
    assert any("differs" in e for e in check_strict(page.replace("Does", "Did"), strict_fns))
    assert any("a_fn" in e for e in check_strict("x\n", {"a_fn": "Does a."}))
    print("self-test ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        sys.exit(0)
    problems = run()
    for e in problems:
        print("check_pages:", e)
    if problems:
        sys.exit(1)
    print("check_pages: ok")
