// Browser build: initialise from bytes, then exercise the synchronous API.
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { ready } from '../js/web.mjs';

const bytes = readFileSync(new URL('../pkg-web/range_proof_bg.wasm', import.meta.url));
const rp = await ready(bytes);

const proof = rp.createRangeProof(42, 0, 255, 'ctx');
assert.equal(rp.verifyRangeProof(proof, 0, 255, 'ctx'), true, 'verifies');
assert.equal(rp.verifyRangeProof(proof, 0, 255, 'other'), false, 'context binding');
assert.equal(rp.verifyRangeProof(proof, 0, 255), false, 'missing context');
assert.throws(() => rp.createAgeRangeProof(25, '18+', null), /Binding context/, 'null context');
const roundTrip = rp.deserializeRangeProof(rp.serializeRangeProof(proof));
assert.equal(rp.verifyRangeProof(roundTrip, 0, 255, 'ctx'), true, 'serialise round trip');
assert.equal(Object.hasOwn(proof, 'context'), true, 'context kept');
const noCtx = rp.createRangeProof(1, 0, 1);
assert.equal(Object.hasOwn(noCtx, 'context'), false, 'context omitted');
assert.equal(rp.verifyRangeProof(noCtx, 0, 1), true, 'contextless verifies');

console.log('web wasm: 8 checks passed');
