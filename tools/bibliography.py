"""Source register of the public functions: --check and --write.

Run as `python3 -I tools/bibliography.py --check` (gate) or `--write` (makes the generated files).
Optional `--root DIR` points at another tree (the tests use a small sample tree).
The form of the register files is explained in docs/bibliography/README.md.
Python standard library only.
"""

from __future__ import annotations

import argparse
import pathlib
import re
import sys
import tomllib
from typing import Any

Reg = dict[str, Any]
Path = pathlib.Path

KINDS = {
    "published",
    "textbook",
    "derived",
    "definition",
    "algorithm",
    "constants",
    "same-as",
}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
README_START = "<!-- bibliography:start -->"
KEYS_NEEDED = ("kind", "authors", "title", "year", "checked")
README_END = "<!-- bibliography:end -->"


def slug(heading: str) -> str:
    """Return the anchor of a markdown heading (GitHub rule)."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def impl_type(line: str) -> str | None:
    """Return the type name of an `impl` line at indent 0, or None."""
    rest = line[4:].lstrip()
    if rest.startswith("<"):
        depth = 0
        for i, ch in enumerate(rest):
            depth += ch == "<"
            depth -= ch == ">"
            if depth == 0:
                rest = rest[i + 1 :].lstrip()
                break
    head = rest.split("{")[0]
    if " for " in head:
        head = head.split(" for ", 1)[1]
    m = re.match(r"([A-Za-z_]\w*)", head.strip())
    return m.group(1) if m else None


def public_functions(root: Path) -> dict[str, tuple[Path, int]]:
    """Map name to (path, line index) for each public function in src/."""
    found = {}
    for path in sorted((root / "src").rglob("*.rs")):
        lines = path.read_text(encoding="utf-8").split("\n")
        current = None
        for i, line in enumerate(lines):
            if line.startswith("#[cfg(test)]"):
                break
            if line.startswith("impl"):
                current = impl_type(line)
            elif line.startswith("}"):
                current = None
            m = re.match(r"pub (?:const )?(?:unsafe )?fn (\w+)", line)
            if m:
                found.setdefault(m.group(1), (path, i))
                continue
            m = re.match(r"    pub (?:const )?(?:unsafe )?fn (\w+)", line)
            if m and current:
                found.setdefault(f"{current}::{m.group(1)}", (path, i))
    return found


def load(root: Path) -> tuple[Reg, Reg, dict[str, str], set[str]]:
    """Read works, functions, gap list and first-gap set."""
    reg = root / "docs" / "bibliography"
    works = tomllib.loads((reg / "works.toml").read_text(encoding="utf-8"))
    funcs = tomllib.loads((reg / "functions.toml").read_text(encoding="utf-8"))
    gaps = {}
    gap_file = root / "docs" / "missing-citations.txt"
    if gap_file.exists():
        for line in gap_file.read_text(encoding="utf-8").splitlines():
            if line.strip():
                name, _, reason = line.partition("\t")
                gaps[name] = reason
    first = set()
    first_file = reg / "first-gaps.txt"
    if first_file.exists():
        first = {
            x.strip()
            for x in first_file.read_text(encoding="utf-8").splitlines()
            if x.strip()
        }
    return works, funcs, gaps, first


def headings(root: Path, method: str) -> bool:
    """Tell if `method` (docs/methods/<module>.md#<anchor>) names an existing heading."""
    file, _, anchor = method.partition("#")
    path = root / file
    if not file.startswith("docs/methods/") or not anchor or not path.exists():
        return False
    fence = False
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith("```"):
            fence = not fence
        elif not fence and line.startswith("#") and slug(line.lstrip("#")) == anchor:
            return True
    return False


def entry_for(name: str, funcs: Reg) -> tuple[str | None, Reg | None]:
    """Find the entry of a name, or its `Type::*` entry."""
    if name in funcs:
        return name, funcs[name]
    if "::" in name:
        star = name.split("::", maxsplit=1)[0] + "::*"
        if star in funcs:
            return star, funcs[star]
    return None, None


def has_locator(r: Reg) -> bool:
    """Tell if a ref has a real locator."""
    return r.get("locator", "missing") not in ("", "missing")


def one_ref_problems(key: str, r: Reg, works: Reg) -> list[str]:
    """Problems of one ref of an entry."""
    w = r.get("work")
    out = []
    if w not in works:
        out.append(f"{key}: ref names work '{w}' that is not in works.toml")
    if r.get("read") not in READS:
        out.append(f"{key}: ref read must be direct, via or none")
    if r.get("role") not in ROLES:
        out.append(f"{key}: ref role must be one of {sorted(ROLES)}")
    if r.get("read") == "via" and r.get("via") not in works:
        out.append(
            f"{key}: ref to '{w}' has read = via; write via = \"<key of the work that was read>\""
        )
    if r.get("read") in ("direct", "via") and not has_locator(r):
        out.append(
            f"{key}: ref to '{w}' is read {r.get('read')}; "
            "write its locator (page, section or equation)"
        )
    return out


def same_as_result(
    ctx: tuple[Path, Reg, Reg], name: str, key: str, e: Reg, seen: tuple[str, ...]
) -> tuple[bool, list[str]]:
    """Return (is complete, problems) for a same-as entry."""
    root, funcs, works = ctx
    of = e.get("of")
    problems = [f"{key}: a same-as entry has no refs"] if e.get("refs") else []
    if not of or entry_for(of, funcs)[1] is None:
        problems.append(
            f"{key}: same-as 'of' must name an entry; write of = \"<plain function>\""
        )
        return False, problems
    if of in seen:
        problems.append(f"{key}: same-as loop at {of}")
        return False, problems
    ok, sub = complete(root, of, funcs, works, (*seen, name))
    return ok, problems + sub


def complete(
    root: Path, name: str, funcs: Reg, works: Reg, seen: tuple[str, ...] = ()
) -> tuple[bool, list[str]]:
    """Return (is complete, problems) for one function entry."""
    key, e = entry_for(name, funcs)
    if key is None or e is None:
        return False, []
    kind = e.get("kind")
    if kind not in KINDS:
        return False, [f"{key}: kind '{kind}' is not one of {sorted(KINDS)}"]
    if kind == "same-as":
        return same_as_result((root, funcs, works), name, key, e, seen)
    method = e.get("method")
    if not method or not headings(root, method):
        return False, [
            f"{key}: method heading missing; write the section '{method}' in docs/methods/"
        ]
    refs = e.get("refs", [])
    problems = [p for r in refs for p in one_ref_problems(key, r, works)]
    if problems:
        return False, problems
    sourced = any(r.get("read") in ("direct", "via") and has_locator(r) for r in refs)
    return kind in ("definition", "derived") or sourced, []


def read_state_words(rank_set: set[str]) -> str:
    """Give the read state in plain words."""
    if "direct" in rank_set:
        return "read directly by the authors"
    if "via" in rank_set:
        return "not read itself; read through another work"
    return "not read; the work is only named"


def fmt_ref(r: Reg, works: Reg) -> str:
    """Format one ref for a rustdoc line."""
    w = works[r["work"]]
    where = r.get("locator", "missing")
    who = w["authors"][0] if w.get("authors") else r["work"]
    return f"{who} ({w.get('year', 'n.d.')}), {where}; read: {r['read']}"


def make_bib(works: Reg) -> str:
    """Make the text of works.bib."""
    out = []
    types = {"paper": "article", "book": "book", "report": "techreport"}
    for key in sorted(works):
        w = works[key]
        out.extend(
            (
                f"@{types.get(w['kind'], 'misc')}{{{key},",
                "  author = {" + " and ".join(w["authors"]) + "},",
            )
        )
        out.extend(
            (
                "  title = {" + str(w["title"]) + "},",
                "  year = {" + str(w["year"]) + "},",
            )
        )
        for field, name in (
            ("container", "journal"),
            ("volume", "volume"),
            ("issue", "number"),
            ("pages", "pages"),
            ("publisher", "publisher"),
            ("edition", "edition"),
            ("doi", "doi"),
            ("url", "url"),
        ):
            if w.get(field) not in (None, ""):
                out.append(f"  {name} = {{{w[field]}}},")
        out.extend(("}", ""))
    return "\n".join(out)


def make_page(works: Reg, funcs: Reg) -> str:
    """Make the text of the bibliography page."""
    users = {k: [] for k in works}
    for name in sorted(funcs):
        for r in funcs[name].get("refs", []):
            if r.get("work") in users:
                users[r["work"]].append((name, r))
    out = [
        "# Bibliography",
        "",
        (
            "Each work below is named by the register in `docs/bibliography/`. "
            "The text says if the authors read it. "
            "A free paper gives the formula, not the right to copy its text."
        ),
        "",
    ]
    for key in sorted(works):
        w = works[key]
        out.extend((f"## {key}", ""))
        out.append(f"{'; '.join(w['authors'])} ({w['year']}). {w['title']}.")
        fields = (
            "container",
            "volume",
            "issue",
            "pages",
            "publisher",
            "edition",
            "doi",
            "url",
        )
        out.extend(f"- {f}: {w[f]}" for f in fields if w.get(f) not in (None, ""))
        out.extend(
            (
                f"- kind: {w['kind']}",
                f"- publication data checked: {w.get('checked', 'no')}",
            )
        )
        states = {r["read"] for _, r in users[key]}
        out.append(f"- read state: {read_state_words(states)}")
        if users[key]:
            out.append(
                "- used by: "
                + ", ".join(
                    f"`{n}` ({r['role']}, {r.get('locator', 'missing')})"
                    for n, r in users[key]
                )
            )
        else:
            out.append("- used by: no function yet")
        out.append("")
    return "\n".join(out)


def references_block(
    name: str,
    regs: tuple[Reg, Reg],
    gaps: dict[str, str],
    *,
    is_complete: bool,
    indent: int,
) -> list[str]:
    """Make the rustdoc `# References` lines of one function."""
    funcs, works = regs
    _, e = entry_for(name, funcs)
    pad = " " * indent + "///"
    lines = [f"{pad} # References", pad]
    if e is None:
        return []
    if e.get("kind") == "same-as":
        lines.append(f"{pad} Same result as `{e.get('of')}`; see its sources.")
    lines.extend(f"{pad} - {fmt_ref(r, works)}." for r in e.get("refs", []))
    if e.get("method"):
        lines.append(f"{pad} - Method: `{e['method']}`.")
    if is_complete:
        lines.append(f"{pad} - Status: complete.")
    else:
        lines.append(
            f"{pad} - Status: gap. {tick_names(gaps.get(name, 'see docs/missing-citations.txt'))}."
        )
    lines.append(pad)
    return lines


def tick_names(text: str) -> str:
    """Put a backtick pair round each snake_case word, for the doc_markdown lint."""
    return re.sub(r"(?<!`)\b[a-z][a-z0-9]*(?:_[a-z0-9]+)+\b(?!`)", r"`\g<0>`", text)


def apply_references(text: str, items: list[tuple[int, list[str]]]) -> str:
    """items: list of (line index of fn, block lines). Returns the new text."""
    lines = text.split("\n")
    for idx, block0 in sorted(items, key=lambda x: -x[0]):
        block = block0
        j = idx - 1
        while j >= 0 and lines[j].strip().startswith("#["):
            j -= 1
        end = j
        while j >= 0 and lines[j].strip().startswith("///"):
            j -= 1
        start = j + 1
        if end < start:
            continue
        doc = lines[start : end + 1]
        k = 0
        while k < len(doc):
            if doc[k].strip() == "/// # References":
                m = k + 1
                while m < len(doc) and not re.match(r"\s*/// # ", doc[m]):
                    m += 1
                del doc[k:m]
            else:
                k += 1
        see = next(
            (i for i, d in enumerate(doc) if d.strip() == "/// # See also"), None
        )
        pos = see if see is not None else len(doc)
        if see is None and doc and doc[-1].strip() != "///":
            block = [block[0].split("//")[0] + "///", *block]
        doc[pos:pos] = block
        lines[start : end + 1] = doc
    return "\n".join(lines)


def readme_line(total: int, done: int, gap_count: int) -> str:
    """Make the README block with the true counts."""
    return (
        f"{README_START}\nSources: {done} of {total} public functions show their sources "
        f"and method; {gap_count} are still in the gap list. "
        "See [the bibliography](docs/pages/bibliography.md) "
        f"and [the register](docs/bibliography/README.md).\n{README_END}"
    )


def expected_files(root: Path) -> dict[Path, str]:
    """Map path to the expected text of each generated file."""
    works, funcs, gaps, _ = load(root)
    pub = public_functions(root)
    done = {n: complete(root, n, funcs, works)[0] for n in pub}
    out = {
        root / "docs/bibliography/works.bib": make_bib(works),
        root / "docs/pages/bibliography.md": make_page(works, funcs),
    }
    by_file = {}
    for name, (path, idx) in pub.items():
        _, e = entry_for(name, funcs)
        if e is None:
            continue
        indent = 4 if "::" in name else 0
        block = references_block(
            name, (funcs, works), gaps, is_complete=done[name], indent=indent
        )
        by_file.setdefault(path, []).append((idx, block))
    for path, items in by_file.items():
        out[path] = apply_references(path.read_text(encoding="utf-8"), items)
    readme = root / "README.md"
    if readme.exists():
        text = readme.read_text(encoding="utf-8")
        block = readme_line(len(pub), sum(done.values()), len(pub) - sum(done.values()))
        if README_START in text:
            text = re.sub(
                re.escape(README_START) + r".*?" + re.escape(README_END),
                lambda _: block,
                text,
                flags=re.DOTALL,
            )
        else:
            text = re.sub(
                r"(The table of citations[^\n]*\n)",
                lambda m: m.group(1) + "\n" + block + "\n",
                text,
                count=1,
            )
        out[readme] = text
    return out


def spec_problems(root: Path, funcs: Reg, works: Reg) -> list[str]:
    """Check that a spec citation with `work:` says no more than the register."""
    problems = []
    best = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            best[r["work"]] = max(best.get(r["work"], 0), RANK.get(r.get("read"), 0))
    for path in (
        sorted((root / "spec").glob("*.yaml")) if (root / "spec").is_dir() else []
    ):
        work = None
        for line in path.read_text(encoding="utf-8").splitlines():
            m = re.match(r"\s*(?:- )?work:\s*(\S+)", line)
            if m:
                work = m.group(1).strip("\"'")
                if work not in works:
                    problems.append(
                        f"{path.name}: citation names work '{work}' that is not in works.toml"
                    )
                    work = None
                continue
            m = re.match(r"\s*read:\s*(\w+)", line)
            if m and work:
                if RANK.get(m.group(1), 0) > best.get(work, 0):
                    problems.append(
                        f"{path.name}: citation of '{work}' says read {m.group(1)}; "
                        "the register says less"
                    )
                work = None
    return problems


def work_problems(works: Reg) -> list[str]:
    """List the problems of the works table."""
    out = []
    for k, w in works.items():
        out += [f"works.toml [{k}]: missing '{f}'" for f in KEYS_NEEDED if f not in w]
        if w.get("kind") not in WORK_KINDS:
            out.append(f"works.toml [{k}]: kind must be one of {sorted(WORK_KINDS)}")
    return out


def entry_exists_problems(funcs: Reg, pub: dict[str, Any]) -> list[str]:
    """List entries that name no function in src/."""
    out = []
    for name in funcs:
        base = name.removesuffix("::*")
        if not any(
            n == name or (name.endswith("::*") and n.startswith(base + "::"))
            for n in pub
        ):
            out.append(
                f"functions.toml: '{name}' does not exist in src/; remove the entry"
            )
    return out


def status_problems(
    root: Path, funcs: Reg, works: Reg, pub: dict[str, Any], gaps: dict[str, str]
) -> list[str]:
    """List entry and gap-list problems of each function."""
    out = []
    for name in sorted(pub):
        _, e = entry_for(name, funcs)
        ok, sub = complete(root, name, funcs, works)
        out += sub
        if e is None and name not in gaps:
            out.append(
                f"{name}: no entry in functions.toml and not in docs/missing-citations.txt; "
                "write an entry"
            )
        if e is not None and not ok and name not in gaps and not sub:
            out.append(
                f"{name}: not complete; add it to docs/missing-citations.txt with a reason"
            )
        if ok and name in gaps:
            out.append(
                f"{name}: complete but in docs/missing-citations.txt; remove that line"
            )
    return out


def gap_problems(
    pub: dict[str, Any], gaps: dict[str, str], first: set[str]
) -> list[str]:
    """List gap-list problems."""
    out = []
    for name in sorted(gaps):
        if name not in pub:
            out.append(
                f"missing-citations.txt: '{name}' does not exist in src/; remove the line"
            )
        if name not in first:
            out.append(
                f"missing-citations.txt: '{name}' is not in docs/bibliography/first-gaps.txt; "
                "the list only gets shorter"
            )
    out += [
        f"first-gaps.txt: '{name}' does not exist in src/; remove the line"
        for name in sorted(first)
        if name not in pub
    ]
    return out


def file_problems(root: Path) -> list[str]:
    """List generated files that differ from `--write`."""
    return [
        f"{path.relative_to(root)}: differs from what --write gives; "
        "run tools/bibliography.py --write"
        for path, text in expected_files(root).items()
        if not path.exists() or path.read_text(encoding="utf-8") != text
    ]


def check(root: Path) -> list[str]:
    """Run all checks; return the problems."""
    works, funcs, gaps, first = load(root)
    pub = public_functions(root)
    problems = work_problems(works)
    problems += entry_exists_problems(funcs, pub)
    problems += status_problems(root, funcs, works, pub, gaps)
    problems += gap_problems(pub, gaps, first)
    problems += spec_problems(root, funcs, works)
    if not problems:
        problems += file_problems(root)
    return problems


def main() -> int:
    """Run the command line."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--write", action="store_true")
    ap.add_argument(
        "--root", default=str(pathlib.Path(__file__).resolve().parent.parent)
    )
    args = ap.parse_args()
    root = pathlib.Path(args.root).resolve()
    if args.write:
        for path, text in expected_files(root).items():
            path.parent.mkdir(parents=True, exist_ok=True)
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                path.write_text(text, encoding="utf-8")
        return 0
    if args.check:
        problems = check(root)
        for p in problems:
            sys.stderr.write(f"bibliography: {p}\n")
        if problems:
            return 1
        sys.stdout.write("bibliography: ok\n")
        return 0
    ap.error("give --check or --write")
    return 2


if __name__ == "__main__":
    sys.exit(main())
