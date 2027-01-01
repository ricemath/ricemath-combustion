"""Write the Swift wrapper files and the function table of the page from the C headers.

Standard library only. Run it with no argument to write the files. Run it with `--check` to
find a difference between the files and the generated text: a difference is an error.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from gen_kotlin import read_functions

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


def plan_array(p: Plan, base: str, name: str, *, const: bool) -> None:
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
        p.call.append("&detail")
    elif name == "out":
        plan_out(p, base)
    elif base in ("RmCombustionThermo", "RmCombustionThermo_f32"):
        plan_thermo(p, ctype, label)
        return True
    elif ctype.startswith("RmCombustionSystem"):
        plan_system(p, ctype, label)
    elif ctype.endswith("*") and nxt == f"{name}_len":
        plan_array(p, base, name, const=ctype.startswith("const"))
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
    n, m = propagate_counts(proto.doc)
    extra = [x for x in proto.params if x[1] in BOOLS]
    labels = [("value", f"[{t}]"), ("stdDev", f"[{t}]")]
    labels += [(camel(x[1]), "Bool") for x in extra]
    labels += [("corr", f"[{t}]? = nil"), ("gradient", "Bool = false")]
    call = ["p_value", "p_std", "p_corr"]
    call += [f"{camel(x[1])} ? 1 : 0" for x in extra]
    call += ["o_value", "o_std", "o_note", "o_grad", "&detail"]
    body = [
        f"guard value.count == {n}, stdDev.count == {n},",
        f"    (corr?.count ?? {n * n}) == {n * n} else {{",
        '    throw CombustionError(kind: .invalidInput, field: "value", reason: "wrong length")',
        "}",
        "var detail = RmCombustionErrorDetail()",
        "let p_value = cAlloc(value); defer { p_value.deallocate() }",
        "let p_std = cAlloc(stdDev); defer { p_std.deallocate() }",
        "let p_corr = corr.map { cAlloc($0) }",
        "defer { p_corr?.deallocate() }",
        f"let o_value = UnsafeMutablePointer<{t}>.allocate(capacity: {m})",
        "defer { o_value.deallocate() }",
        f"let o_std = UnsafeMutablePointer<{t}>.allocate(capacity: {m})",
        "defer { o_std.deallocate() }",
        f"let o_note = UnsafeMutablePointer<Int32>.allocate(capacity: {m})",
        "defer { o_note.deallocate() }",
        f"let o_grad: UnsafeMutablePointer<{t}>? = gradient ? .allocate(capacity: {m * n}) : nil",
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
    name = camel(base) + ("Propagate" if form == "propagate" else "")
    func = Func(base, name, labels, ret, body, proto.doc, proto.name, tag)
    func.throws = any("ErrorDetail" in c for c, _ in proto.params)
    return func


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


SUPPORT = """import CRiceMathCombustion

/// The quantities that a species function gives, for the first argument of the function.
public enum Quantity {
    /// Heat capacity at constant pressure divided by R.
    public static let cpR: Int32 = 0
    /// Enthalpy divided by R T.
    public static let hRT: Int32 = 1
    /// Entropy divided by R.
    public static let sR: Int32 = 2
    /// Gibbs energy divided by R T.
    public static let gRT: Int32 = 3
}

