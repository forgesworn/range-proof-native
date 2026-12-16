'use strict';

// Test-only entry point. Never import this from production code: replaying a
// fixed nonce stream makes proofs reproducible, which destroys unlinkability
// for the prover.

const wasm = require('../pkg-node/range_proof.js');
const codec = require('./codec.js');

function createRangeProofSeeded(value, min, max, context, seed) {
  const encoded = wasm.create_range_proof_seeded(codec.encodeCreateInput(value, min, max, context), seed);
  return codec.decodeProof(encoded);
}

module.exports = { createRangeProofSeeded };
