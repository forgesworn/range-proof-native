// Reference benchmark: the TypeScript implementation, for comparison with
// `cargo run --release --example bench`.
//
//   node scripts/bench-reference.mjs [dist-entry]
//
// Defaults to ../../range-proof/dist/index.js relative to this script. Point it
// at a built checkout with runtime dependencies installed (npm install
// --omit=dev).

import { pathToFileURL } from 'node:url';
import { resolve } from 'node:path';

const arg = process.argv[2];
const entry = arg
  ? pathToFileURL(resolve(arg)).href
  : new URL('../../range-proof/dist/index.js', import.meta.url).href;

const { createRangeProof, verifyRangeProof, createAgeRangeProof } = await import(entry);
const N = Number(process.env.N ?? 20);

function time(label, fn, n = N) {
  for (let i = 0; i < Math.max(2, n >> 2); i++) fn();
  const t0 = process.hrtime.bigint();
  for (let i = 0; i < n; i++) fn();
  const ms = Number(process.hrtime.bigint() - t0) / 1e6 / n;
  console.log(`${label.padEnd(34)} ${ms.toFixed(2)} ms/op`);
}

const big = createRangeProof(1234567890, 0, 4294967295, 'ctx');
const small = createAgeRangeProof(25, '18+', 'subject');
console.log(`32-bit range: bits=${big.bits}, bit proofs=${big.lowerProof.length * 2}`);
time('prove 32-bit range', () => createRangeProof(1234567890, 0, 4294967295, 'ctx'), Math.max(5, N >> 1));
time('verify 32-bit range', () => verifyRangeProof(big, 0, 4294967295, 'ctx'));
console.log(`18+ range: bits=${small.bits}`);
time('prove 18+ (132 range)', () => createAgeRangeProof(25, '18+', 'subject'));
time('verify 18+', () => verifyRangeProof(small, 18, 150, 'subject'));
