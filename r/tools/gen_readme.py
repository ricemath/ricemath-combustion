"""Write r/README.md and r/man from docs/pages/functions.md.

Run `python3 -I r/tools/gen_readme.py`; `--check` fails when a written file is stale.
"""

import importlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
check_pages = importlib.import_module("check_pages")

TOP = """# Combustion functions for R

This library does combustion and rocket calculations. It gives mixture properties, chemical
equilibrium, flame temperature, reaction rates, shock and detonation states and rocket performance.
You give the species data. The library holds none.

@LANGUAGES@

## Install

You need R, a C compiler and Rust. This works on Linux and macOS.

```sh
git clone https://github.com/ricemath/ricemath-combustion
cd ricemath-combustion
cargo build --release -p ricemath-combustion-capi
export RICEMATH_COMBUSTION_INCLUDE="$PWD/capi/include"
export RICEMATH_COMBUSTION_LIB="$PWD/target/release/libricemath_combustion_capi.a"
R CMD INSTALL r
```

## Example

This solves two linear equations. The matrix is given row by row.

```r
library(ricemathcombustion)
solve_dense(2, c(2, 0, 0, 4), c(6, 8))
```

Output:

```
[1] 3 2
```

## Species data

Where a function takes `species`, give a list. Each entry is one species:
`list(t_low = 200, t_high = 6000, eval = function(kind, t) ...)`.
The temperatures are in kelvin. `kind` is 0 for cp/R, 1 for h/(R t), 2 for s/R and 3 for g/(R t).
`eval` returns one number with no unit.

A `formula` matrix is a vector, row by row: one row for each element, one column for each species.

## How to read an error

A call that the library rejects raises an R error of class `ricemath_combustion_error`.
R does not stop. The error has these parts:

- `kind`: for example `InvalidInput`, `OutOfRange`, `NoSolution`, `NoConvergence` or `Singular`.
- `field`: the name of the input that is wrong.
- `reason`: what is wrong with it.

```r
e <- tryCatch(characteristic_velocity(1, 287, 3000),
  ricemath_combustion_error = function(e) e)
e$kind
e$field
```

## Functions

Each function also takes `single = TRUE` to calculate in single precision.
The function `library_version()` gives the version of the C library.
The solver functions also take `tol` (no unit) and `max_iter` (a count).
"""

BOTTOM = """## Numbers with an uncertainty

Plain calls do not change. If you also have measurements with a standard deviation, give \
an object of the S3 class `uncertain` instead of a number, in any argument. The package \
only needs the class name and the accessors `nominal` and `std_dev`, and has no import of \
the class.

```r
plain <- area_ratio_from_mach(1.4, 2)
measured <- area_ratio_from_mach(1.4, uncertain(2, 0.1)) # mach = 2 +/- 0.1
```

The value of the uncertain result is the plain result. The result is made with the \
operators of your objects, so correlations are kept. Near a limit of an input (within 2 \
standard deviations) the call gives the result and a warning of class \
`ricemath_near_limit` that names the input. A field that is not available is `NA`, and \
`unavailable` gives the reason. A standard deviation that is negative, infinite or NaN is \
an error that names `std_dev`.

## Release notes

0.1.0: first version of the R package.

[Source folder](https://github.com/ricemath/ricemath-combustion/tree/main/r)

@FOOTER@
"""



def equilibrium_sections() -> dict[str, str]:
    """Native R calls whose printed outputs are checked in test-replay.R."""
    entries = {
        "equilibrium_newton_work_len": ("Count Newton work values.", "1, 1", "14"),
        "equilibrium_derivatives_work_len": ("Count derivative work values.", "1, 1", "14"),
        "equilibrium_condensed_work_len": ("Count phase work values.", "2, 3", "68"),
        "equilibrium_ions_work_len": ("Count ion work values.", "1, 3", "54"),
        "equilibrium_newton_tp": ("Solve at fixed temperature and pressure.",
            "sp, 1, 1, 1500, 1", "1500"),
        "equilibrium_newton_hp": ("Solve at fixed enthalpy and pressure.",
            "sp, 1, 1, 5250, 1, 1000", "1500"),
        "equilibrium_newton_sp": ("Solve at fixed entropy and pressure.",
            "sp, 1, 1, 3.5 * log(1500), 1, 1000", "1500"),
        "equilibrium_derivatives": ("Find heat capacity and sound gamma at equilibrium.",
            "sp, 1, 1, 1500, 1", "1.400000"),
        "equilibrium_sound_speed": ("Find sound speed at equilibrium.",
            "sp, 1, 1, 1500, 1, .028", "789.6738"),
        "equilibrium_condensed_tp": ("Find gas and pure liquid or solid amounts.",
            "lapply(c(0, 0, -1), phase), c(1, 0, 1, 0, 1, 0), c(2, 1), 2, 1000, 1", "1.418023"),
        "equilibrium_ions_tp": ("Find gas amounts with zero total charge.",
            "lapply(c(0, 1, 0), phase), c(1, 1, 0), 2, c(0, 1, -1), 2, 1000, 1", "1.037191"),
    }
    sections = {}
    for name, (meaning, args, expected) in entries.items():
        call = f"{name}({args})"
        if name.endswith("work_len"):
            result = "A count of float values, not bytes. Inputs are element and species counts."
            expression = f'cat({call}, "\\n", sep = "")'
        else:
            result = ("A list with mol amounts in `n`. Equilibrium results give `t` in K, "
                "`n_total` in mol and `iterations`. Derivatives give `cp_r`, `cv_r` in mol, "
                "`dlnv_dlnt`, `dlnv_dlnp`, `gamma` and `gamma_s` without units, and "
                "an `equilibrium` record. Sound speed is `value` in m/s.")
            field, fmt = "$t", "%.0f"
            if name == "equilibrium_derivatives":
                field, fmt = "$gamma_s", "%.6f"
            elif name == "equilibrium_sound_speed":
                field, fmt = "$value", "%.4f"
            elif name == "equilibrium_condensed_tp":
                field, fmt = "$n[3]", "%.6f"
            elif name == "equilibrium_ions_tp":
                field, fmt = "$n[2]", "%.6f"
            expression = f'cat(sprintf("{fmt}\\n", {call}{field}))'
        sections[name] = (f"### {name}\n\n**In plain words:** {meaning}\n\n"
            f"```r\n# Equilibrium example\n{expression}\n```\n\n"
            f"```text\n{expected}\n```\n\n**Result:** {result}\n\n"
            "**Inputs and errors:** Use the setup, units and errors above.\n"
            "**Options:** After the plain call, set `tol`, `max_iter` or `single = TRUE`. "
            "Counts only take `single`; workspace is automatic.\n")
    return sections


