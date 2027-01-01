// Number forms must validate exact inputs before converting to JavaScript numbers.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load } from '../js/combustion.js';

const m = await load(await readFile(process.argv[2]));
assert.equal(typeof m.f64.areaRatioFromMachF32, 'function');
assert.equal(typeof m.f64.areaRatioFromMachRatio, 'function');
assert.throws(() => m.f64.areaRatioFromMachRatio(9007199254740993n, 1n));
console.log('number forms: scalar validation passed');