/// An error of the library: the kind, the position of the input at fault and the text.
public struct CombustionError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The status code of the C library.
    public let code: Int32
    /// The position of the input at fault, counted from 1; 0 when no input is at fault.
    public let argument: Int
    /// The name of the input at fault.
    public let field: String
    /// The reason in words.
    public let reason: String
    /// The expected count, when the library gives it.
    public let expected: UInt64?
    /// The count that was found, when the library gives it.
    public let found: UInt64?
    /// The index of the item at fault, when the library gives it.
    public let index: UInt64?
    /// The expected value, when the library gives it.
    public let expectedValue: Double?
    /// The value that was found, when the library gives it.
    public let foundValue: Double?

    init(code: Int32, detail: RmCombustionErrorDetail) {
        self.code = code
        kind = ErrorKind(rawValue: code & 0xFF) ?? .unknownError
        argument = Int(code >> 8)
        field = cText(detail.field)
        reason = cText(detail.reason)
        expected = detail.set & 1 != 0 ? detail.expected : nil
        found = detail.set & 2 != 0 ? detail.found : nil
        index = detail.set & 4 != 0 ? detail.index : nil
        expectedValue = detail.set & 8 != 0 ? detail.expected_value : nil
        foundValue = detail.set & 16 != 0 ? detail.found_value : nil
    }

    init(kind: ErrorKind, field: String, reason: String) {
        self.kind = kind
        code = kind.rawValue
        argument = 0
        self.field = field
        self.reason = reason
        expected = nil
        found = nil
        index = nil
        expectedValue = nil
        foundValue = nil
    }

    public var description: String {
        "\\(kind): \\(field): \\(reason)"
    }
}

func cText<T>(_ tuple: T) -> String {
    withUnsafeBytes(of: tuple) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
}

func check(_ status: Int32, _ detail: RmCombustionErrorDetail) throws {
    if status != 0 {
        throw CombustionError(code: status, detail: detail)
    }
}

func cAlloc<E>(_ values: [E]) -> UnsafeMutablePointer<E> {
    let pointer = UnsafeMutablePointer<E>.allocate(capacity: max(values.count, 1))
    values.withUnsafeBufferPointer { buffer in
        if let base = buffer.baseAddress {
            pointer.initialize(from: base, count: values.count)
        }
    }
    return pointer
}

func cRead<E>(_ pointer: UnsafeMutablePointer<E>, _ count: Int) -> [E] {
    Array(UnsafeBufferPointer(start: pointer, count: count))
}

/// The result of a `Propagate` call.
public struct Propagated: Sendable {
    /// The value of each output.
    public let value: [Double]
    /// The standard deviation of each output.
    public let stdDev: [Double]
    /// The note of each output; 0 means nothing to report.
    public let note: [Int32]
    /// The partial derivatives, outputs by inputs, row by row; nil when not asked for.
    public let gradient: [Double]?
}

/// The result of a `Propagate` call in `Float`.
public struct PropagatedFloat: Sendable {
    /// The value of each output.
    public let value: [Float]
    /// The standard deviation of each output.
    public let stdDev: [Float]
    /// The note of each output; 0 means nothing to report.
    public let note: [Int32]
    /// The partial derivatives, outputs by inputs, row by row; nil when not asked for.
    public let gradient: [Float]?
}

extension MeasuredResult {
    /// The kind of the note: 0 nothing, 1 near a limit, 2 not available.
    public var noteKind: Int { Int(note & 0xFF) }
    /// The position of the input that the note names, counted from 0; nil when there is none.
    public var noteInput: Int? { note >> 8 == 0 ? nil : Int(note >> 8) - 1 }
}

extension MeasuredResultFloat {
    /// The kind of the note: 0 nothing, 1 near a limit, 2 not available.
    public var noteKind: Int { Int(note & 0xFF) }
    /// The position of the input that the note names, counted from 0; nil when there is none.
    public var noteInput: Int? { note >> 8 == 0 ? nil : Int(note >> 8) - 1 }
}

extension Measured {
    /// An input with no uncertainty.
    public static func exact(_ value: Double) -> Measured { Measured(value: value, stdDev: 0) }
}

extension MeasuredFloat {
    /// An input with no uncertainty.
    public static func exact(_ value: Float) -> MeasuredFloat {
        MeasuredFloat(value: value, stdDev: 0)
    }
}
"""

SCALAR_TEMPLATE = """
final class ThermoBox{S}: @unchecked Sendable {
    let eval: @Sendable (Int32, {T}) -> {T}
    init(_ eval: @escaping @Sendable (Int32, {T}) -> {T}) { self.eval = eval }
}

/// A species: the range of temperature in K and a function that gives one quantity.
public struct Thermo{S}: Sendable {
    /// The lowest temperature in K.
    public var tLow: {T}
    /// The highest temperature in K.
    public var tHigh: {T}
    /// The function: the quantity (see `Quantity`) and the temperature in K give the value.
    public var eval: @Sendable (Int32, {T}) -> {T}

