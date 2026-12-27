"""Write the Swift wrapper files and the function table of the page from the C headers.

Standard library only. Run it with no argument to write the files. Run it with `--check` to
find a difference between the files and the generated text: a difference is an error.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

HEADERS = (
    Path("capi/include/ricemath_combustion.h"),
    Path("capi/include/ricemath_combustion_uncertain.h"),
)
FUNCTIONS = Path("docs/pages/functions.md")
SRC = Path("swift/Sources/RiceMathCombustion")
PAGE = Path("swift/README.md")
BEGIN = "<!-- functions: begin, written by tools/gen_swift.py -->"
END = "<!-- functions: end -->"
HEADER = (
    "// DO NOT EDIT: this file is written by tools/gen_swift.py from the C headers.\n"
    "// Change the generator, then run it again.\n"
)
SCALARS = {
    "double": "Double",
    "float": "Float",
    "size_t": "Int",
    "int32_t": "Int32",
    "uint32_t": "UInt32",
    "uint64_t": "UInt64",
}
BOOLS = {"supersonic", "has_t2"}
HAND = {"RmCombustionThermo", "RmCombustionSystem", "RmCombustionErrorDetail"}
PREFIX = "rm_combustion_"


@dataclass
class Proto:
    """One C function of a header."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    doc: str


@dataclass
class Struct:
    """One C struct of a header: its name and its (type, name) fields."""

    cname: str
    fields: list[tuple[str, str]]


@dataclass
class Func:
    """One generated Swift function."""

    base: str
    swift_name: str
    labels: list[tuple[str, str]]
    ret: str
    body: list[str]
    doc: str
    cname: str
    form: str
    throws: bool = True


def camel(name: str) -> str:
    """Turn a snake_case name into a lowerCamelCase name."""
    head, *rest = name.split("_")
    return head + "".join(w[:1].upper() + w[1:] for w in rest)


def flat(name: str) -> str:
    """Remove underscores and case from a name."""
    return name.replace("_", "").lower()


def struct_name(cname: str) -> str:
    """Return the Swift name of a C struct."""
    known = {"rm_measured": "Measured", "rm_measured_out": "MeasuredResult"}
    core = cname.removesuffix("_f32")
    name = known.get(core) or core.removeprefix("RmCombustion")
    return name + ("Float" if cname.endswith("_f32") else "")


def read_protos(text: str) -> list[Proto]:
    """Read the function prototypes and the comment before each."""
    out = []
    doc = ""
    pattern = re.compile(r"^(int32_t|const char \*)\s*(\w+)\((.*)\);$")
    for line in text.splitlines():
        if line.startswith("/*") and line.endswith("*/"):
            doc = line[2:-2].strip()
            continue
        m = pattern.match(line)
        if not m:
            continue
        raw = [] if m[3] == "void" else [p.strip() for p in m[3].split(",")]
        params = []
        for p in raw:
            k = re.match(r"^(.*?)(\w+)$", p)
            if k is None:
                message = f"gen_swift: cannot read the parameter {p!r}"
                raise ValueError(message)
            params.append((k[1].strip(), k[2]))
        out.append(Proto(m[2], m[1].strip(), params, doc))
    return out


def read_structs(text: str) -> list[Struct]:
    """Read the plain data structs: no pointer and no array field."""
    out = []
    for m in re.finditer(r"typedef struct \{ (.*?) \} (\w+);", text):
        if m[2] in HAND or "*" in m[1] or "[" in m[1]:
            continue
        fields = []
        for part in m[1].split(";"):
            words = part.replace(",", " ").split()
            if len(words) >= 2:
                fields += [(words[0], n) for n in words[1:]]
        out.append(Struct(m[2], fields))
    return out


def read_kinds(text: str) -> list[tuple[str, int]]:
    """Read the error kinds: the defines that are not detail flags and not notes."""
    found = re.findall(r"#define RM_COMBUSTION_([A-Z_]+) (\d+)", text)
    return [(n, int(v)) for n, v in found if not n.startswith(("DETAIL_", "NOTE_"))]


def swift_type(ctype: str) -> str:
    """Return the Swift type of a C scalar or struct type."""
    return SCALARS.get(ctype) or struct_name(ctype)


def struct_source(s: Struct) -> str:
    """Write one Swift struct."""
    name = struct_name(s.cname)
    lines = [f"public struct {name}: Sendable {{"]
    lines += [f"    public var {camel(n)}: {swift_type(t)}" for t, n in s.fields]
    args = ", ".join(f"{camel(n)}: {swift_type(t)}" for t, n in s.fields)
    lines.append(f"    public init({args}) {{")
    lines += [f"        self.{camel(n)} = {camel(n)}" for _, n in s.fields]
    lines += ["    }", f"    init(_ c: {s.cname}) {{"]
    for t, n in s.fields:
        value = f"{struct_name(t)}(c.{n})" if t not in SCALARS else f"c.{n}"
        lines.append(f"        {camel(n)} = {value}")
    lines += ["    }", f"    var c: {s.cname} {{", f"        {s.cname}("]
    parts = [f"{n}: {camel(n)}{'.c' if t not in SCALARS else ''}" for t, n in s.fields]
    lines += [f"            {', '.join(parts)}", "        )", "    }", "}"]
    return "\n".join(lines)


