"""Write the Kotlin wrapper files and the function table of the page from the Java sources.

Standard library only. Run it with no argument to write the files. Run it with `--check` to
find a difference between the files and the generated text: a difference is an error.
"""

import re
import sys
from dataclasses import dataclass, field
from itertools import starmap
from pathlib import Path

JAVA = Path("java/src/main/java/com/ricemath/combustion/Combustion.java")
FUNCTIONS = Path("docs/pages/functions.md")
KT_DIR = Path("kotlin/src/main/kotlin/com/ricemath/combustion/kotlin")
PAGE = Path("kotlin/README.md")
BEGIN = "<!-- functions: begin, written by tools/gen_kotlin.py -->"
END = "<!-- functions: end -->"
HEADER = (
    "// DO NOT EDIT: this file is written by tools/gen_kotlin.py from the Java sources.\n"
    "// Change the Java source or the generator, then run the generator again.\n"
)
SIMPLE = {
    "double": "Double",
    "float": "Float",
    "long": "Long",
    "int": "Int",
    "boolean": "Boolean",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "String": "String",
    "void": "Unit",
}
SIGNATURE = re.compile(r"^ {4}public static (\S+) (\w+)\((.*)\) \{$")
NESTED = re.compile(r"^ {4}public (?:static )?(?:final )?(?:record|interface) (\w+)")


@dataclass
class Param:
    """One parameter of a method."""

    kind: str
    name: str


@dataclass
class Method:
    """One public static method of the Java class."""

    ret: str
    name: str
    params: list[Param]
    doc: list[str] = field(default_factory=list)


def kt_type(java: str) -> str:
    """Return the Kotlin type of a Java type."""
    if java in SIMPLE:
        return SIMPLE[java]
    if java == "double[][]":
        return "Array<DoubleArray>"
    if java.endswith("[]"):
        return "Array<" + kt_type(java[:-2]) + ">"
    return java


def parse_params(text: str) -> list[Param]:
    """Split the parameter text of a Java signature."""
    if not text.strip():
        return []
    out = []
    for part in text.split(","):
        kind, name = part.split()
        out.append(Param(kind, name))
    return out


def read_java(text: str) -> tuple[list[Method], list[str]]:
    """Return the public static methods and the nested type names of the Java class."""
    methods: list[Method] = []
    nested: list[str] = []
    doc: list[str] = []
    inside = False
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("/**"):
            inside, doc = True, []
        if inside:
            doc.append(stripped.removesuffix("*/").removeprefix("/**").removeprefix("*").strip())
            inside = not stripped.endswith("*/")
            continue
        found = SIGNATURE.match(line)
        if found:
            methods.append(Method(found[1], found[2], parse_params(found[3]), doc))
        nest = NESTED.match(line)
        if nest:
            nested.append(nest[1])
        if stripped and not stripped.startswith("@"):
            doc = []
    return methods, nested


def is_default(param: Param) -> bool:
    """Tell if a parameter has the default value null in Kotlin."""
    return param.name == "corr"


def kt_params(params: list[Param], optional: int = 0) -> str:
    """Write the Kotlin parameter list; the last `optional` parameters may be null."""
    parts = []
    for i, p in enumerate(params):
        text = f"{p.name}: {kt_type(p.kind)}"
        if i >= len(params) - optional:
            text += "? = null"
        elif is_default(p):
            text = f"{p.name}: {kt_type(p.kind)}? = null"
        parts.append(text)
    return ", ".join(parts)


def merge(methods: list[Method]) -> list[tuple[Method, int]]:
    """Merge an overload that only leaves off trailing numbers into one default form."""
    out: list[tuple[Method, int]] = []
    for m in methods:
        same = [o for o in out if o[0].name == m.name and o[0].params[0].kind == m.params[0].kind]
        for old in same:
            if is_prefix(m.params, old[0].params) and old[0].params[0].kind in SIMPLE:
                out.remove(old)
                out.append((old[0], len(old[0].params) - len(m.params)))
                break
        else:
            same_long = [o for o in same if is_prefix(o[0].params, m.params)]
            if same_long and m.params[0].kind in SIMPLE:
                out.remove(same_long[0])
                out.append((m, len(m.params) - len(same_long[0][0].params)))
            else:
                out.append((m, 0))
    return out


