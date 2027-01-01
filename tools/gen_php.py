"""Write the PHP package files and the function tables from the C headers.

Standard library only. Run `python3 -I tools/gen_php.py` to write the files, or add `--check`
to find a file that is not up to date (the gate does this).

It writes php/src/declarations.h, php/src/Combustion.php, php/src/Results.php,
php/src/ErrorKind.php, and the parts of php/README.md between the marker comments.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = (
    ROOT / "capi/include/ricemath_combustion.h",
    ROOT / "capi/include/ricemath_combustion_uncertain.h",
)
FUNCTIONS_PAGE = ROOT / "docs/pages/functions.md"
README = ROOT / "php/README.md"
SRC = ROOT / "php/src"
NOTICE = "DO NOT EDIT: made by tools/gen_php.py from the C headers."
TABLE_MARK = ("<!-- generated:table begin -->", "<!-- generated:table end -->")
SECTION_MARK = ("<!-- generated:sections begin -->", "<!-- generated:sections end -->")
NO_KIND = ("OK", "DETAIL_", "NOTE_")
REAL = {"double", "float"}
INTEGER = {"int32_t", "uint32_t", "uint64_t", "size_t", "int64_t"}


@dataclass
class Param:
    """One parameter of a C function."""

    ctype: str
    name: str
    const: bool
    ptr: bool


@dataclass
class Func:
    """One C function of a header."""

    name: str
    ret: str
    params: list[Param]
    doc: str
    line: str


@dataclass
class Header:
    """The facts that the generator reads from the headers."""

    defines: dict[str, int] = field(default_factory=dict)
    typedefs: dict[str, list[tuple[str, str]]] = field(default_factory=dict)
    typedef_lines: list[str] = field(default_factory=list)
    funcs: list[Func] = field(default_factory=list)


@dataclass
class Code:
    """The pieces of the PHP code of one method."""

    required: list[str] = field(default_factory=list)
    optional: list[str] = field(default_factory=list)
    pre: list[str] = field(default_factory=list)
    args: list[str] = field(default_factory=list)
    post: list[str] = field(default_factory=list)
    ret_type: str = "void"
    ret_expr: str = ""


def fail(text: str) -> None:
    """Print a fault and stop with exit code 1."""
    print(f"gen_php: {text}", file=sys.stderr)
    sys.exit(1)


def upper_first(word: str) -> str:
    """Return the word with its first letter in upper case."""
    return word[:1].upper() + word[1:]


def camel(name: str) -> str:
    """Return the camelCase form of a snake_case name."""
    parts = name.split("_")
    return parts[0] + "".join(upper_first(p) for p in parts[1:])


def pascal(name: str) -> str:
    """Return the PascalCase form of a snake_case name."""
    return "".join(upper_first(p) for p in name.split("_"))


def parse_param(text: str) -> Param:
    """Parse one parameter such as `const double *n`."""
    m = re.fullmatch(r"(const )?(\w+)\s*(\*)?\s*(\w+)", text.strip())
    if not m:
        fail(f"cannot read the parameter '{text}'")
        raise SystemExit(1)
    return Param(m.group(2), m.group(4), bool(m.group(1)), bool(m.group(3)))


def parse_fields(body: str) -> list[tuple[str, str]]:
    """Return the (ctype, name) pairs of the plain fields of a struct body."""
    out = []
    for raw in body.split(";"):
        decl = raw.strip()
        if not decl or "(" in decl or "[" in decl:
            continue
        ctype, names = decl.split(None, 1)
        out += [(ctype, n.strip()) for n in names.split(",")]
    return out


def read_header(path: Path, head: Header) -> None:
    """Add the defines, the structs and the functions of one header."""
    doc = ""
    func_re = re.compile(r"^(?P<ret>[\w ]+?[ *]+)(?P<name>rm_combustion_\w+)\((?P<args>.*)\);$")
    text = path.read_text(encoding="utf-8")
    for line in text.splitlines():
        if m := re.fullmatch(r"#define RM_COMBUSTION_(\w+) (\d+)", line):
            head.defines[m.group(1)] = int(m.group(2))
        elif m := re.fullmatch(r"typedef struct \{(.*)\} (\w+);", line):
            if m.group(2) not in head.typedefs:
                head.typedefs[m.group(2)] = parse_fields(m.group(1))
                head.typedef_lines.append(line)
        elif m := re.fullmatch(r"/\* (.*) \*/", line):
            doc = m.group(1)
        elif m := func_re.match(line):
            args = [] if m.group("args") == "void" else m.group("args").split(", ")
            params = [parse_param(a) for a in args]
            base = re.sub(r"_(ratio|i64)$", "", m.group("name"))
            if base != m.group("name") and f" {base}(" in text:
                # The forms of this language come with its own task.
                continue
            head.funcs.append(Func(m.group("name"), m.group("ret").strip(), params, doc, line))


def load_headers() -> Header:
    """Read both C headers."""
    head = Header()
    for path in HEADERS:
        read_header(path, head)
    if not head.funcs:
        fail("no function found in the C headers")
    return head


def class_name(ctype: str) -> str:
    """Return the PHP class name of a C struct type."""
    name = ctype
    if name.startswith("RmCombustion"):
        name = name[len("RmCombustion") :]
    elif name.startswith("rm_"):
        name = name[3:]
    single = name.endswith("_f32")
    name = name.removesuffix("_f32")
    return pascal(name) + ("F32" if single else "")


def method_name(cname: str) -> str:
    """Return the PHP method name of a C function name."""
    return camel(cname.removeprefix("rm_combustion_"))


def base_name(cname: str) -> str:
    """Return the name of a function without the prefix and without the form suffix."""
    name = cname.removeprefix("rm_combustion_")
    return re.sub(r"_(propagate|u)$", "", name).removesuffix("_f32")


def php_type(ctype: str) -> str:
    """Return the PHP type of a C scalar or struct type."""
    if ctype in REAL:
        return "float"
    if ctype in INTEGER:
        return "int"
    return class_name(ctype)


def result_class(name: str, fields: list[tuple[str, str]]) -> str:
    """Return the PHP source of one readonly result class."""
    cls = class_name(name)
    props = ",\n".join(f"        public {php_type(t)} ${camel(n)}" for t, n in fields)
    reads = ",\n".join(
        f"            {camel(n)}: "
        + (f"{php_type(t)}::fromC($c->{n})" if t not in REAL | INTEGER else f"$c->{n}")
        for t, n in fields
    )
    return (
        f"/** Result of type `{name}`. */\n"
        f"final readonly class {cls}\n{{\n"
        f"    public function __construct(\n{props},\n    ) {{\n    }}\n\n"
        "    /** Read the C struct. */\n"
        "    public static function fromC(\\FFI\\CData $c): self\n    {\n"
        f"        return new self(\n{reads},\n        );\n    }}\n}}\n"
    )


def out_types(head: Header) -> list[str]:
    """Return the struct types that a function writes through its `out` pointer."""
    found: list[str] = []
    for fn in head.funcs:
        for p in fn.params:
            if p.name == "out" and p.ctype in head.typedefs and p.ctype not in found:
                found.append(p.ctype)
    return found


def used_types(head: Header, roots: list[str]) -> list[str]:
    """Return the roots and the struct types that they hold, the held types first."""
    order: list[str] = []

    def visit(t: str) -> None:
        if t in order or t not in head.typedefs:
            return
        for sub, _ in head.typedefs[t]:
            visit(sub)
        order.append(t)

    for r in roots:
        visit(r)
    return order


PROPAGATED = """/** The result of a `...Propagate` call: one entry for each output. */
final readonly class Propagated
{
    /**
     * @param list<float> $values the output values
     * @param list<float> $stdDevs the standard deviation of each output
     * @param list<int> $notes the note of each output; 0 means nothing to report
     * @param list<float>|null $gradient outputs x inputs, row-major, or null
     */
    public function __construct(
        public array $values,
        public array $stdDevs,
        public array $notes,
        public ?array $gradient,
    ) {
    }
}
"""


def gen_results(head: Header) -> str:
    """Return the text of php/src/Results.php."""
    classes = [result_class(t, head.typedefs[t]) for t in used_types(head, out_types(head))]
    top = (
        f"<?php\n\n// {NOTICE}\n\ndeclare(strict_types=1);\n\n"
        "namespace RiceMath\\Combustion;\n\n"
    )
    return top + "\n".join([*classes, PROPAGATED])


def gen_kinds(head: Header) -> str:
    """Return the text of php/src/ErrorKind.php."""
    cases = [
        f"    case {pascal(n.lower())} = {v};"
        for n, v in head.defines.items()
        if not n.startswith(NO_KIND)
    ]
    body = "\n".join([*cases, "    case LibraryNotFound = -1;"])
    return (
        f"<?php\n\n// {NOTICE}\n\ndeclare(strict_types=1);\n\n"
        "namespace RiceMath\\Combustion;\n\n"
        "/** The kind of an error of the library. */\n"
        f"enum ErrorKind: int\n{{\n{body}\n\n"
        "    /** Return the kind of a status code of the C library. */\n"
        "    public static function fromCode(int $code): self\n    {\n"
        "        return self::tryFrom($code & 0xFF) ?? self::UnknownError;\n    }\n}\n"
    )


def gen_declarations(head: Header) -> str:
    """Return the text of php/src/declarations.h."""
    lines = [f"/* {NOTICE} */", *head.typedef_lines, *(f.line for f in head.funcs)]
    return "\n".join(lines) + "\n"


def work_len_name(fn: Func, names: set[str]) -> str:
    """Return the work-length function that fits the function `fn`."""
    single = "_f32" if "_f32" in fn.name else ""
    if fn.name.startswith("rm_combustion_equilibrium_sound_speed"):
        return "rm_combustion_equilibrium_derivatives_work_len" + single
    parts = fn.name.removeprefix("rm_combustion_").removesuffix("_f32").split("_")
    for n in range(len(parts), 0, -1):
        cand = "rm_combustion_" + "_".join(parts[:n]) + "_work_len"
        if cand + single in names:
            return cand + single
    return "rm_combustion_equilibrium_work_len" + single


def counts_of(doc: str) -> tuple[int, int]:
    """Return the number of inputs and of outputs that a propagate comment names."""
    m = re.search(r"inputs \(([^)]*)\), (\d+) output", doc)
    if not m:
        fail(f"cannot read the input and output counts in '{doc}'")
        raise SystemExit(1)
    return len(m.group(1).split(",")), int(m.group(2))


def add_array(fn: Func, p: Param, ctx: tuple[str, Code], head: Header) -> None:
    """Add the code of a pointer plus length pair."""
    real, code = ctx
    n = p.name
    if p.ctype == "RmCombustionThermo" or p.ctype.startswith("RmCombustionThermo_"):
        code.required.append(f"array ${n}")
        code.pre.append(f"$c_{n} = Library::thermo('{p.ctype}', ${n}, $keep);")
    elif n == "work":
        names = {f.name for f in head.funcs}
        wl = work_len_name(fn, names)
        code.pre.append(f"[$c_work, $n_work] = Library::workspace('{real}', '{wl}', $system);")
        code.args += ["$c_work", "$n_work"]
        return
    else:
        code.required.append(f"array {'' if p.const else '&'}${n}")
        code.pre.append(f"$c_{n} = Library::floats('{p.ctype}', ${n});")
        if not p.const:
            code.post.append(f"${n} = Library::read($c_{n}, count(${n}));")
    code.args += [f"$c_{n}", f"count(${n})"]


def add_struct(p: Param, suffix: str, code: Code) -> None:
    """Add the code of a struct that is passed by value."""
    n = p.name
    cls = class_name(p.ctype).removesuffix("F32")
    code.required.append(f"{cls} ${n}")
    if cls.startswith("System"):
        thermo = f"RmCombustionThermo{suffix}"
        code.pre.append(f"$c_{n} = Library::system('{p.ctype}', '{thermo}', ${n}, $keep);")
    elif cls.startswith("Options"):
        code.pre.append(f"$c_{n} = Library::options('{p.ctype}', ${n});")
    elif cls.startswith("Measured"):
        code.pre.append(f"$c_{n} = Library::measured('{p.ctype}', ${n});")
    else:
        fail(f"no rule for the struct parameter {p.ctype} {n}")
    code.args.append(f"$c_{n}")


def add_out(p: Param, head: Header, code: Code) -> None:
    """Add the code of the `out` pointer."""
    code.pre.append(f"$c_out = $ffi->new('{p.ctype}[1]');")
    code.args.append("$c_out")
    if p.ctype in head.typedefs:
        cls = class_name(p.ctype)
        c
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 9588 bytes)
