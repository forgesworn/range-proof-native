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

// Malformed metadata must not be coerced into a valid verification.
assert.equal(native.verifyRangeProof(live, 2.5, 255, 'ctx'), false, 'fractional bound');
assert.equal(native.verifyRangeProof({ ...live, min: NaN }, 0, 255, 'ctx'), false, 'NaN min');
assert.equal(native.verifyRangeProof({ ...live, bits: 8.5 }, 0, 255, 'ctx'), false, 'fractional bits');
assert.equal(native.verifyRangeProof({}, 0, 255, 'ctx'), false, 'empty object');
assert.equal(native.verifyRangeProof(live, 0, 255, null), false, 'null context');
assert.equal(native.verifyCommitment(live.commitment, 1.5, '0'.repeat(63) + '1'), false, 'fractional value');
checks += 6;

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

console.log(`node binding parity: ${checks} checks passed`);