def is_prefix(short: list[Param], long: list[Param]) -> bool:
    """Tell if `short` is a shorter start of `long` with the same types."""
    if len(short) >= len(long):
        return False
    return all(a.kind == b.kind and a.name == b.name for a, b in zip(short, long, strict=False))


def kdoc(method: Method, optional: int) -> str:
    """Write the KDoc of one wrapper from the Javadoc of the Java method."""
    lines = [x for x in method.doc if x]
    summary = [x for x in lines if not x.startswith("@")]
    body = [*summary]
    body.extend(x for x in lines if x.startswith(("@param", "@return")))
    if optional:
        last = method.params[-1].name
        body.append(f"The argument `{last}` is optional: null means the library default.")
    out = ["    /**"]
    out += [f"     * {x}" for x in body] or ["     * Calls the Java method of the same name."]
    out.append("     */")
    return "\n".join(out)


def wrapper(method: Method, optional: int) -> str:
    """Write one Kotlin wrapper function."""
    args = ", ".join(p.name for p in method.params)
    ret = kt_type(method.ret)
    head = f"    fun {method.name}({kt_params(method.params, optional)}): {ret}"
    if not optional:
        return f"{kdoc(method, 0)}\n{head} = J.{method.name}({args})"
    short = ", ".join(p.name for p in method.params[: len(method.params) - optional])
    last = method.params[-1].name
    return (
        f"{kdoc(method, optional)}\n{head} =\n"
        f"        if ({last} == null) J.{method.name}({short}) else J.{method.name}({args})"
    )


def kotlin_source(methods: list[Method], nested: list[str]) -> dict[str, str]:
    """Write the text of each generated Kotlin file."""
    pkg = "package com.ricemath.combustion.kotlin\n\n"
    alias = HEADER + pkg
    alias += "import com.ricemath.combustion.Combustion as J\n\n"
    for name in ("CombustionException", "ErrorKind", "Measured", "Uncertain"):
        alias += f"/** The Java type `{name}`, under the same name. */\n"
        alias += f"typealias {name} = com.ricemath.combustion.{name}\n\n"
    for name in nested:
        alias += f"/** The Java type `Combustion.{name}`, under the same name. */\n"
        alias += f"typealias {name} = J.{name}\n\n"
    body = HEADER + pkg + "import com.ricemath.combustion.Combustion as J\n\n"
    body += "/** The functions of the library. Each one calls the Java method of its name. */\n"
    body += "object Combustion {\n"
    body += "    /** The kinds of property that a species function can give. */\n"
    body += "    object Quantity {\n"
    for q in ("CP_R", "H_RT", "S_R", "G_RT"):
        body += f"        /** The quantity {q}. */\n        const val {q}: Int = J.Quantity.{q}\n"
    body += "    }\n\n"
    body += "\n\n".join(starmap(wrapper, merge(methods))) + "\n}\n"
    return {"Types.kt": alias.rstrip() + "\n", "Combustion.kt": body}


def camel(name: str) -> str:
    """Remove underscores and case from a name."""
    return name.replace("_", "").lower()


def read_functions(text: str) -> dict[str, dict[str, str]]:
    """Read the In plain words, Inputs and Result lines of each section of functions.md."""
    out: dict[str, dict[str, str]] = {}
    pattern = r"^### (.+?)\s*$(.*?)(?=^#{1,3} |\Z)"
    for m in re.finditer(pattern, text, re.MULTILINE | re.DOTALL):
        item = {}
        for key in ("In plain words", "Inputs", "Result"):
            found = re.search(rf"^\*\*{key}:\*\*[ \t]*(.*?)$", m[2], re.MULTILINE)
            if found:
                item[key] = found[1].strip()
        out[m[1].strip("` ")] = item
    return out


def cell(text: str) -> str:
    """Make text safe for a table cell."""
    return text.replace("|", "/")


