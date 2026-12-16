// Native binding versus the TypeScript reference, same process, same machine.
//
//   node scripts/bench-binding.mjs [reference-dist-entry]

import { createRequire } from 'node:module';
import { pathToFileURL } from 'node:url';

const require = createRequire(import.meta.url);
const native = require('../bindings/node/index.js');

const arg = process.argv[2];
const refEntry = arg
  ? pathToFileURL(new URL(arg, `file://${process.cwd()}/`).pathname).href
  : new URL('../../range-proof/dist/index.js', import.meta.url).href;
const ref = await import(refEntry);

const ctx = 'ctx';
const VALUE = 1234567890;
const MIN = 0;
const MAX = 4294967295;

function time(fn, n) {
  for (let i = 0; i < 2; i++) fn();
  const t0 = process.hrtime.bigint();
  for (let i = 0; i < n; i++) fn();
  return Number(process.hrtime.bigint() - t0) / 1e6 / n;
}

function line(label, refMs, nativeMs) {
  console.log(
    `${label.padEnd(22)} ${refMs.toFixed(2).padStart(8)} ms  ${nativeMs.toFixed(2).padStart(7)} ms  ${(refMs / nativeMs).toFixed(0).padStart(4)}x`
  );
}

const proof = ref.createRangeProof(VALUE, MIN, MAX, ctx);

const refProve = time(() => ref.createRangeProof(VALUE, MIN, MAX, ctx), 8);
const nativeProve = time(() => native.createRangeProof(VALUE, MIN, MAX, ctx), 40);
const refVerify = time(() => ref.verifyRangeProof(proof, MIN, MAX, ctx), 8);
// The native verifier receives the reference's proof: a cross-implementation check.
const nativeVerify = time(() => native.verifyRangeProof(proof, MIN, MAX, ctx), 60);

console.log('operation              reference  native');
line('prove 32-bit', refProve, nativeProve);
line('verify 32-bit', refVerify, nativeVerify);
