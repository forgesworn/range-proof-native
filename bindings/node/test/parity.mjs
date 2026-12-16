// Parity harness for the Node binding: every proof must equal the TypeScript
// reference byte for byte, and every tampered proof must fail.
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import assert from 'node:assert/strict';

const require = createRequire(import.meta.url);
const native = require('../index.js');
const { createRangeProofSeeded } = require('../testing.js');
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
    context: proof.context,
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

// Context binding through the convenience API.
const age = native.createAgeRangeProof(25, '18+', 'subject');
assert.equal(native.verifyAgeRangeProof(age, '18+', 'subject'), true);
assert.equal(native.verifyAgeRangeProof(age, '18+', 'other'), false);
assert.equal(native.verifyAgeRangeProof(age, '21+', 'subject'), false);
checks += 3;

// A live proof from the OS RNG must verify and must differ from a seeded one.
const live = native.createRangeProof(42, 0, 255, 'ctx');
const live2 = native.createRangeProof(42, 0, 255, 'ctx');
assert.equal(native.verifyRangeProof(live, 0, 255, 'ctx'), true);
assert.notEqual(live.commitment, live2.commitment, 'live proofs must not repeat');
checks += 2;

// Rejections.
assert.throws(() => native.createRangeProof(256, 0, 255), /Value is not within the specified range/);
assert.throws(() => native.createRangeProof(1.5, 0, 255), /safe integer/);
assert.throws(() => native.commit(1, 0n), /non-zero/);
assert.throws(() => native.createRangeProof(1, 0, 1, null), /Binding context/);
assert.equal(native.verifyRangeProof(live, 0, 256, 'ctx'), false);
checks += 5;

// Malformed metadata must not be coerced into a valid verification. Each case
// is chosen so that the old coercing behaviour would have returned true:
// 0.5 truncates to live.min (0), NaN clamps to 0, 8.5 truncates to 8.
assert.equal(native.verifyRangeProof(live, 0.5, 255, 'ctx'), false, 'fractional bound');
assert.equal(native.verifyRangeProof({ ...live, min: NaN }, 0, 255, 'ctx'), false, 'NaN min');
assert.equal(native.verifyRangeProof({ ...live, bits: 8.5 }, 0, 255, 'ctx'), false, 'fractional bits');
assert.equal(native.verifyRangeProof({}, 0, 255, 'ctx'), false, 'empty object');
checks += 4;

// An absent context is omitted, not null, and a null context is not "none".
const noCtx = native.createRangeProof(1, 0, 1);
assert.equal(Object.hasOwn(noCtx, 'context'), false, 'context omitted when unbound');
assert.equal(native.verifyRangeProof(noCtx, 0, 1), true, 'contextless verifies');
assert.equal(native.verifyRangeProof(noCtx, 0, 1, null), false, 'null context is not none');
checks += 3;

// verifyCommitment throws on malformed arguments, as the reference does.
const c42 = native.commit(42, 1n);
assert.throws(() => native.verifyCommitment(c42.commitment, 42.5, '0'.repeat(63) + '1'), /safe integer/);
assert.throws(() => native.verifyCommitment(42, 42, '0'.repeat(63) + '1'), /must be a string/);
assert.equal(native.verifyCommitment(c42.commitment, 42, '0'.repeat(63) + '1'), true);
checks += 3;

// Odd-length scalar hex is right-aligned, as BigInt('0x'+hex) is.
for (const [blinding, expected] of [[1n, true], [16n, false]]) {
  const c = native.commit(13, blinding);
  assert.equal(native.verifyCommitment(c.commitment, 13, '1'), expected, `hex "1" blinding ${blinding}`);
  checks += 1;
}
assert.equal(createRangeProofSeeded(1, 0, 1, undefined, 'x') !== undefined, true, 'seeded entry point');
checks += 1;

// The reference opens uncompressed SEC1 commitments; so must we. Vector from
// the reference: commit(42, 1n), compressed and the same point uncompressed.
const uncompressed = '0448824204859ef853140bf68b5bb11de2aa8498e34c010f37f3b70ee6705c944efcad6af00e8a880f2363573c9165154024bc93a5196502af87dda6115a6467b3';
const oneHex = '0'.repeat(63) + '1';
assert.equal(native.verifyCommitment(uncompressed, 42, oneHex), true, 'uncompressed commitment');
assert.equal(native.verifyCommitment('06' + uncompressed.slice(2), 42, oneHex), false, 'hybrid rejected');
checks += 2;

// Serialisation follows the reference exactly, including rejecting a null
// context that the reference's deserialiser would refuse.
const json = native.serializeRangeProof(live);
assert.deepEqual(canonical(native.deserializeRangeProof(json)), canonical(live), 'serialise round trip');
assert.deepEqual(
  canonical(native.deserializeRangeProof(native.serializeRangeProof(noCtx))),
  canonical(noCtx),
  'contextless round trip omits the key'
);
assert.throws(() => native.deserializeRangeProof('{'), /malformed JSON/, 'bad JSON');
assert.throws(
  () => native.deserializeRangeProof(JSON.stringify({ ...live, context: null })),
  /context must be a string/,
  'null context rejected'
);
assert.throws(
  () => native.deserializeRangeProof(JSON.stringify({ ...live, bits: live.bits + 1 })),
  /bits does not match range/,
  'inconsistent bits rejected'
);
checks += 5;

// Error hierarchy matches the reference.
try {
  native.createRangeProof(256, 0, 255);
  throw new Error('expected a throw');
} catch (error) {
  assert.ok(error instanceof native.ValidationError, 'validation error class');
  assert.ok(error instanceof native.RangeProofError, 'base error class');
}
checks += 2;

// The ESM entry exposes the same single instance.
const esm = await import('../index.mjs');
assert.equal(esm.ValidationError, native.ValidationError, 'ESM shares the error classes');
assert.equal(esm.verifyRangeProof(live, 0, 255, 'ctx'), true, 'ESM entry works');
checks += 2;

console.log(`node binding parity: ${checks} checks passed`);
