# @ricemath/combustion

Combustion thermochemistry (chemical equilibrium, flame temperature, rocket performance) as a
WebAssembly module with a small ES-module wrapper. The module is packaged with the wrapper; the
package has no dependencies. The caller supplies all species data.

```sh
npm install @ricemath/combustion
```

Node 22 or later:

```js
import { load, CombustionError } from '@ricemath/combustion';

const m = await load(); // loads the packaged combustion.wasm
console.log(m.version);
console.log(m.f64.areaRatioFromMach(1.4, 2));
try {
  m.f64.areaRatioFromMach(1, 2);
} catch (error) {
  if (error instanceof CombustionError) console.log(error.code, error.input);
}
```

`load(bytes)` also accepts the bytes of the module (an ArrayBuffer or a view) or a compiled
`WebAssembly.Module`. In a browser, `load()` fetches `combustion.wasm` next to `combustion.js`.

All functions, arguments and results:
[docs/wasm.md](https://github.com/ricemath/ricemath-combustion-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`).
