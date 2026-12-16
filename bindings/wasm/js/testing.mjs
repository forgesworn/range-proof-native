// Test-only entry. Never import from production code: replaying a fixed nonce
// stream makes proofs reproducible, which destroys unlinkability.

import { createRequire } from 'node:module';
import { encodeCreateInput, decodeProof } from './codec.mjs';

const require = createRequire(import.meta.url);
const wasm = require('../pkg-node/range_proof.js');

export function createRangeProofSeeded(value, min, max, context, seed) {
  const encoded = wasm.create_range_proof_seeded(encodeCreateInput(value, min, max, context), seed);
  return decodeProof(encoded);
}
