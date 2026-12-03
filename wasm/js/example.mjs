import { readFileSync } from 'node:fs';
import { load, CombustionError } from './combustion.js';

const m = await load(readFileSync(process.argv[2]));
console.log(`solveDense = ${m.f64.solveDense(2, [2, 1, 1, 3], [8, 9]).b.join(', ')}`);
console.log(`equilibriumWorkLen = ${m.f64.equilibriumWorkLen(1, 2)}`);
console.log(`explosionPressureRatio = ${m.f64.explosionPressureRatio([1, 2], 300, [2, 2], 1200)}`);
console.log(`characteristicVelocity = ${m.f64.characteristicVelocity(1.4, 300, 3000)}`);
console.log(`arrheniusRate_f32 = ${m.f32.arrheniusRate(1e7, 0.5, 5000, 1200)}`);
try {
  m.f64.areaRatioFromMach(1, 2);
  throw new Error('expected invalid gamma to fail');
} catch (error) {
  if (!(error instanceof CombustionError)) throw error;
  console.log(`error: status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}
