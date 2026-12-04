"""Generate scalar MATLAB bindings from the C declarations using only the standard library."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"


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
            skipped.append(name)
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
                       f'{{{fields_c}}}, call_{name}}},')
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
        print("\n".join(skipped if options.list_skipped else
                        sorted(Path(p).stem for p in files if p.endswith(".m"))))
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
