# pyrmathcombustion

Python package of [ricemath-combustion](https://github.com/ricemath/ricemath-combustion-rust):
combustion equilibrium, flame, reaction and rocket functions. The wheel holds the C library of the
Rust crate and calls it with ctypes. No species database is bundled: the caller gives the
thermodynamic coefficients.

```sh
pip install pyrmathcombustion
```

```python
import pyrmathcombustion
```

See `docs/python.md` of the repository for the API.