def from_doc(method: Method, info: dict[str, str]) -> tuple[str, str]:
    """Return the Inputs and Result text: from functions.md, or else from the Javadoc."""
    params = []
    for line in method.doc:
        if line.startswith("@param"):
            _, name, *words = line.split()
            params.append(f"`{name}`, {' '.join(words)}.")
    ret = [x.removeprefix("@return").strip() for x in method.doc if x.startswith("@return")]
    inputs = info.get("Inputs") or " ".join(params) or "none"
    result = info.get("Result") or (ret[0] + "." if ret else f"A `{kt_type(method.ret)}` value.")
    return inputs, result


def forms_of(group: list[Method], names: dict[str, list[Method]]) -> str:
    """Tell which forms share a table line."""
    kinds = [p.kind for m in group for p in m.params]
    forms = []
    if any(k.startswith(("float", "Thermo")) or k.endswith("F32") for k in kinds) or any(
        m.ret.endswith("F32") for m in group
    ):
        forms.append("`Float`")
    if any(k == "Measured" for k in kinds):
        forms.append("`Measured` (result `Uncertain`)")
    if group[0].name + "Propagate" in names:
        forms.append("`" + group[0].name + "Propagate` (arrays and a correlation matrix)")
    if not forms:
        return ""
    return " Also: " + ", ".join(forms) + "."


def page_block(methods: list[Method], funcs: dict[str, dict[str, str]]) -> str:
    """Write the function table and the function sections of the page."""
    by_key = {camel(k): v for k, v in funcs.items() if "::" not in k}
    names: dict[str, list[Method]] = {}
    for m in methods:
        names.setdefault(m.name, []).append(m)
    table = ["| Function | Inputs | Result |", "| --- | --- | --- |"]
    sections: list[str] = []
    shown: set[str] = set()
    for name, group in names.items():
        if name.endswith("Propagate"):
            continue
        info = by_key.get(camel(name)) or by_key.get(camel(name.removesuffix("F32")), {})
        inputs, result = from_doc(group[0], info)
        table.append(f"| `{name}` | {cell(inputs)} | {cell(result)}{forms_of(group, names)} |")
        if info and camel(name) not in shown:
            shown.add(camel(name))
            sections.append(section(name, group, info))
    left = sorted(k for k in funcs if camel(k) not in {camel(n) for n in names})
    tail = "Not in this language: " + ", ".join(f"`{k}`" for k in left) + "\n"
    return "\n".join(table) + "\n\n" + "\n".join(sections) + "\n" + (tail if left else "")


def section(name: str, group: list[Method], info: dict[str, str]) -> str:
    """Write the page section of one function."""
    sigs = "\n".join(
        f"`fun {m.name}({kt_params(m.params)}): {kt_type(m.ret)}`" for m in group[:3]
    )
    text = f"### {name}\n\n**In plain words:** {info['In plain words']}\n\n"
    text += f"**Kotlin:**\n\n{sigs}\n\n"
    text += f"**Inputs:** {info.get('Inputs', '')}\n\n**Result:** {info.get('Result', '')}\n"
    return text


def with_block(page: str, block: str) -> str:
    """Put the generated block between the two marker comments of the page."""
    start = page.index(BEGIN) + len(BEGIN)
    stop = page.index(END)
    return page[:start] + "\n\n" + block + "\n" + page[stop:]


def main(argv: list[str]) -> int:
    """Write the files, or with `--check` compare them. Return the exit code."""
    methods, nested = read_java(JAVA.read_text(encoding="utf-8"))
    funcs = read_functions(FUNCTIONS.read_text(encoding="utf-8"))
    wanted = {KT_DIR / n: t for n, t in kotlin_source(methods, nested).items()}
    wanted[PAGE] = with_block(PAGE.read_text(encoding="utf-8"), page_block(methods, funcs))
    bad = 0
    for path, text in wanted.items():
        have = path.read_text(encoding="utf-8") if path.exists() else None
        if "--check" in argv:
            if have != text:
                print(f"gen_kotlin: {path} differs from the generated text")
                bad = 1
        elif have != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