def kinds_source(kinds: list[tuple[str, int]]) -> str:
    """Write the error kind enum."""
    lines = ["/// The kind of an error. The values are the kinds of the C library.", ""]
    lines.append("public enum ErrorKind: Int32, Sendable {")
    for n, v in kinds:
        lines.append(f"    case {camel(n.lower())} = {v}")
    return "\n".join([*lines, "}"])


@dataclass
class Plan:
    """The state of the Swift function that is being written."""

    setup: list[str] = field(default_factory=list)
    call: list[str] = field(default_factory=list)
    after: list[str] = field(default_factory=list)
    labels: list[tuple[str, str]] = field(default_factory=list)
    ret: str = "Void"
    result: str = ""
    detail: bool = False


def plan_system(p: Plan, ctype: str, label: str) -> None:
    """Add a system argument."""
    suffix = "Float" if ctype.endswith("_f32") else ""
    p.labels.append((label, f"System{suffix}"))
    p.setup.append(f"let h_{label} = CSystem{suffix}({label})")
    p.call.append(f"h_{label}.value")
    p.after.append(f"withExtendedLifetime(h_{label}) {{}}")


def plan_thermo(p: Plan, ctype: str, label: str) -> None:
    """Add a list of species functions."""
    suffix = "Float" if ctype.endswith("_f32 *") else ""
    p.labels.append((label, f"[Thermo{suffix}]"))
    p.setup.append(f"let h_{label} = CThermo{suffix}({label})")
    p.call.append(f"h_{label}.pointer, h_{label}.count")
    p.after.append(f"withExtendedLifetime(h_{label}) {{}}")


def plan_array(p: Plan, base: str, name: str, const: bool) -> None:
    """Add an array argument; a not-const array is changed in place."""
    label = camel(name)
    p.labels.append((label, f"[{swift_type(base)}]" if const else f"inout [{swift_type(base)}]"))
    p.setup += [f"let p_{label} = cAlloc({label})", f"defer {{ p_{label}.deallocate() }}"]
    p.call.append(f"p_{label}, {label}.count")
    if not const:
        p.after.append(f"{label} = cRead(p_{label}, {label}.count)")


def plan_out(p: Plan, base: str) -> None:
    """Add the result argument."""
    if base in SCALARS:
        p.ret = SCALARS[base]
        p.setup.append(f"var out: {p.ret} = 0")
        p.result = "return out"
    else:
        p.ret = struct_name(base)
        p.setup.append(f"var out = {base}()")
        p.result = f"return {p.ret}(out)"
    p.call.append("&out")


def plan_param(p: Plan, ctype: str, name: str, nxt: str) -> bool:
    """Add one parameter to the plan; return True when the next parameter was used too."""
    label = camel(name)
    base = ctype.removeprefix("const ").removesuffix("*").strip()
    if "ErrorDetail" in ctype:
        p.detail = True
        p.call.append("&detail")
    elif name == "out":
        plan_out(p, base)
    elif base in ("RmCombustionThermo", "RmCombustionThermo_f32"):
        plan_thermo(p, ctype, label)
        return True
    elif ctype.startswith("RmCombustionSystem"):
        plan_system(p, ctype, label)
    elif ctype.endswith("*") and nxt == f"{name}_len":
        plan_array(p, base, name, ctype.startswith("const"))
        return True
    elif name in BOOLS:
        p.labels.append((label, "Bool"))
        p.call.append(f"{label} ? 1 : 0")
    elif ctype in SCALARS:
        p.labels.append((label, SCALARS[ctype]))
        p.call.append(label)
    else:
        p.labels.append((label, struct_name(ctype)))
        p.call.append(f"{label}.c")
    return False


def plan_info(proto: Proto) -> Plan:
    """Plan a function that has no error detail: it returns a code or a text."""
    p = Plan()
    for ctype, name in proto.params:
        p.labels.append((camel(name), swift_type(ctype)))
        p.call.append(camel(name))
    text = proto.ret.startswith("const")
    p.ret = "String" if text else "Int32"
    return p


def write_func(proto: Proto, plan: Plan) -> list[str]:
    """Write the body lines of a function from its plan."""
    lines = []
    lines.append("var detail = RmCombustionErrorDetail()")
    lines += plan.setup
    lines.append(f"let status = {proto.name}({', '.join(plan.call)})")
    lines += plan.after
    lines.append("try check(status, detail)")
    if plan.result:
        lines.append(plan.result)
    return lines


