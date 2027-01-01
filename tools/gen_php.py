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
        code.ret_type, code.ret_expr = cls, f"{cls}::fromC($c_out[0])"
    else:
        code.ret_type, code.ret_expr = php_type(p.ctype), "$c_out[0]"


def add_propagate(fn: Func, p: Param, ctx: tuple[str, Code]) -> bool:
    """Add the code of a parameter of a `_propagate` function; return True when it did."""
    real, code = ctx
    n_in, n_out = counts_of(fn.doc)
    sizes = {"out_value": n_out, "out_std_dev": n_out, "out_note": n_out, "out_grad": n_in * n_out}
    if p.name in ("value", "std_dev"):
        code.required.append(f"array ${p.name}")
        code.pre.extend(
            (
                f"Library::expectLength('{p.name}', ${p.name}, {n_in});",
                f"$c_{p.name} = Library::floats('{real}', ${p.name});",
            )
        )
    elif p.name == "corr":
        code.optional.append("?array $corr = null")
        code.pre.extend(
            (
                f"Library::expectLength('corr', $corr, {n_in * n_in});",
                f"$c_corr = $corr === null ? null : Library::floats('{real}', $corr);",
            )
        )
    elif p.name in sizes:
        ctype = "int32_t" if p.name == "out_note" else real
        cond = "$gradient ? " if p.name == "out_grad" else ""
        alt = " : null" if p.name == "out_grad" else ""
        code.pre.append(
            f"$c_{p.name} = {cond}Library::buffer('{ctype}', {sizes[p.name]}){alt};"
        )
        if p.name == "out_grad":
            code.optional.append("bool $gradient = false")
    else:
        return False
    code.args.append(f"$c_{p.name}")
    return True


def propagate_return(fn: Func, code: Code) -> None:
    """Set the return of a `_propagate` function."""
    n_in, n_out = counts_of(fn.doc)
    code.ret_type = "Propagated"
    code.ret_expr = (
        f"new Propagated(Library::read($c_out_value, {n_out}), "
        f"Library::read($c_out_std_dev, {n_out}), Library::read($c_out_note, {n_out}), "
        f"$gradient ? Library::read($c_out_grad, {n_in * n_out}) : null)"
    )


def build_code(fn: Func, head: Header) -> Code:
    """Plan the PHP code of one status-returning function."""
    suffix = "_f32" if "_f32" in fn.name else ""
    real = "float" if suffix else "double"
    code = Code()
    ctx = (real, code)
    params = fn.params
    skip = {f"{p.name}_len" for p in params if p.ptr}
    for p in params:
        if p.name in skip and p.ctype == "size_t" and not p.ptr:
            continue
        if p.name == "detail":
            continue
        if p.name == "out" and p.ptr:
            add_out(p, head, code)
        elif fn.name.endswith("_propagate") and add_propagate(fn, p, ctx):
            continue
        elif p.ptr and f"{p.name}_len" in {q.name for q in params}:
            add_array(fn, p, ctx, head)
        elif not p.ptr and p.ctype in head.typedefs:
            add_struct(p, suffix, code)
        elif not p.ptr:
            code.required.append(f"{php_type(p.ctype)} ${p.name}")
            code.args.append(f"${p.name}")
        else:
            fail(f"no rule for the parameter {p.ctype} {p.name} of {fn.name}")
    if fn.name.endswith("_propagate"):
        propagate_return(fn, code)
    return code


def gen_method(fn: Func, head: Header) -> str:
    """Return the PHP source of the method of one C function."""
    name = method_name(fn.name)
    doc = fn.doc.replace("*/", "")
    if fn.ret != "int32_t" or not any(p.name == "detail" for p in fn.params):
        return gen_plain(fn, name, doc)
    code = build_code(fn, head)
    sig = ", ".join(code.required + code.optional)
    body = ["        $ffi = Library::ffi();", "        $keep = new Keep();"]
    body += [f"        {line}" for line in code.pre]
    body.append("        $c_detail = $ffi->new('RmCombustionErrorDetail[1]');")
    args = ", ".join([*code.args, "$c_detail"])
    body.extend(
        (
            f"        $status = $ffi->{fn.name}({args});",
            "        Library::check($status, $c_detail[0], $keep);",
        )
    )
    body += [f"        {line}" for line in code.post]
    if code.ret_expr:
        body.append(f"        return {code.ret_expr};")
    return (
        f"    /** {doc} */\n"
        f"    public static function {name}({sig}): {code.ret_type}\n    {{\n"
        + "\n".join(body)
        + "\n    }\n"
    )


def gen_plain(fn: Func, name: str, doc: str) -> str:
    """Return the PHP source of a function that returns no status."""
    sig = ", ".join(f"{php_type(p.ctype)} ${p.name}" for p in fn.params)
    args = ", ".join(f"${p.name}" for p in fn.params)
    ret = "string" if "char" in fn.ret else "int"
    return (
        f"    /** {doc} */\n"
        f"    public static function {name}({sig}): {ret}\n    {{\n"
        f"        return Library::ffi()->{fn.name}({args});\n    }}\n"
    )


