'use strict';

// JSON serialisation with the reference's exact validation. Point and scalar
// checks are delegated to the native binding so both implementations agree on
// what a valid encoding is.

const { ValidationError } = require('./errors.js');

const MAX_CONTEXT_BYTES = 1024;
const encoder = new TextEncoder();

function bitsNeeded(maxVal) {
  if (maxVal <= 0) return 1;
  return Math.ceil(Math.log2(maxVal + 1));
}

function makeSerializers({ isValidCompressedPoint, isCanonicalScalarHex }) {
  function serializeRangeProof(proof) {
    return JSON.stringify(proof);
  }

  function deserializeRangeProof(json) {
    let parsed;
    try {
      parsed = JSON.parse(json);
    } catch {
      throw new ValidationError('Invalid range proof: malformed JSON');
    }
    if (typeof parsed !== 'object' || parsed === null) {
      throw new ValidationError('Invalid range proof: not an object');
    }
    const p = parsed;
    if (typeof p.min !== 'number' || typeof p.max !== 'number') {
      throw new ValidationError('Invalid range proof: missing min/max');
    }
    if (
      !Number.isSafeInteger(p.min) ||
      !Number.isSafeInteger(p.max) ||
      p.min < 0 ||
      p.max < p.min
    ) {
      throw new ValidationError(
        'Invalid range proof: min/max must be non-negative safe integers with max >= min'
      );
    }
    if (typeof p.bits !== 'number' || typeof p.commitment !== 'string') {
      throw new ValidationError('Invalid range proof: missing bits or commitment');
    }
    if (!isValidCompressedPoint(p.commitment)) {
      throw new ValidationError('Invalid range proof: commitment is not valid compressed-point hex');
    }
    if (!Number.isSafeInteger(p.bits) || p.bits < 1 || p.bits > 32) {
      throw new ValidationError('Invalid range proof: bits must be between 1 and 32');
    }
    const expectedBits = bitsNeeded(p.max - p.min);
    if (p.bits !== expectedBits) {
      throw new ValidationError('Invalid range proof: bits does not match range');
    }
    if (!Array.isArray(p.lowerProof) || !Array.isArray(p.upperProof)) {
      throw new ValidationError('Invalid range proof: missing lowerProof/upperProof');
    }
    if (p.lowerProof.length !== expectedBits || p.upperProof.length !== expectedBits) {
      throw new ValidationError('Invalid range proof: proof array length does not match bits');
    }
    if (typeof p.lowerCommitment !== 'string' || typeof p.upperCommitment !== 'string') {
      throw new ValidationError('Invalid range proof: missing lowerCommitment/upperCommitment');
    }
    if (!isValidCompressedPoint(p.lowerCommitment) || !isValidCompressedPoint(p.upperCommitment)) {
      throw new ValidationError(
        'Invalid range proof: lowerCommitment/upperCommitment is not valid compressed-point hex'
      );
    }
    if (typeof p.sumBindingE !== 'string' || typeof p.sumBindingS !== 'string') {
      throw new ValidationError('Invalid range proof: missing sumBindingE/sumBindingS');
    }
    if (!isCanonicalScalarHex(p.sumBindingE) || !isCanonicalScalarHex(p.sumBindingS)) {
      throw new ValidationError('Invalid range proof: sumBindingE/sumBindingS is not valid scalar hex');
    }
    if (typeof p.commitBindingE !== 'string' || typeof p.commitBindingS !== 'string') {
      throw new ValidationError('Invalid range proof: missing commitBindingE/commitBindingS');
    }
    if (!isCanonicalScalarHex(p.commitBindingE) || !isCanonicalScalarHex(p.commitBindingS)) {
      throw new ValidationError(
        'Invalid range proof: commitBindingE/commitBindingS is not valid scalar hex'
      );
    }
    for (const bp of [...p.lowerProof, ...p.upperProof]) {
      if (typeof bp !== 'object' || bp === null) {
        throw new ValidationError('Invalid range proof: bit proof is not an object');
      }
      if (
        typeof bp.commitment !== 'string' ||
        typeof bp.e0 !== 'string' ||
        typeof bp.s0 !== 'string' ||
        typeof bp.e1 !== 'string' ||
        typeof bp.s1 !== 'string'
      ) {
        throw new ValidationError('Invalid range proof: bit proof missing required fields');
      }
      if (!isValidCompressedPoint(bp.commitment)) {
        throw new ValidationError(
          'Invalid range proof: bit proof commitment is not valid compressed-point hex'
        );
      }
      if (
        !isCanonicalScalarHex(bp.e0) ||
        !isCanonicalScalarHex(bp.s0) ||
        !isCanonicalScalarHex(bp.e1) ||
        !isCanonicalScalarHex(bp.s1)
      ) {
        throw new ValidationError('Invalid range proof: bit proof scalar is not valid hex');
      }
    }
    if (p.context !== undefined && typeof p.context !== 'string') {
      throw new ValidationError('Invalid range proof: context must be a string if present');
    }
    if (typeof p.context === 'string') {
      if (p.context.length > MAX_CONTEXT_BYTES) {
        throw new ValidationError('Invalid range proof: context exceeds maximum length (1024 bytes)');
      }
      if (encoder.encode(p.context).length > MAX_CONTEXT_BYTES) {
        throw new ValidationError('Invalid range proof: context exceeds maximum length (1024 bytes)');
      }
    }

    // Construct from whitelisted fields, so __proto__ and friends cannot ride
    // along.
    const bitProof = (b) => ({
      commitment: b.commitment,
      e0: b.e0,
      s0: b.s0,
      e1: b.e1,
      s1: b.s1,
    });
    return {
      commitment: p.commitment,
      min: p.min,
      max: p.max,
      bits: p.bits,
      lowerProof: p.lowerProof.map(bitProof),
      upperProof: p.upperProof.map(bitProof),
      lowerCommitment: p.lowerCommitment,
      upperCommitment: p.upperCommitment,
      sumBindingE: p.sumBindingE,
      sumBindingS: p.sumBindingS,
      commitBindingE: p.commitBindingE,
      commitBindingS: p.commitBindingS,
      ...(p.context !== undefined ? { context: p.context } : {}),
    };
  }

  return { serializeRangeProof, deserializeRangeProof };
}

module.exports = { makeSerializers };
