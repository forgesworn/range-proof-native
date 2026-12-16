'use strict';

// Native implementation of @forgesworn/range-proof.
//
// Same API, same proof bytes. The core is synchronous, exactly like the
// reference; the only addition is createRangeProofSeeded, which is test-only.

const native = require('./range-proof.node');

const DIGITS_ONLY = /^\d+$/;

function parseAgeRange(ageRange) {
  if (typeof ageRange !== 'string') {
    throw new Error('Invalid age range format (expected "min-max" or "min+")');
  }
  if (ageRange.endsWith('+')) {
    const minStr = ageRange.slice(0, -1);
    if (!DIGITS_ONLY.test(minStr)) {
      throw new Error('Invalid age range format (expected "min-max" or "min+")');
    }
    return { min: parseInt(minStr, 10), max: 150 };
  }
  const parts = ageRange.split('-');
  if (parts.length !== 2 || !DIGITS_ONLY.test(parts[0]) || !DIGITS_ONLY.test(parts[1])) {
    throw new Error('Invalid age range format (expected "min-max" or "min+")');
  }
  return { min: parseInt(parts[0], 10), max: parseInt(parts[1], 10) };
}

function createAgeRangeProof(age, ageRange, subjectPubkey) {
  const { min, max } = parseAgeRange(ageRange);
  return native.createRangeProof(age, min, max, subjectPubkey);
}

function verifyAgeRangeProof(proof, expectedAgeRange, expectedSubjectPubkey) {
  try {
    const { min, max } = parseAgeRange(expectedAgeRange);
    return native.verifyRangeProof(proof, min, max, expectedSubjectPubkey);
  } catch {
    return false;
  }
}

// The reference takes a bigint blinding factor; the binding parses hex.
function commit(value, blinding) {
  if (blinding === undefined) return native.commit(value);
  if (typeof blinding !== 'bigint') throw new Error('Blinding factor must be a bigint');
  if (blinding < 0n || blinding >= 0xfffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141n) {
    throw new Error('Blinding factor must be a canonical scalar in [1, N-1]');
  }
  const hex = blinding.toString(16).padStart(64, '0');
  return native.commit(value, hex);
}

module.exports = {
  createRangeProof: native.createRangeProof,
  createRangeProofSeeded: native.createRangeProofSeeded,
  verifyRangeProof: native.verifyRangeProof,
  createAgeRangeProof,
  verifyAgeRangeProof,
  commit,
  verifyCommitment: native.verifyCommitment,
};
