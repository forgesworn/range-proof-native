'use strict';

// Mirrors range-proof/src/errors.ts, so instanceof checks behave as they do
// against the reference.

class RangeProofError extends Error {
  constructor(message) {
    super(message);
    this.name = 'RangeProofError';
  }
}

class ValidationError extends RangeProofError {
  constructor(message) {
    super(message);
    this.name = 'ValidationError';
  }
}

class CryptoError extends RangeProofError {
  constructor(message) {
    super(message);
    this.name = 'CryptoError';
  }
}

/** Map a native error message onto the reference's error hierarchy. */
function toRangeProofError(error) {
  const message = error && error.message ? error.message : String(error);
  if (/^Range too large/.test(message)) return new CryptoError(message);
  return new ValidationError(message);
}

module.exports = { RangeProofError, ValidationError, CryptoError, toRangeProofError };
