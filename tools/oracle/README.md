# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy. The gate does not run them;
it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: the synthetic species (`all_species`), route O (each function in mpmath at 40 digits: closed forms, `lu_solve`, the element-potential equations by `findroot`, the roots in `t`, the throat by the slope of the mass flux), route S (a second calculation: quadrature of `cp`, Cramer's rule, the Gordon-McBride iteration, bisection, golden-section search) and route X (`numpy.linalg.solve`, `scipy.optimize.root`). |
| `gen_fixtures.py` | The grids, the input error rows, the scales and the tolerance rules. Writes `species.tsv`, `cases.tsv`, `cases_f32.tsv` and `MANIFEST`. It stops when routes O and S differ or when a row cannot be computed. |

Run from the repository root (about 80 seconds), with a Python that has the three packages:

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

`--density K` is an integer (default 1) that gives every sample grid K times the points, keeping today's points and putting new points between them; K = 1 writes the same fixture bytes as before, except the generator sha256 line of MANIFEST.
When K is greater than 1, `--out DIR` is required and the dense `species.tsv`, `cases.tsv`, `cases_f32.tsv` and `MANIFEST` are written to DIR, never over `tests/fixtures/`.

A change of `formulas.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails
until the generator is run again. Function rows do not run it and do not edit this directory.