    public init(tLow: {T}, tHigh: {T}, eval: @escaping @Sendable (Int32, {T}) -> {T}) {
        self.tLow = tLow
        self.tHigh = tHigh
        self.eval = eval
    }
}

/// A set of species, with the formula matrix and the element totals.
public struct System{S}: Sendable {
    /// The species.
    public var thermo: [Thermo{S}]
    /// The formula matrix, element by element, row by row.
    public var formula: [{T}]
    /// The moles of each element.
    public var b: [{T}]

    public init(thermo: [Thermo{S}], formula: [{T}], b: [{T}]) {
        self.thermo = thermo
        self.formula = formula
        self.b = b
    }
}

final class CThermo{S} {
    let pointer: UnsafeMutablePointer<RmCombustionThermo{F}>
    let count: Int
    private let boxes: [Unmanaged<ThermoBox{S}>]

    init(_ list: [Thermo{S}]) {
        let p = UnsafeMutablePointer<RmCombustionThermo{F}>.allocate(capacity: max(list.count, 1))
        var held: [Unmanaged<ThermoBox{S}>] = []
        for (i, item) in list.enumerated() {
            let box = Unmanaged.passRetained(ThermoBox{S}(item.eval))
            held.append(box)
            (p + i).initialize(to: RmCombustionThermo{F}(
                ctx: box.toOpaque(), t_low: item.tLow, t_high: item.tHigh,
                eval: { context, quantity, t in
                    guard let context else { return .nan }
                    return Unmanaged<ThermoBox{S}>.fromOpaque(context).takeUnretainedValue()
                        .eval(quantity, t)
                }))
        }
        pointer = p
        boxes = held
        count = list.count
    }

    deinit {
        for box in boxes { box.release() }
        pointer.deallocate()
    }
}

final class CSystem{S} {
    let thermo: CThermo{S}
    let formula: UnsafeMutablePointer<{T}>
    let b: UnsafeMutablePointer<{T}>
    let value: RmCombustionSystem{F}

    init(_ system: System{S}) {
        let h = CThermo{S}(system.thermo)
        let f = cAlloc(system.formula)
        let e = cAlloc(system.b)
        thermo = h
        formula = f
        b = e
        value = RmCombustionSystem{F}(
            thermo: UnsafePointer(h.pointer), thermo_len: h.count,
            formula: UnsafePointer(f), formula_len: system.formula.count,
            b: UnsafePointer(e), b_len: system.b.count)
    }

