#!/usr/bin/env python3
"""Check the user pages. Standard library only. Run `--self-test` to test the checker."""
import glob
import re
import sys

B = "https://github.com/ricemath/ricemath-combustion/blob/main/"
UC = B + "docs/pages/under-construction.md#"
LANGUAGES = (
    "**Languages:** "
    + " | ".join(
        [
            f"[Rust]({B}README.md)",
            f"[Go]({B}go/README.md)",
            f"[Python]({B}python/README.md)",
            f"[JavaScript and TypeScript]({B}wasm/js/README.md)",
            f"[C]({B}docs/c-api.md)",
            f"[R (under construction)]({UC}r)",
            f"[Perl]({B}docs/perl.md)",
            f"[Java (under construction)]({UC}java)",
            f"[Ada (under construction)]({UC}ada)",
            f"[Kotlin (under construction)]({UC}kotlin)",
            f"[Fortran (under construction)]({UC}fortran)",
            f"[MATLAB and Octave]({B}docs/matlab.md)",
            f"[C# and .NET (under construction)]({UC}csharp)",
            f"[Excel]({B}docs/excel.md)",
            f"[PHP (under construction)]({UC}php)",
            f"[Swift (under construction)]({UC}swift)",
            f"[Visual Basic (under construction)]({UC}vb)",
        ]
    )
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
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md",
         "docs/*.md", "docs/pages/*.md"]
FUNCTIONS = "docs/pages/functions.md"
NO_RELEASE_NOTES = ("functions.md", "under-construction.md")


def norm(name):
    return name.replace("_", "").lower()


def root_functions(lib_text):
    names = set()
    for block in re.findall(r"pub use [^;]*;", lib_text):
        for word in re.findall(r"[A-Za-z_][A-Za-z_0-9]*", block):
            if re.fullmatch(r"[a-z][a-z_0-9]*", word) and word not in ("pub", "use", "crate"):
                if "_" in word or word.startswith(("equil", "rocket")):
                    names.add(word)
    return names


def sections(text):
    """Map each `###` header to its In plain words paragraph (or None)."""
    out = {}
    for m in re.finditer(r"^### (.+?)\s*$(.*?)(?=^#{1,3} |\Z)", text, re.M | re.S):
        p = re.search(r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n\s*\n|\Z)", m.group(2), re.S)
        out[m.group(1).strip("` ")] = p.group(1).strip() if p else None
    return out


def strip_technical(text):
    return re.split(r"^## Technical notes\s*$", text, flags=re.M)[0]


def check_functions(text, names):
    errs = []
    secs = sections(text)
    have = {norm(k): v for k, v in secs.items()}
    for n in sorted(names):
        if norm(n) not in have:
            errs.append(f"no ### header for function {n}")
        elif not have[norm(n)]:
            errs.append(f"no 'In plain words' paragraph for function {n}")
    return errs


def check_page(path, text, fn_sections):
    if MARK not in text:
        return []
    errs = []
    if LANGUAGES not in text:
        errs.append("the Languages line is missing")
    if FOOTER not in text:
        errs.append("the footer text is missing")
    base = path.rsplit("/", 1)[-1]
    if base not in NO_RELEASE_NOTES and not re.search(r"^## Release notes\s*$", text, re.M):
        errs.append("the '## Release notes' header is missing")
    body = strip_technical(text)
    for word in BANNED:
        if word in body:
            errs.append(f"banned text '{word}'")
    if base == "functions.md":
        return errs
    known = {norm(k): v for k, v in fn_sections.items()}
    skip = set()
    for m in re.finditer(r"^Not in this language:\s*(.+)$", text, re.M):
        skip |= {norm(x) for x in re.findall(r"[A-Za-z_0-9]+", m.group(1))}
    seen = set()
    for name, para in sections(body).items():
        key = norm(name)
        if key.startswith("new") and key[3:] in known:
            key = key[3:]
        if key not in known:
            continue
        seen.add(key)
        if para != known[key]:
            errs.append(f"the 'In plain words' paragraph of {name} differs from functions.md")
    return errs


def run():
    errs = []
    try:
        lib = open("src/lib.rs", encoding="utf-8").read()
        text = open(FUNCTIONS, encoding="utf-8").read()
    except OSError as e:
        return [f"{e.filename}: cannot read"]
    names = root_functions(lib)
    errs += [f"{FUNCTIONS}: {e}" for e in check_functions(text, names)]
    fn_sections = sections(text)
    paths = sorted({p for pat in PAGES for p in glob.glob(pat)})
    for p in paths:
        t = open(p, encoding="utf-8").read()
        errs += [f"{p}: {e}" for e in check_page(p, t, fn_sections)]
    if not any(MARK in open(p, encoding="utf-8").read() for p in paths):
        errs.append("no page has the user-page line")
    return errs


def self_test():
    good = f"# x\n\n## Release notes\n\nNew.\n\n{LANGUAGES}\n\n{FOOTER}\n"
    fns = {"rafter_length": "Tells you a length."}
    sec = "### RafterLength\n\n**In plain words:** Tells you a length.\n\n**Inputs:** x\n"
    ok = good.replace("New.", sec)
    assert check_page("a/README.md", ok, fns) == []
    assert check_page("a/README.md", "no mark", fns) == []
    cases = {
        "Languages": ok.replace(LANGUAGES, ""),
        "footer": ok.replace(FOOTER, MARK),
        "Release notes": ok.replace("## Release notes", "## Other"),
        "banned": ok + "\nSee PLAN.md\n",
        "differs": ok.replace("Tells you a length.", "Tells you more."),
    }
    for want, page in cases.items():
        got = check_page("a/README.md", page, fns)
        assert any(want in e for e in got), (want, got)
    assert check_page("a/README.md", ok + "\n## Technical notes\n\nPLAN.md\n", fns) == []
    assert check_page("a/functions.md", ok.replace("## Release notes", "## Other"), fns) == []
    lib = "pub use a::{rafter_length, Foo};\npub use b::solve_dense;"
    assert root_functions(lib) == {"rafter_length", "solve_dense"}
    assert check_functions(sec, {"rafter_length"}) == []
    assert any("no ###" in e for e in check_functions("x", {"rafter_length"}))
    assert any("In plain" in e for e in check_functions("### rafter_length\n\nx\n", {"rafter_length"}))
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
