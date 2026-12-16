// Parity harness for the WebAssembly build. Same expectations as the Node
// binding: identical proof bytes, and every tampered proof rejected.
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import assert from 'node:assert/strict';

const require = createRequire(import.meta.url);
const native = require('../js/native.js');
const { createRangeProofSeeded } = require('../js/testing.js');
const codec = require('../js/codec.js');
const vectors = JSON.parse(readFileSync(new URL('../../../vectors/range-proof-v1.json', import.meta.url)));

function canonical(proof) {
  const bit = (b) => ({ commitment: b.commitment, e0: b.e0, s0: b.s0, e1: b.e1, s1: b.s1 });
  return {
    commitment: proof.commitment,
    min: proof.min,
    max: proof.max,
    bits: proof.bits,
    lowerProof: proof.lowerProof.map(bit),
    upperProof: proof.upperProof.map(bit),
    lowerCommitment: proof.lowerCommitment,
    upperCommitment: proof.upperCommitment,
    sumBindingE: proof.sumBindingE,
    sumBindingS: proof.sumBindingS,
    commitBindingE: proof.commitBindingE,
    commitBindingS: proof.commitBindingS,
    context: proof.context ?? null,
  };
}

let checks = 0;

for (const c of vectors.cases) {
  const actual = createRangeProofSeeded(c.value, c.min, c.max, c.context, c.seed);
  assert.deepEqual(canonical(actual), canonical(c.proof), `${c.name}: proof bytes`);
  assert.equal(native.verifyRangeProof(actual, c.min, c.max, c.context), true, `${c.name}: verifies`);
  checks += 2;
}

for (const t of vectors.tampered) {
  assert.equal(native.verifyRangeProof(t.proof, 0, 255, 'tamper'), false, `${t.name}: must fail`);
  checks += 1;
}

for (const c of vectors.commitments) {
  const blind = BigInt('0x' + c.blinding);
  const actual = native.commit(c.value, blind);
  assert.equal(actual.commitment, c.commitment, `commitment ${c.value}`);
  assert.equal(native.verifyCommitment(c.commitment, c.value, c.blinding), true, `open ${c.value}`);
  checks += 2;
}

const age = native.createAgeRangeProof(25, '18+', 'subject');
assert.equal(native.verifyAgeRangeProof(age, '18+', 'subject'), true);
assert.equal(native.verifyAgeRangeProof(age, '18+', 'other'), false);
checks += 2;

const live = native.createRangeProof(42, 0, 255, 'ctx');
const live2 = native.createRangeProof(42, 0, 255, 'ctx');
assert.equal(native.verifyRangeProof(live, 0, 255, 'ctx'), true);
assert.notEqual(live.commitment, live2.commitment, 'live proofs must not repeat');
checks += 2;

assert.throws(() => native.createRangeProof(256, 0, 255), /Value is not within the specified range/);
assert.throws(() => native.createRangeProof(1.5, 0, 255), /safe integer/);
assert.equal(native.verifyRangeProof(live, 0, 256, 'ctx'), false);
// 0.5 truncates to 0 (live.min) and 8.5 to 8 under the old coercion, so these
// only fail now if the strictness actually holds.
assert.equal(native.verifyRangeProof(live, 0.5, 255, 'ctx'), false, 'fractional bound');
assert.equal(native.verifyRangeProof({ ...live, bits: 8.5 }, 0, 255, 'ctx'), false, 'fractional bits');
assert.throws(() => native.createAgeRangeProof(25, '18+', null), /Binding context/, 'null context throws on create');
const noCtx = native.createRangeProof(1, 0, 1);
assert.equal(native.verifyRangeProof(noCtx, 0, 1, null), false, 'null context is not none');
assert.throws(
  () => codec.encodeProof({ ...live, lowerProof: new Array(33).fill(live.lowerProof[0]) }),
  /exceed 32/,
  'oversized arrays rejected before allocation'
);
assert.throws(() => native.verifyCommitment(live.commitment, 42.5, '0'.repeat(63) + '1'), /safe integer/);
checks += 7;

// Non-canonical scalars are rejected by the codec, not reduced mod N.
assert.throws(() => codec.scalarBytes('ff'.repeat(32)), /Non-canonical/, 'codec rejects >= N');
assert.throws(() => codec.encodeProof({ ...live, bits: 8.5 }), /bits must be an integer/, 'codec rejects fractional bits');

// A leading U+FEFF in the context must survive the wasm decoder.
const bom = '\uFEFFctx';
const bomProof = native.createRangeProof(9, 0, 15, bom);
assert.equal(bomProof.context, bom, 'BOM preserved');
assert.equal(native.verifyRangeProof(bomProof, 0, 15, bom), true, 'BOM context verifies');
checks += 3;

// Serialisation and error classes mirror the reference.
assert.deepEqual(
  canonical(native.deserializeRangeProof(native.serializeRangeProof(live))),
  canonical(live),
  'serialise round trip'
);
assert.throws(
  () => native.deserializeRangeProof(JSON.stringify({ ...live, context: null })),
  /context must be a string/,
  'null context rejected'
);
try {
  native.createRangeProof(256, 0, 255);
  throw new Error('expected a throw');
} catch (error) {
  assert.ok(error instanceof native.ValidationError, 'validation error class');
}
checks += 3;

console.log(`wasm parity: ${checks} checks passed`);