def gen_combustion(head: Header) -> str:
    """Return the text of php/src/Combustion.php."""
    methods = "\n".join(gen_method(f, head) for f in head.funcs)
    return (
        f"<?php\n\n// {NOTICE}\n\ndeclare(strict_types=1);\n\n"
        "namespace RiceMath\\Combustion;\n\n"
        "/** One static method for each function of the C library. */\n"
        f"final class Combustion\n{{\n{methods}}}\n"
    )


def page_entries(text: str) -> dict[str, dict[str, str]]:
    """Map each function of docs/pages/functions.md to its fields."""
    out: dict[str, dict[str, str]] = {}
    pattern = r"^### (.+?)\s*$(.*?)(?=^#{1,3} |\Z)"
    for m in re.finditer(pattern, text, re.MULTILINE | re.DOTALL):
        fields = {}
        for key in ("In plain words", "Inputs", "Result"):
            f = re.search(rf"\*\*{key}:\*\*[ \t]*(.*?)(?:\n\s*\n|\Z)", m.group(2), re.DOTALL)
            if f:
                fields[key] = f.group(1).strip()
        out[m.group(1).strip("` ")] = fields
    return out


def forms_of(head: Header) -> dict[str, list[Func]]:
    """Group the functions by base name, in the order of the headers."""
    groups: dict[str, list[Func]] = {}
    for fn in head.funcs:
        groups.setdefault(base_name(fn.name), []).append(fn)
    return groups


def cell(text: str) -> str:
    """Return text that is safe inside a table cell."""
    return " ".join(text.split()).replace("|", "\\|")


def gen_table(head: Header, entries: dict[str, dict[str, str]]) -> str:
    """Return the function table of the page."""
    rows = [
        "| Function | Other forms | Inputs and units | Result and unit |",
        "| --- | --- | --- | --- |",
    ]
    for base, fns in forms_of(head).items():
        info = entries.get(base, {})
        first = method_name(fns[0].name)
        others = ", ".join(f"`{method_name(f.name)}`" for f in fns[1:]) or "none"
        inputs = info.get("Inputs") or fns[0].doc
        result = info.get("Result") or "see the description of the function"
        rows.append(f"| `{first}` | {others} | {cell(inputs)} | {cell(result)} |")
    return "\n".join(rows)


def signature(fn: Func, head: Header) -> str:
    """Return the PHP signature of the method of a function."""
    if fn.ret != "int32_t" or not any(p.name == "detail" for p in fn.params):
        code = Code(required=[f"{php_type(p.ctype)} ${p.name}" for p in fn.params])
        code.ret_type = "string" if "char" in fn.ret else "int"
    else:
        code = build_code(fn, head)
    return f"Combustion::{method_name(fn.name)}({', '.join(code.required + code.optional)})"


def gen_sections(head: Header, entries: dict[str, dict[str, str]]) -> str:
    """Return one section for each function that docs/pages/functions.md describes."""
    parts = []
    for base, fns in forms_of(head).items():
        info = entries.get(base)
        if not info or "In plain words" not in info:
            continue
        sig = signature(fns[0], head)
        parts.append(
            f"### {method_name(fns[0].name)}\n\n**In plain words:** {info['In plain words']}\n\n"
            f"**PHP:** `{sig}`\n"
        )
    return "\n".join(parts)


def replace_region(text: str, marks: tuple[str, str], new: str) -> str:
    """Return the text with the part between the two marker lines replaced."""
    start = text.find(marks[0])
    end = text.find(marks[1])
    if start < 0 or end < start:
        fail(f"php/README.md has no marker pair {marks[0]}")
    return text[: start + len(marks[0])] + "\n\n" + new + "\n\n" + text[end:]


def outputs(head: Header) -> dict[Path, str]:
    """Return the new text of each file that the generator writes."""
    entries = page_entries(FUNCTIONS_PAGE.read_text(encoding="utf-8"))
    page = README.read_text(encoding="utf-8")
    page = replace_region(page, TABLE_MARK, gen_table(head, entries))
    page = replace_region(page, SECTION_MARK, gen_sections(head, entries))
    return {
        SRC / "declarations.h": gen_declarations(head),
        SRC / "Combustion.php": gen_combustion(head),
        SRC / "Results.php": gen_results(head),
        SRC / "ErrorKind.php": gen_kinds(head),
        README: page,
    }


def main() -> None:
    """Write the files, or with `--check` compare them and stop with 1 on a difference."""
    head = load_headers()
    check = "--check" in sys.argv
    stale = []
    for path, text in outputs(head).items():
        if check:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                stale.append(str(path.relative_to(ROOT)))
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    if stale:
        fail("not up to date, run python3 -I tools/gen_php.py: " + ", ".join(stale))


if __name__ == "__main__":
    main()