EQUILIBRIUM_SETUP = r"""
## Equilibrium example setup

These callbacks describe synthetic species. Run this setup before the examples below.

Inputs are species callbacks, row-major atom counts and element totals in mol for
solver calls; work-length calls take element and species counts. Temperature and
starting temperature are in K, pressure is a positive reference ratio, enthalpy/R
is in mol K and entropy/R in mol. Molar masses are in kg/mol. Gas species precede
pure phases; charges are integers and the electron index starts at zero.

Invalid inputs raise `ricemath_combustion_error`; temperatures must fit all species
data. Solvers can report singular constraints or nonconvergence. Callback failures
return NaN; no R exception crosses C.

```r
# Equilibrium example
library(ricemathcombustion)
sp <- list(list(t_low = 200, t_high = 6000, eval = function(kind, t) {
  c(3.5, 3.5, 3.5 * log(t), 3.5 * (1 - log(t)))[kind + 1L]
}))
phase <- function(g) list(t_low = 200, t_high = 6000, eval = function(kind, t) {
  c(0, 0, -g, g)[kind + 1L]
})
```

"""

def exported() -> list[str]:
    """Return the names that r/NAMESPACE exports."""
    text = (ROOT / "r/NAMESPACE").read_text(encoding="utf-8")
    return re.findall(r"^export\((\w+)\)$", text, re.MULTILINE)


def generate() -> dict[Path, str]:
    """Return each file to write with its text."""
    page = (ROOT / check_pages.FUNCTIONS).read_text(encoding="utf-8")
    names = exported()
    known = {check_pages.norm(n): n for n in names}
    native = equilibrium_sections()
    parts, seen = [EQUILIBRIUM_SETUP], set()
    for match in re.finditer(r"^### (.+?)\s*$(.*?)(?=^#{1,3} |\Z)", page, re.MULTILINE | re.DOTALL):
        key = check_pages.norm(match.group(1).strip("` "))
        key = key if key in known else key.removeprefix("new")
        if key in known and key not in seen:
            seen.add(key)
            name = known[key]
            section = native.get(name, f"### {name}\n\n{match.group(2).strip()}\n")
            if name in native:
                description = re.search(r"\*\*In plain words:\*\* [^\n]+", match.group(2))
                if description:
                    plain_words = description.group(0)
                    section = re.sub(r"\*\*In plain words:\*\* [^\n]+",
                        lambda _, text=plain_words: text, section, count=1)
            parts.append(section)
    for name, section in native.items():
        if check_pages.norm(name) not in seen:
            parts.append(section)
    lib = (ROOT / "src/lib.rs").read_text(encoding="utf-8")
    missing = sorted(n for n in check_pages.root_functions(lib) if check_pages.norm(n) not in seen)
    if missing:
        parts.append(f"Not in this language: {', '.join(missing)}\n")
    top = TOP.replace("@LANGUAGES@", check_pages.LANGUAGES)
    bottom = BOTTOM.replace("@FOOTER@", check_pages.FOOTER)
    aliases = "".join(f"\\alias{{{n}}}\n" for n in names)
    man = ("% Generated by python3 -I r/tools/gen_readme.py. Do not edit by hand.\n"
           "\\name{ricemathcombustion-functions}\n" + aliases
           + "\\title{Combustion functions}\n"
           "\\description{Calls of the ricemath-combustion C library. The page r/README.md of the\n"
           "source repository gives each function with its inputs, units and result.}\n")
    text = "\n".join([top, *parts, bottom]).replace("(../guide/", "(../docs/guide/")
    return {ROOT / "r/README.md": text,
            ROOT / "r/man/ricemathcombustion-functions.Rd": man}


def main() -> None:
    """Write the files, or with `--check` fail when one is stale."""
    files = generate()
    if "--check" in sys.argv:
        stale = [str(p) for p, t in files.items()
                 if not p.exists() or p.read_text(encoding="utf-8") != t]
        if stale:
            sys.exit("gen_readme: stale files: " + ", ".join(stale))
        print("gen_readme: ok")
        return
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    print("gen_readme: wrote " + ", ".join(p.name for p in files))


if __name__ == "__main__":
    main()
