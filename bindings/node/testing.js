'use strict';

// Test-only entry point. Never import this from production code: replaying a
// fixed nonce stream makes proofs reproducible, which destroys unlinkability
// for the prover.

const native = require('./native.js');

module.exports = { createRangeProofSeeded: native.createRangeProofSeeded };
