# Source register

Every public function of the crate shows where its method comes from and how it works inside. The files:

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the publication data were checked and the date, or "no". It proves the publication data only, not that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading anchor>`; `refs` = list of `{work, locator, read, via, role}`; `note`; for a same-as entry `of` = the plain function.
  - `read` is `direct`, `via` (then `via` = the key of the work that was read) or `none`. `role` is `formula`, `algorithm`, `constants`, `range` or `see-also`.
  - `kind` is `published`, `textbook`, `derived` (this repository derives it), `definition`, `algorithm`, `constants` or `same-as` (a bulk, `_u`, `_into` or typed form; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation with symbols and units, the steps the code does, the valid range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete. `first-gaps.txt`: the names at the start; it only gets shorter.

A function is complete when it is `definition` or `derived`, with the definition or a full derivation from stated starting equations in its section; or another kind with one ref that has a locator and `read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived. A work that nobody read has `read: none` and `locator: "missing"`.

Never invent a reference, a page or an equation. A free paper gives the formula, not the right to copy its text, tables or figures. A paid standard is not used.

`python3 -I tools/bibliography.py --write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc and the README line. `--check` fails, with the name and what to write, when an entry or a gap line is wrong or when a written file differs from what `--write` gives. A spec citation with `work: <key>` must name a work of `works.toml` and may not say more than the register.
