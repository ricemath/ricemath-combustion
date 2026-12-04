"""Generate MATLAB bindings from the C declarations using only the standard library."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"


def slice_binding(name, args, structs):
    """Generate typed adapters; pointer lengths and workspace stay inside the gateway."""
    inputs = [(t, n.lstrip("*")) for t, n in args[:-1]
              if not n.endswith("_len") and n not in {"*out", "*work"}]
    if name == "element_totals":
        inputs[-1] = ("size_t", "b_len")
    usage = ", ".join(n for _, n in inputs)
    lines = [f"static mxArray *slice_{name}(const mxArray **inputs, bool narrow) {{"]
    for narrow in (True, False):
        suffix, scalar = ("_f32", "float") if narrow else ("", "double")
        lines.append("    if (narrow) {" if narrow else "    else {")
        params, buffers = [], []
        for typ, raw in args[:-1]:
            var = raw.lstrip("*")
            idx = next((i for i, (_, n) in enumerate(inputs) if n == var), 0)
            source = f"inputs[{idx}]"
            if var.endswith("_len"):
                params.append(var)
            elif var == "out":
                kind = typ.replace("double", scalar)
                if kind in structs:
                    kind += suffix
                lines.append(f"        {kind} out;")
                params.append("&out")
            elif var == "work":
                lines.extend(["        size_t work_len = 0;",
                              "        raise_code(rm_combustion_equilibrium_work_len(system.b_len, system.thermo_len, &work_len, &detail), &detail);",
                              f"        {scalar} *work = mxCalloc(work_len ? work_len : 1, sizeof({scalar}));"])
                params.append("work")
            elif var == "b" and name == "element_totals":
                lines.extend([f"        size_t b_len = (size_t)checked_integer(scalar_input({source}), true);",
                              f"        {scalar} *b = mxCalloc(b_len ? b_len : 1, sizeof({scalar}));"])
                params.append("b")
                buffers.append("b")
            elif raw.startswith("*"):
                lines.append(f"        size_t {var}_len = mxGetNumberOfElements({source});")
                helper = "thermo_data" if "Thermo" in typ else "vector_input"
                lines.append(f"        {typ.replace('const ', '').replace('double', scalar) + (suffix if 'Thermo' in typ else '')} *{var} = {helper}({source}, narrow);")
                params.append(var)
                if not typ.startswith("const"):
                    buffers.append(var)
            elif typ == "RmCombustionSystem":
                lines.extend([f'        const mxArray *th = required_field({source}, 0, "thermo");',
                              f'        const mxArray *fm = required_field({source}, 0, "formula");',
                              f'        const mxArray *bt = required_field({source}, 0, "b");',
                              f"        RmCombustionSystem{suffix} system = {{thermo_data(th, narrow), mxGetNumberOfElements(th), vector_input(fm, narrow), mxGetNumberOfElements(fm), vector_input(bt, narrow), mxGetNumberOfElements(bt)}};"])
                params.append("system")
            elif typ == "RmCombustionOptions":
                lines.extend([f'        double limit = checked_integer(scalar_input(required_field({source}, 0, "max_iter")), true);',
                              '        if (limit > UINT32_MAX) { bad_input("max_iter exceeds uint32"); }',
                              f'        RmCombustionOptions{suffix} options = {{({scalar})scalar_input(required_field({source}, 0, "tol")), (uint32_t)limit}};'])
                params.append("options")
            else:
                value = f"scalar_input({source})"
                if typ == "size_t":
                    value = f"checked_integer({value}, true)"
                params.append(f"({typ.replace('double', scalar)}){value}")
        lines.insert(lines.index("    if (narrow) {" if narrow else "    else {") + 1,
                     "        RmCombustionErrorDetail detail = {0};")
        lines.extend([f"        int32_t code = rm_combustion_{name}{suffix}({', '.join(params)}, &detail);",
                      "        raise_code(code, &detail);"])
        output = next((t for t, n in args if n == "*out"), "")
        fields = structs.get(output, [])
        if fields:
            lines.append("        mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);")
            for field in fields:
                lines.append(f'        set_result(result, "{field}", numeric_result((double)out.{field}, narrow));')
            for buf in buffers:
                lines.append(f'        set_result(result, "{buf}", vector_result({buf}, {buf}_len, narrow));')
        else:
            result = f"vector_result({buffers[-1]}, {buffers[-1]}_len, narrow)" if buffers else "numeric_result((double)out, narrow)"
            lines.append(f"        mxArray *result = {result};")
        lines.extend(["        return result;", "    }"])
    lines.append("}")
    return inputs, usage, lines


def generate() -> tuple[dict[str, str], list[str]]:
    """Return generated paths and contents, and skipped slice/buffer/callback names."""
    header = (ROOT / "capi/include/ricemath_combustion.h").read_text()
    structs = dict(re.findall(r"typedef struct \{ ([^{}]+) \} (\w+);", header))
    structs = {name: re.findall(r"(?:double|uint32_t) (\w+);", body)
               for body, name in structs.items()}
    files = {"miss_hit.cfg": "enable: false\n"}
    table, entries, skipped = [], [], []
    for description, name, params in re.findall(
        r"/\* ([^*]+) \*/\nint32_t rm_combustion_(\w+)\(([^;]+)\);", header
    ):
        if not params.endswith("RmCombustionErrorDetail *detail"):
            continue
        args = [part.strip().rsplit(" ", 1) for part in params.split(",")]
        inputs, output = args[:-2], args[-2]
        if output[1] != "*out" or any(t not in {"double", "size_t", "int32_t"}
                                      for t, _ in inputs):
            inputs, usage, adapter = slice_binding(name, args, structs)
            table.extend(adapter)
            entries.append(f'    {{"{name}", {len(inputs)}, 0, {{NULL}}, NULL, slice_{name}}},')
            help_lines = [f"function result = {name}({usage})", f"% {name.upper()} {description}",
                          "% Slice inputs: real vectors in C row order; single selects f32.",
                          "% Thermo: struct array with t_low, t_high, eval(kind, t).",
                          "% System: struct with thermo, formula, b; options: tol, max_iter.",
                          "% Workspace is automatic; mutable n is returned in result.n.",
                          "% Dense solve returns b; element_totals takes an output count b_len.",
                          "% Buffers return as columns; other outputs retain C field names.",
                          "% Errors: ricemath:combustion:<C kind name>.", f"% {COPYRIGHT}",
                          f"result = ricemath_combustion_call('{name}', {{{usage}}});", "end", ""]
            files[f"+ricemath/+combustion/{name}.m"] = "\n".join(help_lines)
            continue
        fields = structs.get(output[0], [])
        table.append(f"static int32_t call_{name}(const double *a, bool narrow, "
                     "double *v, RmCombustionErrorDetail *detail) {\n    if (narrow) {")
        for narrow in (True, False):
            suffix = "_f32" if narrow else ""
            kind = output[0].replace("double", "float") if narrow else output[0]
            if narrow and fields:
                kind += suffix
            params_c = []
            for idx, (typ, _) in enumerate(inputs):
                cast = "float" if narrow and typ == "double" else typ
                source = f"checked_integer(a[{idx}], {str(typ == 'size_t').lower()})" \
                    if typ in {"size_t", "int32_t"} else f"a[{idx}]"
                params_c.append(source if cast == "double" else f"({cast})({source})")
            table.extend([f"        {kind} result;", (f"        int32_t code = rm_combustion_{name}"
                          f"{suffix}({', '.join(params_c)}, &result, detail);"),
                          "        if (code != 0) { return code; }"])
            convert = "(double)" if narrow or kind == "size_t" else ""
            table.extend(f"        v[{idx}] = {convert}result{'.' + field if field else ''};"
                         for idx, field in enumerate(fields or [""]))
            table.extend(["        return code;", "    } else {" if narrow else "    }\n}"])
        fields_c = ", ".join(f'"{field}"' for field in fields) or "NULL"
        entries.append(f'    {{"{name}", {len(inputs)}, {len(fields) or 1}, '
                       f'{{{fields_c}}}, call_{name}, NULL}},')
        usage = ", ".join(arg for _, arg in inputs)
        help_lines = [f"function result = {name}({usage})", f"% {name.upper()} {description}",
                      f"% Usage: result = ricemath.combustion.{name}({usage})",
                      "% Inputs: real arrays; singleton dimensions broadcast; single selects f32."]
        units = {"r_specific": "J/(kg K)", "t_c": "K", "t": "K", "ea_r": "K",
                 "a": "caller rate units / K^b", "kf": "caller rate units"}
        help_lines.extend(f"% {arg}: {units.get(arg, 'dimensionless')} ({typ})."
                          for typ, arg in inputs)
        help_lines.extend([f"% Output: {', '.join(fields) if fields else 'numeric array'}.",
                           "% Errors: ricemath:combustion:<C kind name>; C detail text.",
                           f"% {COPYRIGHT}",
                           f"result = ricemath_combustion_call('{name}', {usage});", "end", ""])
        files[f"+ricemath/+combustion/{name}.m"] = "\n".join(help_lines)
    table.extend(["static const Binding bindings[] = {", *entries, "};", ""])
    files["ricemath_combustion_mex_table.h"] = "\n".join(table)
    files["+ricemath/+combustion/version.m"] = (
        "function result = version()\n% VERSION Core library version.\n"
        "% Usage: result = ricemath.combustion.version(); no inputs; text output.\n"
        f"% {COPYRIGHT}\nresult = ricemath_combustion_call('version');\nend\n")
    return files, skipped


def main() -> int:
    """Write generated files or check their exact content, including stale files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--list-skipped", action="store_true")
    options = parser.parse_args()
    files, skipped = generate()
    if options.list or options.list_skipped:
        names = skipped if options.list_skipped else sorted(
            Path(p).stem for p in files if p.endswith(".m"))
        if names:
            print("\n".join(names))
        return 0
    stale = {str(p.relative_to(DEST)) for p in DEST.rglob("*") if p.is_file()} - files.keys()
    failed = False
    for name in sorted(files.keys() | stale):
        path = DEST / name
        actual = path.read_text() if path.exists() else ""
        expected = files.get(name, "")
        if options.check:
            if actual != expected or name in stale:
                print("".join(difflib.unified_diff(actual.splitlines(keepends=True),
                                                 expected.splitlines(keepends=True),
                                                 fromfile=str(path), tofile="generated/" + name)))
                print(f"Generated file differs: {name}")
                failed = True
        elif name in stale:
            path.unlink()
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(expected)
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