    deinit {
        formula.deallocate()
        b.deallocate()
    }
}
"""


def support_source() -> str:
    """Write the support file: errors, species and the memory helpers."""
    text = HEADER + SUPPORT
    for suffix, scalar, tag in (("", "Double", ""), ("Float", "Float", "_f32")):
        part = SCALAR_TEMPLATE.replace("{S}", suffix).replace("{T}", scalar)
        text += part.replace("{F}", tag)
    return text


def resolve(funcs: list[Func]) -> None:
    """Give a Float suffix to a function with the same signature as an earlier one."""
    seen: set[tuple[str, ...]] = set()
    for f in funcs:
        key = (f.swift_name, *(f"{label}:{typ}" for label, typ in f.labels))
        if key in seen:
            f.swift_name += "Float"
            key = (f.swift_name, *(f"{label}:{typ}" for label, typ in f.labels))
        seen.add(key)


def swift_files(headers: list[str]) -> tuple[dict[str, str], list[Func]]:
    """Write the text of each generated Swift file."""
    text = "\n".join(headers)
    # The forms of this language come with its own task; orphan names remain errors.
    names = set(re.findall(r"\b(rm_combustion_\w+)\(", text))
    excluded = {
        n
        for n in names
        if re.sub(r"_(ratio|i64)$", "", n) in names and re.sub(r"_(ratio|i64)$", "", n) != n
    }
    text = "\n".join(
        line
        for line in text.splitlines()
        if not any(f" {name}(" in line for name in excluded)
        and not line.startswith("/* The ratio form of rm_combustion_")
        and not line.startswith("/* The i64 form of rm_combustion_")
    )
    text = re.sub(r"^typedef struct \{[^\n]*\} rm_ratio;\n", "", text, flags=re.MULTILINE)
    structs = read_structs(text)
    funcs = [make_func(p) for p in read_protos(text)]
    resolve(funcs)
    types = HEADER + "import CRiceMathCombustion\n\n" + kinds_source(read_kinds(text)) + "\n\n"
    types += "\n\n".join(struct_source(s) for s in structs) + "\n"
    body = HEADER + "import CRiceMathCombustion\n\n"
    body += "\n\n".join(func_source(f) for f in funcs) + "\n"
    files = {"Support.swift": support_source(), "Types.swift": types, "Functions.swift": body}
    return files, funcs


def cell(text: str) -> str:
    """Make text safe for a table cell."""
    return text.replace("|", "/")


def signature(f: Func) -> str:
    """Write the Swift signature of a function for the page."""
    args = ", ".join(f"{label}: {typ}" for label, typ in f.labels)
    return f"func {f.swift_name}({args}){' throws' if f.throws else ''} -> {f.ret}"


def page_block(funcs: list[Func], info: dict[str, dict[str, str]]) -> str:
    """Write the function table and the function sections of the page."""
    by_key = {flat(k): v for k, v in info.items() if "::" not in k}
    groups: dict[str, list[Func]] = {}
    for f in funcs:
        groups.setdefault(f.base, []).append(f)
    table = ["| Function | Inputs | Result |", "| --- | --- | --- |"]
    sections = []
    used = set()
    for base, group in groups.items():
        first = group[0]
        item = by_key.get(flat(base), {})
        if item:
            used.add(flat(base))
        inputs = item.get("Inputs") or first.doc
        result = item.get("Result") or "See the description."
        forms = {f.form for f in group}
        also = []
        if any(x.endswith("32") for x in forms):
            also.append("`Float`")
        if "u" in forms or "u32" in forms:
            also.append("`Measured` (result `MeasuredResult`)")
        if "propagate" in forms or "propagate32" in forms:
            also.append(f"`{first.swift_name}Propagate` (arrays and a correlation matrix)")
        tail = f" Also: {', '.join(also)}." if also else ""
        table.append(f"| `{first.swift_name}` | {cell(inputs)} | {cell(result)}{tail} |")
        if item.get("In plain words"):
            sections.append(
                f"### {first.swift_name}\n\n**In plain words:** {item['In plain words']}\n\n"
                f"**Swift:**\n\n`{signature(first)}`\n\n**Inputs:** {inputs}\n\n"
                f"**Result:** {result}\n"
            )
    left = sorted(k for k in info if flat(k) not in used)
    tail_line = "Not in this language: " + ", ".join(f"`{k}`" for k in left) + "\n"
    return "\n".join(table) + "\n\n" + "\n".join(sections) + "\n" + (tail_line if left else "")


def splice(page: str, block: str) -> str:
    """Put the generated block between the swift marker comments of the page."""
    head, _, rest = page.partition(BEGIN)
    _, _, tail = rest.partition(END)
    return f"{head}{BEGIN}\n\n{block}\n{END}{tail}"


def main(argv: list[str]) -> int:
    """Write the files, or with `--check` compare them. Return the exit code."""
    files, funcs = swift_files([h.read_text(encoding="utf-8") for h in HEADERS])
    info = read_functions(FUNCTIONS.read_text(encoding="utf-8"))
    wanted = {SRC / n: t for n, t in files.items()}
    wanted[PAGE] = splice(PAGE.read_text(encoding="utf-8"), page_block(funcs, info))
    bad = 0
    for path, text in wanted.items():
        have = path.read_text(encoding="utf-8") if path.exists() else None
        if "--check" in argv:
            if have != text:
                print(f"gen_swift: {path} differs from the generated text")
                bad = 1
        elif have != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
