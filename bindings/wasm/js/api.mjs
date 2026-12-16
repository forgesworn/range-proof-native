// The reference-shaped API over a wasm module namespace. Shared by the Node
// test build and the browser build, which differ only in how they initialise.

import {
  encodeCreateInput,
  encodeProof,
  decodeProof,
  encodeCommitInput,
  scalarHex,
  scalarBytes,
} from './codec.mjs';
import { RangeProofError, ValidationError, CryptoError, toRangeProofError } from './errors.mjs';
import { makeSerializers } from './serialize.mjs';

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

function bytesToBigInt(bytes) {
  return BigInt('0x' + (scalarHex(bytes) || '0'));
}

export function makeApi(wasm) {
  const { serializeRangeProof, deserializeRangeProof } = makeSerializers({
    isValidCompressedPoint: wasm.is_valid_compressed_point,
    isCanonicalScalarHex: wasm.is_canonical_scalar_hex,
  });

  function createRangeProof(value, min, max, context) {
    try {
      const encoded = wasm.create_range_proof(encodeCreateInput(value, min, max, context));
      return decodeProof(encoded);
    } catch (error) {
      throw toRangeProofError(error);
    }
  }

  function verifyRangeProof(proof, expectedMin, expectedMax, expectedContext) {
    if (!Number.isSafeInteger(expectedMin) || !Number.isSafeInteger(expectedMax)) return false;
    if (expectedContext === null) return false;
    try {
      return wasm.verify_range_proof(
        encodeProof(proof),
        expectedMin,
        expectedMax,
        expectedContext === undefined ? undefined : expectedContext
      );
    } catch {
      return false;
    }
  }

  function createAgeRangeProof(age, ageRange, subjectPubkey) {
    const { min, max } = parseAgeRange(ageRange);
    return createRangeProof(age, min, max, subjectPubkey);
  }

  function verifyAgeRangeProof(proof, expectedAgeRange, expectedSubjectPubkey) {
    if (expectedSubjectPubkey === null) return false;
    try {
      const { min, max } = parseAgeRange(expectedAgeRange);
      return verifyRangeProof(proof, min, max, expectedSubjectPubkey);
    } catch {
      return false;
    }
  }

  function commit(value, blinding) {
    try {
      return commitNative(value, blinding);
    } catch (error) {
      throw toRangeProofError(error);
    }
  }

  function commitNative(value, blinding) {
    const scalar = blinding === undefined ? bytesToBigInt(wasm.random_scalar()) : blinding;
    if (typeof scalar !== 'bigint') throw new Error('Blinding factor must be a bigint');
    const commitment = wasm.commit(encodeCommitInput(value, scalar));
    return {
      commitment: scalarHex(commitment),
      blinding: scalar.toString(16).padStart(64, '0'),
      value,
    };
  }

  function verifyCommitment(commitment, value, blinding) {
    if (typeof commitment !== 'string') throw new Error('commitment must be a string');
    if (!Number.isSafeInteger(value)) throw new Error('value must be a safe integer');
    if (value < 0) throw new Error('value must be non-negative');
    if (typeof blinding !== 'string') throw new Error('blinding must be a string');
    try {
      return wasm.verify_commitment(commitment, value, scalarBytes(blinding));
    } catch {
      return false;
    }
  }

  return {
    createRangeProof,
    verifyRangeProof,
    createAgeRangeProof,
    verifyAgeRangeProof,
    commit,
    verifyCommitment,
    serializeRangeProof,
    deserializeRangeProof,
    RangeProofError,
    ValidationError,
    CryptoError,
  };
}
