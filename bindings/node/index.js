'use strict';

// Native implementation of @forgesworn/range-proof.
//
// Same API, same proof bytes. The core is synchronous, exactly like the
// reference. Verification never throws and never coerces its inputs: anything
// malformed returns false, as the reference does.

const fs = require('node:fs');
const path = require('node:path');

// Prebuilt binaries ship for each supported target; a local build is the
// fallback for development.
function targetKeys() {
  const platform = process.platform;
  const arch = process.arch;
  if (platform === 'linux') {
    const report = process.report?.getReport?.();
    const libc = report?.header?.glibcVersionRuntime ? 'gnu' : 'musl';
    // Try the detected libc first, then the other, so a runner with a
    // stripped report still finds a usable binary.
    return [`linux-${arch}-${libc}`, `linux-${arch}-${libc === 'gnu' ? 'musl' : 'gnu'}`];
  }
  if (platform === 'win32') return [`win32-${arch}-msvc`];
  return [`${platform}-${arch}`];
}

function loadNative() {
  for (const key of targetKeys()) {
    const prebuilt = path.join(__dirname, 'prebuilds', key, 'range-proof.node');
    if (fs.existsSync(prebuilt)) return require(prebuilt);
  }
  const local = path.join(__dirname, 'range-proof.node');
  if (fs.existsSync(local)) return require(local);
  const available = fs.existsSync(path.join(__dirname, 'prebuilds'))
    ? fs.readdirSync(path.join(__dirname, 'prebuilds')).join(', ')
    : 'none';
  throw new Error(
    `No native build for ${targetKeys()[0]} (available: ${available}). ` +
      'Build it with cargo, or use @forgesworn/range-proof-wasm.'
  );
}

const native = loadNative();
const { RangeProofError, ValidationError, CryptoError, toRangeProofError } = require('./errors.js');
const { makeSerializers } = require('./serialize.js');

const { serializeRangeProof, deserializeRangeProof } = makeSerializers({
  isValidCompressedPoint: native.isValidCompressedPoint,
  isCanonicalScalarHex: native.isCanonicalScalarHex,
});

const DIGITS_ONLY = /^\d+$/;
const N = 0xfffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141n;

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

function createRangeProof(value, min, max, bindingContext) {
  if (bindingContext === null) {
    // The reference throws here; passing null is a caller mistake, not "no
    // context".
    throw new TypeError('Binding context must be a string or omitted');
  }
  try {
    return native.createRangeProof(value, min, max, bindingContext);
  } catch (error) {
    throw toRangeProofError(error);
  }
}

function verifyRangeProof(proof, expectedMin, expectedMax, expectedBindingContext) {
  if (expectedBindingContext === null) return false;
  if (proof === null || typeof proof !== 'object') return false;
  // Reject oversized arrays before napi copies them.
  if (!Array.isArray(proof.lowerProof) || !Array.isArray(proof.upperProof)) return false;
  if (proof.lowerProof.length > 32 || proof.upperProof.length > 32) return false;
  try {
    return native.verifyRangeProof(proof, expectedMin, expectedMax, expectedBindingContext);
  } catch {
    // A malformed proof object must not throw across the FFI boundary.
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

// The reference takes a bigint blinding factor; the binding parses hex.
function commit(value, blinding) {
  try {
    return commitNative(value, blinding);
  } catch (error) {
    throw toRangeProofError(error);
  }
}

function commitNative(value, blinding) {
  if (blinding === undefined) return native.commit(value);
  if (typeof blinding !== 'bigint') throw new Error('Blinding factor must be a bigint');
  if (blinding === 0n) throw new Error('Blinding factor must be non-zero');
  if (blinding < 0n || blinding >= N) {
    throw new Error('Blinding factor must be a canonical scalar in [1, N-1]');
  }
  return native.commit(value, blinding.toString(16).padStart(64, '0'));
}

function verifyCommitment(commitment, value, blinding) {
  // The reference throws on malformed arguments and returns false only for a
  // commitment that does not open.
  if (typeof commitment !== 'string') throw new Error('commitment must be a string');
  if (!Number.isSafeInteger(value)) throw new Error('value must be a safe integer');
  if (value < 0) throw new Error('value must be non-negative');
  if (typeof blinding !== 'string') throw new Error('blinding must be a string');
  return native.verifyCommitment(commitment, value, blinding);
}

module.exports = {
  createRangeProof,
  verifyRangeProof,
  createAgeRangeProof,
  verifyAgeRangeProof,
  serializeRangeProof,
  deserializeRangeProof,
  RangeProofError,
  ValidationError,
  CryptoError,
  commit,
  verifyCommitment,
};
