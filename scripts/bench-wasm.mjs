// WebAssembly throughput, for comparison with the native binding.
import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';

const require = createRequire(import.meta.url);
const native = require('../bindings/wasm/js/native.js');
const ref = await import(new URL('../../range-proof/dist/index.js', import.meta.url).href);

function time(fn, n) {
  for (let i = 0; i < 2; i++) fn();
  const t0 = process.hrtime.bigint();
  for (let i = 0; i < n; i++) fn();
  return Number(process.hrtime.bigint() - t0) / 1e6 / n;
}

const proof = ref.createRangeProof(1234567890, 0, 4294967295, 'ctx');
const prove = time(() => native.createRangeProof(1234567890, 0, 4294967295, 'ctx'), 30);
const verify = time(() => native.verifyRangeProof(proof, 0, 4294967295, 'ctx'), 40);
console.log(`wasm prove 32-bit   ${prove.toFixed(2)} ms/op`);
console.log(`wasm verify 32-bit  ${verify.toFixed(2)} ms/op`);