def propagate_counts(doc: str) -> tuple[int, int]:
    """Read the number of inputs and outputs from the header comment."""
    m = re.search(r"inputs \(([^)]*)\), (\d+) output", doc)
    if m is None:
        message = f"gen_swift: no input count in the comment {doc!r}"
        raise ValueError(message)
    return len(m[1].split(",")), int(m[2])


def propagate_func(proto: Proto) -> tuple[list[tuple[str, str]], list[str], str]:
    """Write a propagate function: the labels, the body and the result type."""
    single = proto.params[0][0].startswith("const float")
    t = "Float" if single else "Double"
    ctype = "float" if single else "double"
    n, m = propagate_counts(proto.doc)
    extra = [x for x in proto.params if x[1] in BOOLS]
    labels = [("value", f"[{t}]"), ("stdDev", f"[{t}]")]
    labels += [(camel(x[1]), "Bool") for x in extra]
    labels += [("corr", f"[{t}]? = nil"), ("gradient", "Bool = false")]
    call = ["p_value", "p_std", "p_corr"]
    call += [f"{camel(x[1])} ? 1 : 0" for x in extra]
    call += ["o_value", "o_std", "o_note", "o_grad", "&detail"]
    body = [
        f"guard value.count == {n}, stdDev.count == {n}, (corr?.count ?? {n * n}) == {n * n} else {{",
        '    throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")',
        "}",
        "var detail = RmCombustionErrorDetail()",
        "let p_value = cAlloc(value); defer { p_value.deallocate() }",
        "let p_std = cAlloc(stdDev); defer { p_std.deallocate() }",
        f"let p_corr_buffer = corr.map {{ cAlloc($0) }}; defer {{ p_corr_buffer?.deallocate() }}",
        "let p_corr = p_corr_buffer",
        f"let o_value = UnsafeMutablePointer<{ctype}>.allocate(capacity: {m})",
        "defer { o_value.deallocate() }",
        f"let o_std = UnsafeMutablePointer<{ctype}>.allocate(capacity: {m})",
        "defer { o_std.deallocate() }",
        f"let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: {m})",
        "defer { o_note.deallocate() }",
        f"let o_grad: UnsafeMutablePointer<{ctype}>? = gradient ? .allocate(capacity: {m * n}) : nil",
        "defer { o_grad?.deallocate() }",
        f"let status = {proto.name}({', '.join(call)})",
        "try check(status, detail)",
        f"return Propagated{'Float' if single else ''}(",
        f"    value: cRead(o_value, {m}), stdDev: cRead(o_std, {m}), note: cRead(o_note, {m}),",
        f"    gradient: o_grad.map {{ cRead($0, {m * n}) }})",
    ]
    return labels, body, f"Propagated{'Float' if single else ''}"


def strip_name(cname: str) -> tuple[str, str, bool]:
    """Return the base name, the form (plain, u or propagate) and the f32 flag."""
    core = cname.removeprefix(PREFIX)
    single = "_f32" in core
    core = core.replace("_f32", "")
    for suffix, form in (("_u", "u"), ("_propagate", "propagate")):
        if core.endswith(suffix):
            return core.removesuffix(suffix), form, single
    return core, "plain", single


def make_func(proto: Proto) -> Func:
    """Build the Swift function of one prototype."""
    base, form, single = strip_name(proto.name)
    if "ErrorDetail" not in "".join(c for c, _ in proto.params):
        plan = plan_info(proto)
        call = f"{proto.name}({', '.join(plan.call)})"
        body = info_body(call, plan.ret)
        labels, ret = plan.labels, plan.ret
    elif form == "propagate":
        labels, body, ret = propagate_func(proto)
    else:
        plan = Plan()
        ps = proto.params
        skip = False
        for i, (ctype, name) in enumerate(ps):
            if skip:
                skip = False
                continue
            nxt = ps[i + 1][1] if i + 1 < len(ps) else ""
            skip = plan_param(plan, ctype, name, nxt)
        body = write_func(proto, plan)
        labels, ret = plan.labels, plan.ret
    tag = form + ("32" if single else "")
    return Func(base, camel(base), labels, ret, body, proto.doc, proto.name, tag)


def info_body(call: str, ret: str) -> list[str]:
    """Write the body of a function that has no error detail."""
    if ret == "String":
        return [f"return String(cString: {call})"]
    return [f"return {call}"]


def func_source(f: Func) -> str:
    """Write the text of one Swift function."""
    args = ", ".join(f"{label}: {typ}" for label, typ in f.labels)
    head = f"public func {f.swift_name}({args}){' throws' if f.throws else ''}"
    if f.ret != "Void":
        head += f" -> {f.ret}"
    body = "\n".join("    " + line for line in f.body)
    return f"/// {f.doc}\n{head} {{\n{body}\n}}"
